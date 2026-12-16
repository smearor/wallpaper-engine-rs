//! Application entry: window, sidebar navigation, the client
//! bridge event loop and the global Save/Reload actions.

use crate::client_state::BridgeEvent;
use crate::client_state::ClientBridge;
use crate::client_state::ClientRequest;
use crate::client_state::ClientState;
use crate::daemons;
use crate::error::show_error;
use crate::i18n::l10n;
use crate::labels::Labels;
use crate::views::now_playing::NowPlayingView;
use crate::views::playlists::PlaylistsView;
use crate::views::rotations::RotationsView;
use crate::views::scenes::ScenesView;
use crate::widgets::daemon_status::DaemonStatus;
use gtk4::Box as GtkBox;
use gtk4::Button;
use gtk4::Orientation;
use gtk4::Stack;
use gtk4::StackSidebar;
use gtk4::glib::MainContext;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use miette::IntoDiagnostic;
use smearor_commons_i18n::WithLabelI18nExt;
use smearor_commons_i18n::fl;
use std::rc::Rc;
use wallpaper_engine_client::Endpoint;

/// The GApplication id.
const APP_ID: &str = "io.smearor.wallpaper-engine-config";

/// Runs the GTK application until the window closes. GTK init
/// failure is returned, not exited: a desk without display should
/// report a clean error.
pub fn run_app(endpoint: Endpoint, photo_book_endpoint: String) -> miette::Result<()> {
    gtk4::init().into_diagnostic()?;
    adw::init().into_diagnostic()?;
    let application = adw::Application::new(Some(APP_ID), Default::default());
    application.connect_activate(move |application| {
        build_window(application, endpoint.clone(), photo_book_endpoint.clone());
    });
    // `run` would feed the raw argv to GApplication, which rejects
    // unknown arguments - clap already consumed them, so GTK sees
    // just the program name.
    let program = std::env::args().next().unwrap_or_default();
    application.run_with_args(&[program]);
    Ok(())
}

fn build_window(application: &adw::Application, endpoint: Endpoint, photo_book_endpoint: String) {
    let window = adw::ApplicationWindow::builder()
        .application(application)
        .title(fl!(l10n(), Labels::WindowTitle))
        .default_width(960)
        .default_height(640)
        .build();
    let window_widget: gtk4::Window = window.clone().upcast();

    let (bridge, events) = ClientBridge::spawn(endpoint);
    let state = Rc::new(ClientState::new(bridge));

    // Header: title plus the unsaved-changes marker as subtitle,
    // Save and Reload actions on the trailing side.
    let header = adw::HeaderBar::new();
    let title_widget = adw::WindowTitle::new(&fl!(l10n(), Labels::WindowTitle), "");
    header.set_title_widget(Some(&title_widget));
    let save_button = Button::with_label_i18n(l10n(), Labels::ActionSave);
    save_button.add_css_class("suggested-action");
    let reload_button = Button::with_label_i18n(l10n(), Labels::ActionReload);
    header.pack_end(&save_button);
    header.pack_end(&reload_button);

    // Content: sidebar + page stack.
    let stack = Stack::new();
    stack.set_transition_type(gtk4::StackTransitionType::SlideLeftRight);
    let now_playing = NowPlayingView::new(state.clone());
    stack.add_titled(&now_playing.widget, Some("now-playing"), &fl!(l10n(), Labels::NavNowPlaying));
    let scenes = ScenesView::new(state.clone(), &window_widget);
    stack.add_titled(&scenes.widget, Some("scenes"), &fl!(l10n(), Labels::NavScenes));
    let playlists = PlaylistsView::new(state.clone(), &window_widget);
    stack.add_titled(&playlists.widget, Some("playlists"), &fl!(l10n(), Labels::NavPlaylists));
    let rotations = RotationsView::new(state.clone(), &window_widget);
    stack.add_titled(&rotations.widget, Some("rotations"), &fl!(l10n(), Labels::NavRotations));
    let sidebar = StackSidebar::builder().stack(&stack).build();
    let content = GtkBox::new(Orientation::Horizontal, 0);
    content.append(&sidebar);
    content.append(&stack);
    stack.set_hexpand(true);
    // Bottom bar: live availability of the ecosystem daemons the
    // wallpaper engine drives (photo-book GraphQL, process-manager
    // D-Bus) - probed on a timer.
    let status_bar = GtkBox::new(Orientation::Horizontal, 16);
    status_bar.add_css_class("toolbar");
    status_bar.set_margin_top(4);
    status_bar.set_margin_bottom(4);
    status_bar.set_margin_start(12);
    status_bar.set_margin_end(12);
    let photo_book_status = DaemonStatus::new(Labels::DaemonPhotoBook);
    let process_manager_status = DaemonStatus::new(Labels::DaemonProcessManager);
    status_bar.append(&photo_book_status.widget);
    status_bar.append(&process_manager_status.widget);
    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&content));
    toolbar_view.add_bottom_bar(&status_bar);
    window.set_content(Some(&toolbar_view));
    spawn_daemon_probes(photo_book_status, process_manager_status, photo_book_endpoint);

    // Global actions.
    save_button.connect_clicked({
        let state = state.clone();
        move |_| state.send(ClientRequest::SaveConfig)
    });
    reload_button.connect_clicked({
        let state = state.clone();
        move |_| state.send(ClientRequest::Reload)
    });

    // App-level listener: error dialogs, the dirty marker and the
    // disconnected state.
    state.listen({
        let (title_widget, save_button, window) = (title_widget.clone(), save_button.clone(), window_widget.clone());
        let state = state.clone();
        move |event| {
            match event {
                BridgeEvent::Failed(detail) => show_error(Some(&window), detail),
                BridgeEvent::Disconnected => title_widget.set_subtitle(&fl!(l10n(), Labels::Disconnected)),
                BridgeEvent::Snapshot(_) | BridgeEvent::Applied { .. } => {
                    let text = if state.is_dirty() {
                        fl!(l10n(), Labels::UnsavedChanges)
                    } else {
                        String::new()
                    };
                    title_widget.set_subtitle(&text);
                }
            }
            save_button.set_sensitive(state.is_dirty());
        }
    });
    save_button.set_sensitive(false);
    title_widget.set_subtitle(&fl!(l10n(), Labels::Disconnected));

    // The bridge event pump on the GTK main context.
    MainContext::default().spawn_local(async move {
        while let Ok(event) = events.recv().await {
            state.dispatch(event);
        }
    });

    window.present();
}

/// Probes photo-book and process-manager availability every few
/// seconds and mirrors the result onto the status pills.
fn spawn_daemon_probes(photo_book: DaemonStatus, process_manager: DaemonStatus, photo_book_endpoint: String) {
    let probe = move || {
        let (photo_book, process_manager, endpoint) = (photo_book.clone(), process_manager.clone(), photo_book_endpoint.clone());
        MainContext::default().spawn_local(async move {
            process_manager.set_available(daemons::process_manager_available().await);
            photo_book.set_available(daemons::photo_book_available(&endpoint).await);
        });
        glib::ControlFlow::Continue
    };
    probe();
    glib::timeout_add_seconds_local(5, probe);
}
