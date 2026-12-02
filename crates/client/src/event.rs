//! `WallpaperEvent` - a domain event as the `wallpaperEvents`
//! subscription and mutation confirmations report it: `kind` names
//! the variant, the payload fields carry it. `to_domain_event()`
//! reconstructs the typed `DomainEvent` for every kind except
//! `Lagged` (which is synthetic and only carries `skipped`).

use crate::wire::EventKind;
use crate::wire::OrientationObject;
use crate::wire::Screaming;
use serde::Deserialize;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::FitMode;
use wallpaper_engine_model::InteractionKind;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::TransitionKind;
use wallpaper_engine_model::Volume;
use wallpaper_engine_model::WallpaperId;

/// A domain event on the wire: `kind` names the variant; exactly the
/// fields named in the variant are set. `kind == Lagged` is
/// synthetic - a slow subscription skipped `skipped` events on the
/// broadcast channel.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperEvent {
    /// Which domain event this is.
    pub kind: EventKind,
    /// The now-active/removed item (`WallpaperChanged`).
    pub wallpaper: Option<WallpaperId>,
    /// The affected playlist (`PlaylistChanged`, `PlaylistDefined`,
    /// `PlaylistRemoved`, `EffectParamsChanged`).
    pub playlist: Option<PlaylistId>,
    /// Whether a rotation caused the playlist switch
    /// (`PlaylistChanged`).
    pub via_rotation: Option<bool>,
    /// The affected scene (`SceneChanged`, `SceneDefined`,
    /// `SceneRemoved`).
    pub scene: Option<SceneId>,
    /// The new playback state (`PlaybackChanged`).
    pub state: Option<Screaming<PlaybackState>>,
    /// The new content orientation (`OrientationChanged`).
    pub orientation: Option<OrientationObject>,
    /// The new visibility (`VisibilityChanged`).
    pub visible: Option<bool>,
    /// The new lifecycle state (`LifecycleChanged`).
    pub lifecycle: Option<Screaming<LifecycleState>>,
    /// The new volume (`VolumeChanged`).
    pub volume: Option<Volume>,
    /// The new fit mode (`FitModeChanged`).
    pub fit: Option<Screaming<FitMode>>,
    /// The new transition kind (`TransitionChanged`).
    pub transition: Option<Screaming<TransitionKind>>,
    /// The dispatched interaction (`InteractionDispatched`).
    pub interaction: Option<Screaming<InteractionKind>>,
    /// Events skipped on a `Lagged` gap.
    pub skipped: Option<i64>,
}

impl WallpaperEvent {
    /// Reconstructs the typed `DomainEvent`. Returns `None` for a
    /// `Lagged` gap marker (inspect `skipped` instead) and for a
    /// malformed event whose payload fields do not match `kind`.
    pub fn to_domain_event(&self) -> Option<DomainEvent> {
        match self.kind {
            EventKind::WallpaperChanged => Some(DomainEvent::WallpaperChanged {
                wallpaper: self.wallpaper.clone()?,
            }),
            EventKind::PlaylistChanged => Some(DomainEvent::PlaylistChanged {
                playlist: self.playlist.clone()?,
                via_rotation: self.via_rotation?,
            }),
            EventKind::SceneChanged => Some(DomainEvent::SceneChanged { scene: self.scene.clone()? }),
            EventKind::PlaybackChanged => Some(DomainEvent::PlaybackChanged { state: self.state?.0 }),
            EventKind::OrientationChanged => Some(DomainEvent::OrientationChanged {
                orientation: SceneOrientation::try_from(self.orientation?).ok()?,
            }),
            EventKind::VisibilityChanged => Some(DomainEvent::VisibilityChanged { visible: self.visible? }),
            EventKind::LifecycleChanged => Some(DomainEvent::LifecycleChanged { state: self.lifecycle?.0 }),
            EventKind::VolumeChanged => Some(DomainEvent::VolumeChanged { volume: self.volume? }),
            EventKind::FitModeChanged => Some(DomainEvent::FitModeChanged { fit: self.fit?.0 }),
            EventKind::TransitionChanged => Some(DomainEvent::TransitionChanged {
                transition: self.transition?.0,
            }),
            EventKind::EffectParamsChanged => Some(DomainEvent::EffectParamsChanged {
                playlist: self.playlist.clone()?,
            }),
            EventKind::InteractionDispatched => Some(DomainEvent::InteractionDispatched { event: self.interaction?.0 }),
            EventKind::PlaylistDefined => Some(DomainEvent::PlaylistDefined {
                playlist: self.playlist.clone()?,
            }),
            EventKind::PlaylistRemoved => Some(DomainEvent::PlaylistRemoved {
                playlist: self.playlist.clone()?,
            }),
            EventKind::SceneDefined => Some(DomainEvent::SceneDefined { scene: self.scene.clone()? }),
            EventKind::SceneRemoved => Some(DomainEvent::SceneRemoved { scene: self.scene.clone()? }),
            EventKind::ConfigSaved => Some(DomainEvent::ConfigSaved),
            EventKind::ConfigReloaded => Some(DomainEvent::ConfigReloaded),
            EventKind::Lagged => None,
        }
    }

    /// For `Lagged` events: how many broadcast events were skipped.
    pub fn skipped(&self) -> Option<u64> {
        (self.kind == EventKind::Lagged)
            .then(|| self.skipped.and_then(|skipped| u64::try_from(skipped).ok()))
            .flatten()
    }
}
