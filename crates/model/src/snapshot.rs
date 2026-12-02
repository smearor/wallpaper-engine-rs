use crate::FitMode;
use crate::LifecycleState;
use crate::PlaybackState;
use crate::Playlist;
use crate::PlaylistId;
use crate::PlaylistItem;
use crate::PlaylistRotation;
use crate::Scene;
use crate::SceneId;
use crate::SceneOrientation;
use crate::Transition;
use crate::Volume;
use crate::WallpaperId;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::LayerConfig;

/// Consistent engine state for queries and remote clients.
///
/// Published on the runtime's `watch` channel after every applied
/// command; clients diff it for property updates. `current_item` and
/// `next_item` carry the full items so renderers and prefetchers do
/// not need a second lookup channel.
// No `schemars` derive: `LayerConfig` has no `JsonSchema` impl -
// the wire-mapping layer lands with the interface crates in Phase 4.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WallpaperSnapshot {
    /// The active scene.
    pub active_scene: SceneId,
    /// The currently playing playlist (`None` while no playlist is
    /// loaded, e.g. an empty scene).
    pub active_playlist: Option<PlaylistId>,
    /// The currently rendered item's id, if any.
    pub current_wallpaper: Option<WallpaperId>,
    /// The currently rendered playlist item, if any.
    pub current_item: Option<PlaylistItem>,
    /// The item the next natural advance will land on (prefetch
    /// hint for renderers; `None` at a hard playlist end).
    pub next_item: Option<PlaylistItem>,
    /// Playback state of the active item.
    pub playback: PlaybackState,
    /// Content orientation.
    pub orientation: SceneOrientation,
    /// Item transition (kind plus duration).
    pub transition: Transition,
    /// Image fit mode.
    pub fit_mode: FitMode,
    /// Video volume.
    pub volume: Volume,
    /// Surface visibility.
    pub visible: bool,
    /// Engine lifecycle.
    pub lifecycle: LifecycleState,
    /// Effective layer-shell configuration: global `[layer]` merged
    /// with the active scene's overrides.
    pub layer: LayerConfig,
    /// All configured playlists (interface listing + CRUD
    /// validation; `PlaylistDefined`/`PlaylistRemoved` flip it).
    pub playlists: Vec<Playlist>,
    /// All configured playlist rotations.
    pub rotations: Vec<PlaylistRotation>,
    /// All configured scenes.
    pub scenes: Vec<Scene>,
}
