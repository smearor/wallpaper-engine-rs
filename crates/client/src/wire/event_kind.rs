//! The `EventKind` wire enum - which [`crate::WallpaperEvent`]
/// variant a stream event carries, including the synthetic `Lagged`
/// gap marker.
use serde::Deserialize;
use serde::Serialize;

/// Which domain event a [`crate::WallpaperEvent`] carries - the
/// schema's `EventKind` enum (a client-side vocabulary: `Lagged`
/// reports skipped broadcast events and has no `DomainEvent`
/// counterpart).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventKind {
    /// The active wallpaper item changed.
    #[serde(rename = "WALLPAPER_CHANGED")]
    WallpaperChanged,
    /// The active playlist changed (manually or via rotation).
    #[serde(rename = "PLAYLIST_CHANGED")]
    PlaylistChanged,
    /// The active scene changed.
    #[serde(rename = "SCENE_CHANGED")]
    SceneChanged,
    /// The playback state changed.
    #[serde(rename = "PLAYBACK_CHANGED")]
    PlaybackChanged,
    /// The content orientation changed.
    #[serde(rename = "ORIENTATION_CHANGED")]
    OrientationChanged,
    /// The surface visibility changed.
    #[serde(rename = "VISIBILITY_CHANGED")]
    VisibilityChanged,
    /// The engine lifecycle changed (suspend/resume).
    #[serde(rename = "LIFECYCLE_CHANGED")]
    LifecycleChanged,
    /// The playback volume changed.
    #[serde(rename = "VOLUME_CHANGED")]
    VolumeChanged,
    /// The image fit mode changed.
    #[serde(rename = "FIT_MODE_CHANGED")]
    FitModeChanged,
    /// The item transition kind changed.
    #[serde(rename = "TRANSITION_CHANGED")]
    TransitionChanged,
    /// Effect parameters changed for a playlist.
    #[serde(rename = "EFFECT_PARAMS_CHANGED")]
    EffectParamsChanged,
    /// An interaction was dispatched to the effects.
    #[serde(rename = "INTERACTION_DISPATCHED")]
    InteractionDispatched,
    /// A playlist was created or updated.
    #[serde(rename = "PLAYLIST_DEFINED")]
    PlaylistDefined,
    /// A playlist was removed.
    #[serde(rename = "PLAYLIST_REMOVED")]
    PlaylistRemoved,
    /// A scene was created or updated.
    #[serde(rename = "SCENE_DEFINED")]
    SceneDefined,
    /// A scene was removed.
    #[serde(rename = "SCENE_REMOVED")]
    SceneRemoved,
    /// The configuration was persisted to disk.
    #[serde(rename = "CONFIG_SAVED")]
    ConfigSaved,
    /// The configuration was reloaded from disk.
    #[serde(rename = "CONFIG_RELOADED")]
    ConfigReloaded,
    /// A slow subscription skipped `skipped` events on the broadcast
    /// channel - synthetic, no domain event counterpart.
    #[serde(rename = "LAGGED")]
    Lagged,
}
