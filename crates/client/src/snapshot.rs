//! `Snapshot` - the client's view of the engine snapshot. The wire
//! projection omits `layer` (`LayerConfig` has no GraphQL binding
//! yet), so this is a distinct type from `model::WallpaperSnapshot`
//! rather than a partial reconstruction of it; everything else maps
//! to real model types.

use wallpaper_engine_model::FitMode;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::PlaylistRotation;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::Transition;
use wallpaper_engine_model::Volume;
use wallpaper_engine_model::WallpaperId;

use crate::Scene;

/// The engine snapshot as the GraphQL API reports it - full engine
/// state for queries: playback, orientation, collections, minus the
/// effective layer-shell configuration (not on the wire).
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// The active scene.
    pub active_scene: SceneId,
    /// The currently playing playlist.
    pub active_playlist: Option<PlaylistId>,
    /// The currently rendered item's id.
    pub current_wallpaper: Option<WallpaperId>,
    /// The currently rendered playlist item.
    pub current_item: Option<PlaylistItem>,
    /// The item the next natural advance will land on.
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
    /// All configured playlists.
    pub playlists: Vec<Playlist>,
    /// All configured playlist rotations.
    pub rotations: Vec<PlaylistRotation>,
    /// All configured scenes (wire projection - no `layer`).
    pub scenes: Vec<Scene>,
}
