//! `SnapshotObject` - the `WallpaperSnapshot` wire projection;
//! `layer` is not on the wire, so it decodes to the client's
//! [`crate::Snapshot`] view, not the model type.

use crate::ClientError;
use crate::Snapshot;
use crate::wire::ItemObject;
use crate::wire::OrientationObject;
use crate::wire::PlaylistObject;
use crate::wire::RotationObject;
use crate::wire::SceneObject;
use crate::wire::Screaming;
use crate::wire::TransitionObject;
use serde::Deserialize;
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

/// The GraphQL `SnapshotObject`: the full engine snapshot minus
/// `layer` (which has no GraphQL binding yet).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SnapshotObject {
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
    pub playback: Screaming<PlaybackState>,
    /// Content orientation.
    pub orientation: OrientationObject,
    /// Item transition (kind plus duration).
    pub transition: TransitionObject,
    /// Image fit mode.
    pub fit_mode: Screaming<FitMode>,
    /// Video volume.
    pub volume: Volume,
    /// Surface visibility.
    pub visible: bool,
    /// Engine lifecycle.
    pub lifecycle: Screaming<LifecycleState>,
    /// All configured playlists.
    pub playlists: Vec<PlaylistObject>,
    /// All configured playlist rotations.
    pub rotations: Vec<RotationObject>,
    /// All configured scenes.
    pub scenes: Vec<SceneObject>,
}

impl TryFrom<SnapshotObject> for Snapshot {
    type Error = ClientError;

    fn try_from(object: SnapshotObject) -> Result<Self, Self::Error> {
        Ok(Snapshot {
            active_scene: object.active_scene,
            active_playlist: object.active_playlist,
            current_wallpaper: object.current_wallpaper,
            current_item: object.current_item.map(PlaylistItem::try_from).transpose()?,
            next_item: object.next_item.map(PlaylistItem::try_from).transpose()?,
            playback: object.playback.0,
            orientation: SceneOrientation::try_from(object.orientation)?,
            transition: Transition::from(object.transition),
            fit_mode: object.fit_mode.0,
            volume: object.volume,
            visible: object.visible,
            lifecycle: object.lifecycle.0,
            playlists: object.playlists.into_iter().map(Playlist::try_from).collect::<Result<_, _>>()?,
            rotations: object.rotations.into_iter().map(PlaylistRotation::from).collect(),
            scenes: object.scenes.into_iter().map(crate::Scene::try_from).collect::<Result<_, _>>()?,
        })
    }
}
