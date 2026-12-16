use crate::applied_state::AppliedState;
use crate::content_renderer::ContentRenderer;
use crate::effect_renderer::EffectRenderer;
use crate::gui_options::GuiOptions;
use crate::i18n::l10n;
use crate::image_renderer::ImageRenderer;
use crate::labels::Labels;
use crate::layer_surface;
use crate::rotation_host::RotationHost;
use crate::surface_state::SurfaceState;
use crate::transition_layer::TransitionLayer;
use crate::video_renderer::VideoRenderer;
use cairo::Region;
use gtk4::Application;
use gtk4::ApplicationWindow;
use gtk4::gio::ApplicationHoldGuard;
use gtk4::prelude::*;
use smearor_commons_i18n::fl;
use smearor_commons_layer::LayerConfig;
use std::cell::RefCell;
use std::rc::Rc;
use tracing::debug;
use tracing::info;
use tracing::warn;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::WallpaperSnapshot;
use wallpaper_engine_model::WallpaperSource;
use wallpaper_engine_runtime::WallpaperHandle;

/// Mirrors `WallpaperSnapshot` onto the GTK surface.
///
/// `apply_snapshot` is the single entry point: it reconciles the
/// desired engine state (lifecycle, layer config, orientation,
/// visibility, current/next item) with the live widget tree. The
/// surface's lifecycle follows `LifecycleState`: `Suspended`
/// destroys the window and every GL/decoder resource below it, while
/// `Application::hold` keeps the main loop alive; `Running` rebuilds
/// a fresh surface from the snapshot. A changed effective layer
/// configuration also rebuilds - layer-shell parameters are set at
/// construction.
pub struct WallpaperSync {
    /// The GTK application (hold guard, window parent).
    app: Application,
    /// Startup options (`force_window`, CLI layer overrides).
    options: GuiOptions,
    /// Image item renderer with prefetch cache.
    images: Rc<ImageRenderer>,
    /// Video stream renderer (EOS end-signal needs the handle).
    videos: Rc<VideoRenderer>,
    /// Procedural effect renderer (GLArea pages in the stack).
    effects: Rc<EffectRenderer>,
    /// The live surface, `None` while suspended.
    surface: RefCell<Option<SurfaceState>>,
    /// Keeps the main loop alive while no window exists.
    hold_guard: RefCell<Option<ApplicationHoldGuard>>,
    /// Fields already reflected on the surface.
    applied: RefCell<AppliedState>,
}

impl WallpaperSync {
    /// Creates the synchronizer; nothing is rendered until the first
    /// `apply_snapshot`. `handle` feeds renderer end-signals (video
    /// EOS) back to the engine.
    pub fn new(app: Application, handle: WallpaperHandle, options: GuiOptions) -> Self {
        Self {
            app,
            options,
            images: Rc::new(ImageRenderer::new()),
            videos: Rc::new(VideoRenderer::new(handle)),
            effects: Rc::new(EffectRenderer::new()),
            surface: RefCell::new(None),
            hold_guard: RefCell::new(None),
            applied: RefCell::new(AppliedState::default()),
        }
    }

    /// Reconciles the surface with `snapshot`.
    pub fn apply_snapshot(&self, snapshot: &WallpaperSnapshot) {
        let layer = self.effective_layer(snapshot);
        match snapshot.lifecycle {
            LifecycleState::Suspended => self.teardown(),
            LifecycleState::Running => {
                if self.applied.borrow().layer.as_ref() != Some(&layer) {
                    // Layer-shell parameters apply at construction;
                    // a changed effective config rebuilds the surface.
                    self.teardown();
                }
                self.ensure_surface(snapshot, layer);
            }
        }
        let surface = self.surface.borrow();
        let Some(surface) = surface.as_ref() else { return };
        surface.window.set_visible(snapshot.visible);
        self.apply_orientation(surface, snapshot);
        self.apply_item(surface, snapshot);
        self.apply_playback(snapshot);
        if let Some(next) = &snapshot.next_item {
            self.prefetch(next);
        }
    }

    /// Applies an orientation change with the widget's animation.
    fn apply_orientation(&self, surface: &SurfaceState, snapshot: &WallpaperSnapshot) {
        let mut applied = self.applied.borrow_mut();
        if applied.orientation.as_ref() != Some(&snapshot.orientation) {
            debug!(orientation = ?snapshot.orientation, "applying scene orientation");
            surface.rotation.set_orientation(snapshot.orientation);
            applied.orientation = Some(snapshot.orientation);
        }
    }

    /// Applies a current-item change through the transition layer.
    /// Effect items stage a `GLArea`; the rest go through the
    /// paintable renderers. Also pushes live `SetEffectParams`
    /// diffs into the active effect.
    fn apply_item(&self, surface: &SurfaceState, snapshot: &WallpaperSnapshot) {
        let item_changed = self.applied.borrow().wallpaper != snapshot.current_wallpaper;
        if item_changed {
            self.applied.borrow_mut().wallpaper = snapshot.current_wallpaper.clone();
        }
        let Some(item) = &snapshot.current_item else { return };
        if let WallpaperSource::Effect { params, .. } = &item.source {
            if item_changed {
                self.applied.borrow_mut().effect_params = Some(params.clone());
                match self.effects.widget_for(item) {
                    Some(widget) => surface.content.show_widget(&widget, &snapshot.transition),
                    None => warn!(item = ?item.id, "no effect widget produced - item skipped"),
                }
            } else if self.applied.borrow().effect_params.as_ref() != Some(params) {
                self.effects.set_params(params);
                self.applied.borrow_mut().effect_params = Some(params.clone());
            }
            return;
        }
        if !item_changed {
            return;
        }
        self.applied.borrow_mut().effect_params = None;
        // Externally rendered sources own their surface: clear the
        // content and unmap the window until an internal item comes
        // back (`apply_snapshot` re-maps it via `snapshot.visible`).
        if item.source.is_external() {
            surface.content.show_widget(&gtk4::Picture::new().upcast(), &snapshot.transition);
            surface.window.set_visible(false);
            return;
        }
        match self.paintable_for(item) {
            Some(paintable) => surface.content.show(&paintable, snapshot.fit_mode, &snapshot.transition),
            None => warn!(item = ?item.id, "no renderer produced a paintable - item skipped"),
        }
    }

    /// Dispatches `item` to the renderer for its source variant.
    /// External sources (`Application`, `PhotoBook`, `Menu`) are
    /// handled in `apply_item` before this is reached.
    fn paintable_for(&self, item: &wallpaper_engine_model::PlaylistItem) -> Option<gtk4::gdk::Paintable> {
        match &item.source {
            WallpaperSource::Image { .. } => self.images.paintable_for(item),
            WallpaperSource::Video { .. } => self.videos.paintable_for(item),
            source => {
                warn!(?source, "unsupported wallpaper source - renderer lands in a later phase");
                None
            }
        }
    }

    /// Prefetches `item` on all renderers - each picks the sources it
    /// handles (image bytes or a staged `MediaFile`).
    fn prefetch(&self, item: &wallpaper_engine_model::PlaylistItem) {
        self.images.prefetch(item);
        self.videos.prefetch(item);
    }

    /// Applies volume and playback state changes to the current
    /// video stream.
    fn apply_playback(&self, snapshot: &WallpaperSnapshot) {
        let mut applied = self.applied.borrow_mut();
        if applied.volume != Some(snapshot.volume) {
            self.videos.set_volume(snapshot.volume);
            applied.volume = Some(snapshot.volume);
        }
        if applied.playback != Some(snapshot.playback) {
            self.videos.set_playback(snapshot.playback);
            self.effects.set_paused(snapshot.playback != PlaybackState::Playing);
            applied.playback = Some(snapshot.playback);
        }
    }

    /// Destroys the surface and holds the application alive.
    fn teardown(&self) {
        if let Some(surface) = self.surface.take() {
            info!("lifecycle suspend - tearing down wallpaper surface");
            surface.window.destroy();
        }
        self.effects.clear();
        self.applied.take();
        let mut guard = self.hold_guard.borrow_mut();
        if guard.is_none() {
            *guard = Some(self.app.hold());
        }
    }

    /// Builds the surface from `snapshot` if none exists, and
    /// releases the suspend hold.
    fn ensure_surface(&self, snapshot: &WallpaperSnapshot, layer: LayerConfig) {
        if self.surface.borrow().is_some() {
            return;
        }
        info!("building wallpaper surface");
        let window = ApplicationWindow::new(&self.app);
        window.set_title(Some(&fl!(l10n(), Labels::WindowTitle)));
        layer_surface::init(
            &window,
            &GuiOptions {
                layer,
                force_window: self.options.force_window,
                ..self.options.clone()
            },
        );
        window.fullscreen();
        let rotation = RotationHost::new(snapshot.orientation);
        let content = TransitionLayer::create();
        rotation.widget().set_child(Some(content.widget()));
        window.set_child(Some(rotation.widget()));
        // Click-through: the wallpaper never takes input focus.
        window.connect_realize(|window| {
            if let Some(surface) = window.surface() {
                surface.set_input_region(Some(&Region::create()));
            }
        });
        *self.applied.borrow_mut() = AppliedState {
            wallpaper: None,
            // Primed so a fresh surface does not replay the
            // orientation animation.
            orientation: Some(snapshot.orientation),
            layer: Some(self.effective_layer(snapshot)),
            volume: None,
            playback: None,
            effect_params: None,
        };
        self.surface.replace(Some(SurfaceState { window, rotation, content }));
        self.hold_guard.take();
    }

    /// The effective layer config: engine-side merge (global +
    /// scene) with CLI overrides from `GuiOptions` on top.
    fn effective_layer(&self, snapshot: &WallpaperSnapshot) -> LayerConfig {
        snapshot.layer.clone().merge(&self.options.layer)
    }
}
