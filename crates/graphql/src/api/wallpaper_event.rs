use crate::api::EventKind;
use crate::api::OrientationObject;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::FitMode;
use wallpaper_engine_model::InteractionKind;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::TransitionKind;
use wallpaper_engine_model::Volume;
use wallpaper_engine_model::WallpaperId;

/// A `DomainEvent` flattened for the wire: `kind` names the
/// variant, the payload fields carry it (exactly the fields named in
/// the variant are set).
///
/// `kind == Lagged` is synthetic - a slow subscription skipped
/// `skipped` events on the broadcast channel.
#[derive(Debug, Clone, async_graphql::SimpleObject)]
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
    pub state: Option<PlaybackState>,
    /// The new content orientation (`OrientationChanged`).
    pub orientation: Option<OrientationObject>,
    /// The new visibility (`VisibilityChanged`).
    pub visible: Option<bool>,
    /// The new lifecycle state (`LifecycleChanged`).
    pub lifecycle: Option<LifecycleState>,
    /// The new volume (`VolumeChanged`).
    pub volume: Option<Volume>,
    /// The new fit mode (`FitModeChanged`).
    pub fit: Option<FitMode>,
    /// The new transition kind (`TransitionChanged`).
    pub transition: Option<TransitionKind>,
    /// The dispatched interaction (`InteractionDispatched`).
    pub interaction: Option<InteractionKind>,
    /// Events skipped on a `Lagged` gap.
    pub skipped: Option<i64>,
}

impl WallpaperEvent {
    /// The `Lagged` gap marker a subscription emits after skipping
    /// `skipped` broadcast events.
    pub fn lagged(skipped: u64) -> Self {
        Self {
            kind: EventKind::Lagged,
            skipped: Some(skipped as i64),
            ..Self::empty()
        }
    }

    fn empty() -> Self {
        Self {
            kind: EventKind::ConfigSaved,
            wallpaper: None,
            playlist: None,
            via_rotation: None,
            scene: None,
            state: None,
            orientation: None,
            visible: None,
            lifecycle: None,
            volume: None,
            fit: None,
            transition: None,
            interaction: None,
            skipped: None,
        }
    }
}

impl From<&DomainEvent> for WallpaperEvent {
    fn from(event: &DomainEvent) -> Self {
        let empty = Self::empty();
        match event {
            DomainEvent::WallpaperChanged { wallpaper } => Self {
                kind: EventKind::WallpaperChanged,
                wallpaper: Some(wallpaper.clone()),
                ..empty
            },
            DomainEvent::PlaylistChanged { playlist, via_rotation } => Self {
                kind: EventKind::PlaylistChanged,
                playlist: Some(playlist.clone()),
                via_rotation: Some(*via_rotation),
                ..empty
            },
            DomainEvent::SceneChanged { scene } => Self {
                kind: EventKind::SceneChanged,
                scene: Some(scene.clone()),
                ..empty
            },
            DomainEvent::PlaybackChanged { state } => Self {
                kind: EventKind::PlaybackChanged,
                state: Some(*state),
                ..empty
            },
            DomainEvent::OrientationChanged { orientation } => Self {
                kind: EventKind::OrientationChanged,
                orientation: Some(OrientationObject::from(*orientation)),
                ..empty
            },
            DomainEvent::VisibilityChanged { visible } => Self {
                kind: EventKind::VisibilityChanged,
                visible: Some(*visible),
                ..empty
            },
            DomainEvent::LifecycleChanged { state } => Self {
                kind: EventKind::LifecycleChanged,
                lifecycle: Some(*state),
                ..empty
            },
            DomainEvent::VolumeChanged { volume } => Self {
                kind: EventKind::VolumeChanged,
                volume: Some(*volume),
                ..empty
            },
            DomainEvent::FitModeChanged { fit } => Self {
                kind: EventKind::FitModeChanged,
                fit: Some(*fit),
                ..empty
            },
            DomainEvent::TransitionChanged { transition } => Self {
                kind: EventKind::TransitionChanged,
                transition: Some(*transition),
                ..empty
            },
            DomainEvent::EffectParamsChanged { playlist } => Self {
                kind: EventKind::EffectParamsChanged,
                playlist: Some(playlist.clone()),
                ..empty
            },
            DomainEvent::InteractionDispatched { event } => Self {
                kind: EventKind::InteractionDispatched,
                interaction: Some(*event),
                ..empty
            },
            DomainEvent::PlaylistDefined { playlist } => Self {
                kind: EventKind::PlaylistDefined,
                playlist: Some(playlist.clone()),
                ..empty
            },
            DomainEvent::PlaylistRemoved { playlist } => Self {
                kind: EventKind::PlaylistRemoved,
                playlist: Some(playlist.clone()),
                ..empty
            },
            DomainEvent::SceneDefined { scene } => Self {
                kind: EventKind::SceneDefined,
                scene: Some(scene.clone()),
                ..empty
            },
            DomainEvent::SceneRemoved { scene } => Self {
                kind: EventKind::SceneRemoved,
                scene: Some(scene.clone()),
                ..empty
            },
            DomainEvent::ConfigSaved => Self {
                kind: EventKind::ConfigSaved,
                ..empty
            },
            DomainEvent::ConfigReloaded => Self {
                kind: EventKind::ConfigReloaded,
                ..empty
            },
        }
    }
}
