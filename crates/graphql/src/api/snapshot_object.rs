use crate::api::ItemObject;
use crate::api::OrientationObject;
use crate::api::PlaylistObject;
use crate::api::RotationObject;
use crate::api::SceneObject;
use wallpaper_engine_model::FitMode;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::Transition;
use wallpaper_engine_model::Volume;
use wallpaper_engine_model::WallpaperId;
use wallpaper_engine_model::WallpaperSnapshot;

/// A `WallpaperSnapshot` projected for the wire: items, orientation
/// and collections flattened to their `*Object` shapes; `layer`
/// stays off the wire (`LayerConfig` has no GraphQL binding yet).
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct SnapshotObject {
    /// The active scene.
    pub active_scene: SceneId,
    /// The currently playing playlist.
    pub active_playlist: Option<PlaylistId>,
    /// The currently rendered item's id.
    pub current_wallpaper: Option<WallpaperId>,
    /// The currently rendered playlist item.
    pub current_item: Option<ItemObject>,
    /// The item the next natural advance will land on.
    pub next_item: Option<ItemObject>,
    /// Playback state of the active item.
    pub playback: PlaybackState,
    /// Content orientation.
    pub orientation: OrientationObject,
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
    pub playlists: Vec<PlaylistObject>,
    /// All configured playlist rotations.
    pub rotations: Vec<RotationObject>,
    /// All configured scenes.
    pub scenes: Vec<SceneObject>,
}

impl From<&WallpaperSnapshot> for SnapshotObject {
    fn from(snapshot: &WallpaperSnapshot) -> Self {
        Self {
            active_scene: snapshot.active_scene.clone(),
            active_playlist: snapshot.active_playlist.clone(),
            current_wallpaper: snapshot.current_wallpaper.clone(),
            current_item: snapshot.current_item.as_ref().map(ItemObject::from),
            next_item: snapshot.next_item.as_ref().map(ItemObject::from),
            playback: snapshot.playback,
            orientation: OrientationObject::from(snapshot.orientation),
            transition: snapshot.transition,
            fit_mode: snapshot.fit_mode,
            volume: snapshot.volume,
            visible: snapshot.visible,
            lifecycle: snapshot.lifecycle,
            playlists: snapshot.playlists.iter().map(PlaylistObject::from).collect(),
            rotations: snapshot.rotations.iter().map(RotationObject::from).collect(),
            scenes: snapshot.scenes.iter().map(SceneObject::from).collect(),
        }
    }
}
