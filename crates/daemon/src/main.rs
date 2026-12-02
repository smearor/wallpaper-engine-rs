//! `wallpaperd`: the wallpaper engine daemon.
//!
//! Loads the TOML configuration, runs the deterministic engine behind
//! a `WallpaperRuntime` on a Tokio background thread and renders the
//! wallpaper via the GTK renderer on the (mandatory) main thread.
//! `--headless` skips the renderer entirely - the engine keeps
//! serving interfaces.

mod args;

use crate::args::Args;
use clap::Parser;
use miette::IntoDiagnostic;
use miette::miette;
use std::thread;
use std::time::Instant;
use tokio::runtime::Builder;
use tokio::runtime::Runtime;
use tracing::error;
use tracing::info;
use tracing_subscriber::EnvFilter;
use wallpaper_engine_engine::Engine;
use wallpaper_engine_gtk::GuiOptions;
use wallpaper_engine_gtk::run_gui;
use wallpaper_engine_runtime::WallpaperRuntime;

fn main() -> miette::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();
    let args = Args::parse();
    let config_path = args.config_path();
    info!(path = %config_path.display(), "loading wallpaper configuration");
    let engine = Engine::load(&config_path, args.seed, Instant::now()).map_err(|e| miette!("failed to load {}: {e}", config_path.display()))?;
    let (runtime, handle) = WallpaperRuntime::with_engine(engine);
    if let Some(address) = args.graphql_listen {
        wallpaper_engine_graphql::spawn(address, handle.clone());
    }
    if args.dbus {
        wallpaper_engine_dbus::spawn(handle.clone());
    }
    if let Some(address) = args.mcp_listen {
        wallpaper_engine_mcp::spawn_http(handle.clone(), address);
    }
    if args.headless {
        info!("headless mode - running engine without a rendering surface");
        let runtime_tokio = build_tokio_runtime()?;
        return runtime_tokio.block_on(async {
            runtime.run().await;
            Ok(())
        });
    }
    // The engine runtime lives on its own Tokio thread; GTK owns the
    // main thread (layer-shell surfaces must be created there).
    thread::Builder::new()
        .name("wallpaper-runtime".into())
        .spawn(move || match build_tokio_runtime() {
            Ok(tokio_rt) => tokio_rt.block_on(runtime.run()),
            Err(e) => error!("failed to start engine runtime: {e}"),
        })
        .into_diagnostic()?;
    let options = GuiOptions {
        start_hidden: args.hidden,
        layer: args.layer_overrides(),
        force_window: args.window,
    };
    let exit = run_gui(handle, options);
    std::process::exit(i32::from(exit));
}

/// A single-threaded Tokio runtime for the engine loop.
fn build_tokio_runtime() -> miette::Result<Runtime> {
    Builder::new_current_thread().enable_all().build().into_diagnostic()
}
