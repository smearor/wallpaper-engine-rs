//! `emit_signal` - maps [`DomainEvent`]s to
//! `io.smearor.WallPaperEngine1` signals.

use crate::service::WallpaperService;
use crate::wire;
use wallpaper_engine_model::DomainEvent;
use zbus::object_server::SignalEmitter;

/// Emits the signal matching `event`; the caller logs emission
/// failures (they must not break the forward loop).
pub(crate) async fn emit_signal(emitter: &SignalEmitter<'_>, event: &DomainEvent) -> zbus::Result<()> {
    match event {
        DomainEvent::WallpaperChanged { wallpaper } => WallpaperService::wallpaper_changed(emitter, wallpaper.to_string()).await,
        DomainEvent::PlaylistChanged { playlist, via_rotation } => WallpaperService::playlist_changed(emitter, playlist.to_string(), *via_rotation).await,
        DomainEvent::SceneChanged { scene } => WallpaperService::scene_changed(emitter, scene.to_string()).await,
        DomainEvent::PlaybackChanged { state } => WallpaperService::playback_changed(emitter, &wire::name_of(state)).await,
        DomainEvent::OrientationChanged { orientation } => WallpaperService::orientation_changed(emitter, wire::orientation_tuple(*orientation)).await,
        DomainEvent::VisibilityChanged { visible } => WallpaperService::visibility_changed(emitter, *visible).await,
        DomainEvent::LifecycleChanged { state } => WallpaperService::lifecycle_changed(emitter, &wire::name_of(state)).await,
        DomainEvent::VolumeChanged { volume } => WallpaperService::volume_changed(emitter, f64::from(volume.get())).await,
        DomainEvent::FitModeChanged { fit } => WallpaperService::fit_mode_changed(emitter, &wire::name_of(fit)).await,
        DomainEvent::TransitionChanged { transition } => WallpaperService::transition_changed(emitter, &wire::name_of(transition)).await,
        DomainEvent::EffectParamsChanged { playlist } => WallpaperService::effect_params_changed(emitter, playlist.to_string()).await,
        DomainEvent::InteractionDispatched { event } => WallpaperService::interaction_dispatched(emitter, &wire::name_of(event)).await,
        DomainEvent::PlaylistDefined { playlist } => WallpaperService::playlist_defined(emitter, playlist.to_string()).await,
        DomainEvent::PlaylistRemoved { playlist } => WallpaperService::playlist_removed(emitter, playlist.to_string()).await,
        DomainEvent::SceneDefined { scene } => WallpaperService::scene_defined(emitter, scene.to_string()).await,
        DomainEvent::SceneRemoved { scene } => WallpaperService::scene_removed(emitter, scene.to_string()).await,
        DomainEvent::ConfigSaved => WallpaperService::config_saved(emitter).await,
        DomainEvent::ConfigReloaded => WallpaperService::config_reloaded(emitter).await,
    }
}
