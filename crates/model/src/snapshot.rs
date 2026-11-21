use crate::FitMode;
use crate::LifecycleState;
use crate::PlaybackState;
use crate::PlaylistId;
use crate::SceneId;
use crate::SceneOrientation;
use crate::TransitionKind;
use crate::Volume;
use crate::WallpaperId;
use serde::Deserialize;
use serde::Serialize;

/// Consistent engine state for queries and remote clients.
///
/// Published on the runtime's `watch` channel after every applied
/// command; clients diff it for property updates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct WallpaperSnapshot {
    /// The active scene.
    pub active_scene: SceneId,
    /// The currently playing playlist (`None` while no playlist is
    /// loaded, e.g. an empty scene).
    pub active_playlist: Option<PlaylistId>,
    /// The currently rendered item, if any.
    pub current_wallpaper: Option<WallpaperId>,
    /// Playback state of the active item.
    pub playback: PlaybackState,
    /// Content orientation.
    pub orientation: SceneOrientation,
    /// Item transition kind.
    pub transition: TransitionKind,
    /// Image fit mode.
    pub fit_mode: FitMode,
    /// Video volume.
    pub volume: Volume,
    /// Surface visibility.
    pub visible: bool,
    /// Engine lifecycle.
    pub lifecycle: LifecycleState,
}
