use async_graphql::Context;
use async_graphql::Error;
use async_graphql::Object;
use async_graphql::Result;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::EffectParams;
use wallpaper_engine_model::FitMode;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::TransitionKind;
use wallpaper_engine_model::Volume;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_model::WallpaperId;
use wallpaper_engine_model::WallpaperSnapshot;
use wallpaper_engine_runtime::WallpaperHandle;

use crate::api::Applied;
use crate::api::dispatch;
use crate::schema::input::OrientationInput;
use crate::schema::input::PlaylistInput;
use crate::schema::input::SceneInput;

/// Write-side of the wallpaper engine: every `WallpaperCommand`
/// exposed 1:1, confirmed through the runtime (`Applied` carries the
/// emitted event plus the post-application snapshot).
#[derive(Debug, Default)]
pub struct MutationRoot;

impl MutationRoot {
    fn handle(context: &Context<'_>) -> Result<WallpaperHandle> {
        context.data::<WallpaperHandle>().cloned()
    }

    /// Rejects an unknown playlist id before dispatching.
    fn ensure_playlist(snapshot: &WallpaperSnapshot, id: &PlaylistId) -> Result<()> {
        if snapshot.playlists.iter().any(|playlist| &playlist.id == id) {
            return Ok(());
        }
        Err(Error::new(format!("unknown playlist: {id}")))
    }

    /// Rejects an unknown scene id before dispatching.
    fn ensure_scene(snapshot: &WallpaperSnapshot, id: &SceneId) -> Result<()> {
        if snapshot.scenes.iter().any(|scene| &scene.id == id) {
            return Ok(());
        }
        Err(Error::new(format!("unknown scene: {id}")))
    }

    /// Rejects an unknown rotation name before dispatching.
    fn ensure_rotation(snapshot: &WallpaperSnapshot, name: &RotationName) -> Result<()> {
        if snapshot.rotations.iter().any(|rotation| &rotation.name == name) {
            return Ok(());
        }
        Err(Error::new(format!("unknown rotation: {name}")))
    }

    /// Rejects an unknown wallpaper item id before dispatching.
    fn ensure_wallpaper(snapshot: &WallpaperSnapshot, id: &WallpaperId) -> Result<()> {
        let known = snapshot.playlists.iter().flat_map(|playlist| playlist.items.iter()).any(|item| &item.id == id);
        if known {
            return Ok(());
        }
        Err(Error::new(format!("unknown wallpaper item: {id}")))
    }
}

#[Object]
impl MutationRoot {
    /// Resume playback.
    async fn play(&self, context: &Context<'_>) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::Play, |event| matches!(event, DomainEvent::PlaybackChanged { .. })).await
    }

    /// Pause playback.
    async fn pause(&self, context: &Context<'_>) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::Pause, |event| matches!(event, DomainEvent::PlaybackChanged { .. })).await
    }

    /// Stop playback.
    async fn stop(&self, context: &Context<'_>) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::Stop, |event| matches!(event, DomainEvent::PlaybackChanged { .. })).await
    }

    /// Advance to the next item.
    async fn next(&self, context: &Context<'_>) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::Next, |event| matches!(event, DomainEvent::WallpaperChanged { .. })).await
    }

    /// Go back to the previous item.
    async fn previous(&self, context: &Context<'_>) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::Previous, |event| {
            matches!(event, DomainEvent::WallpaperChanged { .. })
        })
        .await
    }

    /// Jump to a specific item by id.
    async fn select(&self, context: &Context<'_>, id: WallpaperId) -> Result<Applied> {
        let handle = Self::handle(context)?;
        Self::ensure_wallpaper(&handle.snapshot(), &id)?;
        dispatch(
            &handle,
            WallpaperCommand::Select(id.clone()),
            move |event| matches!(event, DomainEvent::WallpaperChanged { wallpaper } if wallpaper == &id),
        )
        .await
    }

    /// Switch the active scene.
    async fn set_scene(&self, context: &Context<'_>, id: SceneId) -> Result<Applied> {
        let handle = Self::handle(context)?;
        Self::ensure_scene(&handle.snapshot(), &id)?;
        dispatch(
            &handle,
            WallpaperCommand::SetScene(id.clone()),
            move |event| matches!(event, DomainEvent::SceneChanged { scene } if scene == &id),
        )
        .await
    }

    /// Switch the active playlist.
    async fn set_playlist(&self, context: &Context<'_>, id: PlaylistId) -> Result<Applied> {
        let handle = Self::handle(context)?;
        Self::ensure_playlist(&handle.snapshot(), &id)?;
        dispatch(
            &handle,
            WallpaperCommand::SetPlaylist(id.clone()),
            move |event| matches!(event, DomainEvent::PlaylistChanged { playlist, .. } if playlist == &id),
        )
        .await
    }

    /// Start or stop a named playlist rotation.
    async fn set_rotation(&self, context: &Context<'_>, name: RotationName, enabled: bool) -> Result<Applied> {
        let handle = Self::handle(context)?;
        Self::ensure_rotation(&handle.snapshot(), &name)?;
        dispatch(&handle, WallpaperCommand::SetRotation { name, enabled }, |event| {
            matches!(event, DomainEvent::PlaylistChanged { .. })
        })
        .await
    }

    /// Set the content orientation (`seat` or `degrees`, one of).
    async fn set_orientation(&self, context: &Context<'_>, orientation: OrientationInput) -> Result<Applied> {
        let orientation = SceneOrientation::try_from(orientation)?;
        dispatch(&Self::handle(context)?, WallpaperCommand::SetOrientation(orientation), |event| {
            matches!(event, DomainEvent::OrientationChanged { .. })
        })
        .await
    }

    /// Show or hide the surface.
    async fn set_visible(&self, context: &Context<'_>, visible: bool) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::SetVisible(visible), |event| {
            matches!(event, DomainEvent::VisibilityChanged { .. })
        })
        .await
    }

    /// Suspend the engine: teardown of the render surfaces, frozen
    /// clock.
    async fn suspend(&self, context: &Context<'_>) -> Result<Applied> {
        dispatch(
            &Self::handle(context)?,
            WallpaperCommand::Suspend,
            |event| matches!(event, DomainEvent::LifecycleChanged { state } if *state == LifecycleState::Suspended),
        )
        .await
    }

    /// Resume the engine after a suspend.
    async fn resume(&self, context: &Context<'_>) -> Result<Applied> {
        dispatch(
            &Self::handle(context)?,
            WallpaperCommand::Resume,
            |event| matches!(event, DomainEvent::LifecycleChanged { state } if *state == LifecycleState::Running),
        )
        .await
    }

    /// Set the video volume (`0.0`..=`1.0`).
    async fn set_volume(&self, context: &Context<'_>, volume: f64) -> Result<Applied> {
        let volume = Volume::new(volume as f32);
        dispatch(&Self::handle(context)?, WallpaperCommand::SetVolume(volume), |event| {
            matches!(event, DomainEvent::VolumeChanged { .. })
        })
        .await
    }

    /// Set the image fit mode.
    async fn set_fit_mode(&self, context: &Context<'_>, fit: FitMode) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::SetFitMode(fit), |event| {
            matches!(event, DomainEvent::FitModeChanged { .. })
        })
        .await
    }

    /// Set the item transition kind.
    async fn set_transition(&self, context: &Context<'_>, kind: TransitionKind) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::SetTransition(kind), |event| {
            matches!(event, DomainEvent::TransitionChanged { .. })
        })
        .await
    }

    /// Replace the parameters of every `effect` item in `playlist`.
    async fn set_effect_params(&self, context: &Context<'_>, playlist: PlaylistId, params: serde_json::Value) -> Result<Applied> {
        let handle = Self::handle(context)?;
        Self::ensure_playlist(&handle.snapshot(), &playlist)?;
        dispatch(
            &handle,
            WallpaperCommand::SetEffectParams {
                playlist,
                params: EffectParams::new(params),
            },
            |event| matches!(event, DomainEvent::EffectParamsChanged { .. }),
        )
        .await
    }

    /// Create or update a playlist (id derived from `name`).
    async fn upsert_playlist(&self, context: &Context<'_>, playlist: PlaylistInput) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::UpsertPlaylist(playlist.try_into()?), |event| {
            matches!(event, DomainEvent::PlaylistDefined { .. })
        })
        .await
    }

    /// Remove a playlist by id.
    async fn remove_playlist(&self, context: &Context<'_>, id: PlaylistId) -> Result<Applied> {
        let handle = Self::handle(context)?;
        Self::ensure_playlist(&handle.snapshot(), &id)?;
        dispatch(&handle, WallpaperCommand::RemovePlaylist(id), |event| matches!(event, DomainEvent::PlaylistRemoved { .. })).await
    }

    /// Create or update a scene (id derived from `name`).
    async fn upsert_scene(&self, context: &Context<'_>, scene: SceneInput) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::UpsertScene(scene.try_into()?), |event| {
            matches!(event, DomainEvent::SceneDefined { .. })
        })
        .await
    }

    /// Remove a scene by id.
    async fn remove_scene(&self, context: &Context<'_>, id: SceneId) -> Result<Applied> {
        let handle = Self::handle(context)?;
        Self::ensure_scene(&handle.snapshot(), &id)?;
        dispatch(&handle, WallpaperCommand::RemoveScene(id), |event| matches!(event, DomainEvent::SceneRemoved { .. })).await
    }

    /// Persist the current configuration to disk.
    async fn save_config(&self, context: &Context<'_>) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::SaveConfig, |event| matches!(event, DomainEvent::ConfigSaved)).await
    }

    /// Reload the configuration from disk.
    async fn reload(&self, context: &Context<'_>) -> Result<Applied> {
        dispatch(&Self::handle(context)?, WallpaperCommand::Reload, |event| matches!(event, DomainEvent::ConfigReloaded)).await
    }
}
