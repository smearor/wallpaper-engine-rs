//! `wallpaperd`: the wallpaper engine daemon.
//!
//! Loads the TOML configuration, runs the deterministic engine behind
//! a `WallpaperRuntime` on a Tokio background thread and renders the
//! wallpaper via the GTK renderer on the (mandatory) main thread.
//! `--headless` skips the renderer entirely - the engine keeps
//! serving interfaces.

mod cli;
mod default_config;

use crate::cli::Args;
use crate::cli::Commands;
use crate::cli::ServiceAction;
use clap::Parser;
use miette::IntoDiagnostic;
use miette::miette;
use smearor_commons_daemon::ServiceUnit;
use smearor_commons_daemon::init_tracing;
use smearor_commons_daemon::sd_notify;
use smearor_commons_daemon::wait_for_shutdown_and_stopping;
use std::thread;
use std::time::Instant;
use tokio::runtime::Builder;
use tokio::runtime::Runtime;
use tracing::error;
use tracing::info;
use tracing::warn;
use wallpaper_engine_apps::ApplicationSupervisor;
use wallpaper_engine_apps::Endpoint;
use wallpaper_engine_apps::SupervisorOptions;
use wallpaper_engine_engine::Engine;
use wallpaper_engine_gtk::GuiOptions;
use wallpaper_engine_gtk::run_gui;
use wallpaper_engine_runtime::WallpaperRuntime;

fn main() -> miette::Result<()> {
    // Best-effort: an already-installed subscriber is not fatal.
    if let Err(error) = init_tracing(None) {
        eprintln!("tracing init failed: {error}");
    }
    let args = Args::parse();
    // Service management never starts the daemon.
    if let Some(Commands::Service { action }) = args.command {
        return run_service_action(action);
    }
    let config_path = args.config_path();
    if !config_path.exists() {
        // Fresh install (packaged unit, new user): seed a working
        // default instead of dying on the I/O error - matches
        // photo-bookd's `unwrap_or_default` start.
        default_config::seed(&config_path).into_diagnostic()?;
        info!(path = %config_path.display(), "no configuration found - seeded a default");
    }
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
    // Interfaces bound - under Type=notify units this releases
    // `systemctl start`; the datagram is a no-op otherwise.
    if let Err(error) = sd_notify::ready() {
        warn!(%error, "sd_notify READY=1 failed");
    }
    // The external-surface supervisor: application wallpapers are
    // spawned/stopped through `process-managerd`, `PhotoBook` items
    // drive a `photo-bookd` via its GraphQL endpoint (spawned under
    // the process manager when unreachable). It shares the engine's
    // Tokio runtime and is torn down on shutdown.
    let supervisor_options = SupervisorOptions {
        photo_book_endpoint: args.photo_book_endpoint.clone().map(Endpoint::new).unwrap_or_default(),
    };
    if args.headless {
        info!("headless mode - running engine without a rendering surface");
        let runtime_tokio = build_tokio_runtime()?;
        return runtime_tokio.block_on(async {
            let supervisor = ApplicationSupervisor::spawn(handle.clone(), supervisor_options);
            tokio::select! {
                () = runtime.run() => {}
                () = shutdown_signal() => {}
            }
            supervisor.shutdown().await;
            info!("engine runtime stopped");
            Ok(())
        });
    }
    // The engine runtime lives on its own Tokio thread; GTK owns the
    // main thread (layer-shell surfaces must be created there). The
    // shutdown signal is waited on the runtime thread - after the
    // engine loop ends, the process exits and the GTK mainloop
    // follows.
    let supervisor_handle = handle.clone();
    thread::Builder::new()
        .name("wallpaper-runtime".into())
        .spawn(move || match build_tokio_runtime() {
            Ok(tokio_rt) => {
                tokio_rt.block_on(async {
                    let supervisor = ApplicationSupervisor::spawn(supervisor_handle, supervisor_options);
                    tokio::select! {
                        () = runtime.run() => {}
                        () = shutdown_signal() => {}
                    }
                    supervisor.shutdown().await;
                });
                info!("engine runtime stopped");
                std::process::exit(0);
            }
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

/// Runs a `service` subcommand: installs or removes the systemd user
/// unit without starting the daemon.
///
/// The `ServiceUnit` defaults match this daemon's lifecycle:
/// `Type=notify`/`NotifyAccess=main` (`sd_notify::ready` after
/// interface spawn, `STOPPING=1` via `wait_for_shutdown_and_stopping`)
/// and `WatchdogSec=30s` (the `sd_notify::Watchdog` arm in
/// `WallpaperRuntime::run` feeds it). Errors are fatal - the exit
/// code reports them to the caller.
fn run_service_action(action: ServiceAction) -> miette::Result<()> {
    let unit = ServiceUnit::new("wallpaperd", "smearor wallpaper engine daemon");
    match action {
        ServiceAction::Install { now } => {
            let path = unit.install(now).into_diagnostic()?;
            info!("installed {}", path.display());
        }
        ServiceAction::Uninstall => {
            unit.uninstall().into_diagnostic()?;
            info!("uninstalled {}", unit.service_name());
        }
    }
    Ok(())
}

/// A single-threaded Tokio runtime for the engine loop.
fn build_tokio_runtime() -> miette::Result<Runtime> {
    Builder::new_current_thread().enable_all().build().into_diagnostic()
}

/// The runtime's graceful-stop future: on SIGTERM/SIGINT send
/// `STOPPING=1` (systemd's `TimeoutStopSec` accounting starts), then
/// the engine loop ends. A failed wait falls back to running on.
async fn shutdown_signal() {
    if let Err(error) = wait_for_shutdown_and_stopping().await {
        warn!(%error, "shutdown signal wait failed - running on");
        std::future::pending::<()>().await;
    }
    info!("shutdown signal received");
}
