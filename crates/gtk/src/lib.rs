//! GTK4 renderer for the wallpaper engine daemon.
//!
//! [`run_gui`] hands the GTK main thread a `gtk4::Application` that
//! renders the runtime's `WallpaperSnapshot` onto a layer-shell
//! `Bottom` surface (regular maximized toplevel as fallback). The
//! widget tree is `ApplicationWindow > RotationWidget > gtk4::Stack`:
//! the rotation host orients content for the table sides, the stack
//! plays item transitions. `WallpaperSync` reconciles every snapshot
//! change - including `Suspended` (destroy surface, keep the loop
//! alive) and `Running` (rebuild from state).

mod applied_state;
mod content_renderer;
mod effect_renderer;
mod effect_session;
mod generation_counter;
mod gui_options;
mod i18n;
mod image_renderer;
mod labels;
mod layer_surface;
mod paths;
mod pending_item;
mod rotation_host;
mod surface_state;
mod transition_layer;
mod video_renderer;
mod wallpaper_sync;

pub use content_renderer::ContentRenderer;
pub use effect_renderer::EffectRenderer;
pub use gui_options::GuiOptions;
pub use image_renderer::ImageRenderer;

use crate::wallpaper_sync::WallpaperSync;
use gtk4::Application;
use gtk4::CssProvider;
use gtk4::gdk::Display;
use gtk4::glib;
use gtk4::prelude::*;
use std::rc::Rc;
use tracing::debug;
use tracing::warn;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_runtime::WallpaperHandle;

/// Application id of the daemon-owned wallpaper surface.
const APP_ID: &str = "io.smearor.wallpaper";

/// Inline stylesheet for the compositing stack (black backdrop for
/// `Fade` transitions).
const STYLESHEET: &str = "stack { background-color: black; } .wallpaper-black { background-color: black; }";

/// Runs the GTK wallpaper renderer on the calling (main) thread.
///
/// The application subscribes to the handle's snapshot channel and
/// stays alive across suspend/resume cycles. Returns the GTK exit
/// code when the application quits.
pub fn run_gui(handle: WallpaperHandle, options: GuiOptions) -> glib::ExitCode {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(move |app| activate(app, handle.clone(), options.clone()));
    app.run_with_args::<&str>(&[])
}

/// First activation: apply the current snapshot, honour
/// `start_hidden`, then follow the snapshot channel.
fn activate(app: &Application, handle: WallpaperHandle, options: GuiOptions) {
    install_stylesheet();
    let sync = Rc::new(WallpaperSync::new(app.clone(), handle.clone(), options.clone()));
    sync.apply_snapshot(&handle.snapshot());
    if options.start_hidden {
        let _ = handle.try_send_command(WallpaperCommand::SetVisible(false));
    }
    let mut snapshots = handle.watch_snapshot();
    glib::MainContext::default().spawn_local(async move {
        loop {
            match snapshots.changed().await {
                Ok(()) => sync.apply_snapshot(&snapshots.borrow_and_update()),
                Err(_) => {
                    debug!("snapshot channel closed - stopping wallpaper sync");
                    break;
                }
            }
        }
    });
}

/// Loads the inline stylesheet for the transition backdrop. No
/// display means no surface - the stylesheet is then moot anyway.
fn install_stylesheet() {
    let Some(display) = Display::default() else {
        warn!("no default display - stylesheet skipped");
        return;
    };
    let provider = CssProvider::new();
    provider.load_from_string(STYLESHEET);
    gtk4::style_context_add_provider_for_display(&display, &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);
}
