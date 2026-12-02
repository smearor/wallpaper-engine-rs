//! Playlist tools - playlist switching, rotation, effect params,
//! playlist CRUD.

use crate::server::WallpaperMcp;
use crate::server::helpers::applied_result;
use crate::server::helpers::dispatch;
use crate::server::helpers::ensure_playlist;
use crate::server::helpers::ensure_rotation;
use crate::server::helpers::json_result;
use crate::tool_args::GetPlaylistArgs;
use crate::tool_args::GetRotationArgs;
use crate::tool_args::RemovePlaylistArgs;
use crate::tool_args::SetEffectParamsArgs;
use crate::tool_args::SetPlaylistArgs;
use crate::tool_args::SetRotationArgs;
use crate::tool_args::UpsertPlaylistArgs;
use rmcp::ErrorData;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::tool;
use rmcp::tool_router;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::EffectParams;
use wallpaper_engine_model::WallpaperCommand;

/// Playlist tools: `set_playlist`, `set_rotation`,
/// `set_effect_params`, `list_playlists`, `get_playlist`,
/// `list_rotations`, `get_rotation`, `upsert_playlist`,
/// `remove_playlist`.
#[tool_router(router = playlists_router, vis = "pub(crate)")]
impl WallpaperMcp {
    /// Switch the active playlist.
    #[tool(description = "Switch the active playlist; rejects unknown playlist ids")]
    pub(crate) async fn set_playlist(&self, Parameters(args): Parameters<SetPlaylistArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_playlist(&self.handle, &args.id)?;
        let confirmed = dispatch(&self.handle, WallpaperCommand::SetPlaylist(args.id.clone()), |event| {
            matches!(event, DomainEvent::PlaylistChanged { .. })
        })
        .await?;
        applied_result(&confirmed)
    }

    /// Start or stop a named playlist rotation.
    #[tool(description = "Start (enabled=true) or stop a named playlist rotation; rejects unknown rotation names")]
    pub(crate) async fn set_rotation(&self, Parameters(args): Parameters<SetRotationArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_rotation(&self.handle, &args.name)?;
        let confirmed = dispatch(
            &self.handle,
            WallpaperCommand::SetRotation {
                name: args.name.clone(),
                enabled: args.enabled,
            },
            |event| matches!(event, DomainEvent::PlaylistChanged { .. }),
        )
        .await?;
        applied_result(&confirmed)
    }

    /// Replace the parameters of every `effect` item in a playlist.
    #[tool(description = "Replace the parameters of every effect item in a playlist; rejects unknown playlist ids")]
    pub(crate) async fn set_effect_params(&self, Parameters(args): Parameters<SetEffectParamsArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_playlist(&self.handle, &args.playlist)?;
        let confirmed = dispatch(
            &self.handle,
            WallpaperCommand::SetEffectParams {
                playlist: args.playlist.clone(),
                params: EffectParams::new(args.params),
            },
            |event| matches!(event, DomainEvent::EffectParamsChanged { .. }),
        )
        .await?;
        applied_result(&confirmed)
    }

    /// All configured playlists.
    #[tool(description = "List all configured playlists")]
    pub(crate) async fn list_playlists(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.handle.snapshot().playlists)
    }

    /// One playlist by id.
    #[tool(description = "Get one playlist by id; rejects unknown playlist ids")]
    pub(crate) async fn get_playlist(&self, Parameters(args): Parameters<GetPlaylistArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_playlist(&self.handle, &args.id)?;
        let playlist = self.handle.snapshot().playlists.iter().find(|playlist| playlist.id == args.id).cloned();
        match playlist {
            Some(playlist) => json_result(&playlist),
            None => Err(ErrorData::invalid_params(format!("unknown playlist: {}", args.id), None)),
        }
    }

    /// All configured playlist rotations.
    #[tool(description = "List all configured playlist rotations")]
    pub(crate) async fn list_rotations(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.handle.snapshot().rotations)
    }

    /// One rotation by name.
    #[tool(description = "Get one rotation by name; rejects unknown rotation names")]
    pub(crate) async fn get_rotation(&self, Parameters(args): Parameters<GetRotationArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_rotation(&self.handle, &args.name)?;
        let rotation = self.handle.snapshot().rotations.iter().find(|rotation| rotation.name == args.name).cloned();
        match rotation {
            Some(rotation) => json_result(&rotation),
            None => Err(ErrorData::invalid_params(format!("unknown rotation: {}", args.name), None)),
        }
    }

    /// Create or update a playlist.
    #[tool(description = "Create or update a playlist (id derived from name)")]
    pub(crate) async fn upsert_playlist(&self, Parameters(args): Parameters<UpsertPlaylistArgs>) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::UpsertPlaylist(args.playlist), |event| {
            matches!(event, DomainEvent::PlaylistDefined { .. })
        })
        .await?;
        applied_result(&confirmed)
    }

    /// Remove a playlist by id.
    #[tool(description = "Remove a playlist by id; rejects unknown playlist ids")]
    pub(crate) async fn remove_playlist(&self, Parameters(args): Parameters<RemovePlaylistArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_playlist(&self.handle, &args.id)?;
        let confirmed = dispatch(&self.handle, WallpaperCommand::RemovePlaylist(args.id.clone()), |event| {
            matches!(event, DomainEvent::PlaylistRemoved { .. })
        })
        .await?;
        applied_result(&confirmed)
    }
}
