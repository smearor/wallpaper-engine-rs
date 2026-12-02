use async_graphql::Context;
use async_graphql::Object;
use async_graphql::Result;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_runtime::WallpaperHandle;

use crate::api::PlaylistObject;
use crate::api::RotationObject;
use crate::api::SceneObject;
use crate::api::SnapshotObject;

/// Read-side of the wallpaper engine: the current snapshot and the
/// configured collections.
#[derive(Debug, Default)]
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    /// The full current engine snapshot.
    async fn current(&self, context: &Context<'_>) -> Result<SnapshotObject> {
        let handle = context.data::<WallpaperHandle>()?;
        Ok(SnapshotObject::from(&handle.snapshot()))
    }

    /// All configured playlists.
    async fn playlists(&self, context: &Context<'_>) -> Result<Vec<PlaylistObject>> {
        let handle = context.data::<WallpaperHandle>()?;
        Ok(handle.snapshot().playlists.iter().map(PlaylistObject::from).collect())
    }

    /// One playlist by id, `null` when unknown.
    async fn playlist(&self, context: &Context<'_>, id: PlaylistId) -> Result<Option<PlaylistObject>> {
        let handle = context.data::<WallpaperHandle>()?;
        Ok(handle.snapshot().playlists.iter().find(|playlist| playlist.id == id).map(PlaylistObject::from))
    }

    /// All configured playlist rotations.
    async fn rotations(&self, context: &Context<'_>) -> Result<Vec<RotationObject>> {
        let handle = context.data::<WallpaperHandle>()?;
        Ok(handle.snapshot().rotations.iter().map(RotationObject::from).collect())
    }

    /// All configured scenes.
    async fn scenes(&self, context: &Context<'_>) -> Result<Vec<SceneObject>> {
        let handle = context.data::<WallpaperHandle>()?;
        Ok(handle.snapshot().scenes.iter().map(SceneObject::from).collect())
    }

    /// The current playback state.
    async fn playback(&self, context: &Context<'_>) -> Result<PlaybackState> {
        let handle = context.data::<WallpaperHandle>()?;
        Ok(handle.snapshot().playback)
    }

    /// The current lifecycle state.
    async fn lifecycle(&self, context: &Context<'_>) -> Result<LifecycleState> {
        let handle = context.data::<WallpaperHandle>()?;
        Ok(handle.snapshot().lifecycle)
    }
}
