//! Playback tools - transport control and playback settings.

use crate::server::WallpaperMcp;
use crate::server::helpers::applied_result;
use crate::server::helpers::dispatch;
use crate::server::helpers::ensure_wallpaper;
use crate::tool_args::SelectArgs;
use crate::tool_args::SetFitModeArgs;
use crate::tool_args::SetTransitionArgs;
use crate::tool_args::SetVolumeArgs;
use rmcp::ErrorData;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::tool;
use rmcp::tool_router;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::WallpaperCommand;

/// Playback tools: `play`/`pause`/`stop`/`next`/`previous`/`select`,
/// `set_volume`/`set_fit_mode`/`set_transition`.
#[tool_router(router = playback_router, vis = "pub(crate)")]
impl WallpaperMcp {
    /// Resume playback.
    #[tool(description = "Resume wallpaper playback")]
    pub(crate) async fn play(&self) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::Play, |event| matches!(event, DomainEvent::PlaybackChanged { .. })).await?;
        applied_result(&confirmed)
    }

    /// Pause playback.
    #[tool(description = "Pause wallpaper playback")]
    pub(crate) async fn pause(&self) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::Pause, |event| matches!(event, DomainEvent::PlaybackChanged { .. })).await?;
        applied_result(&confirmed)
    }

    /// Stop playback.
    #[tool(description = "Stop wallpaper playback")]
    pub(crate) async fn stop(&self) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::Stop, |event| matches!(event, DomainEvent::PlaybackChanged { .. })).await?;
        applied_result(&confirmed)
    }

    /// Advance to the next item.
    #[tool(description = "Advance to the next wallpaper item")]
    pub(crate) async fn next(&self) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::Next, |event| matches!(event, DomainEvent::WallpaperChanged { .. })).await?;
        applied_result(&confirmed)
    }

    /// Go back to the previous item.
    #[tool(description = "Go back to the previous wallpaper item")]
    pub(crate) async fn previous(&self) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::Previous, |event| matches!(event, DomainEvent::WallpaperChanged { .. })).await?;
        applied_result(&confirmed)
    }

    /// Jump to a specific item by id.
    #[tool(description = "Jump to a specific wallpaper item by id; rejects unknown ids")]
    pub(crate) async fn select(&self, Parameters(args): Parameters<SelectArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_wallpaper(&self.handle, &args.id)?;
        let confirmed = dispatch(&self.handle, WallpaperCommand::Select(args.id.clone()), |event| {
            matches!(event, DomainEvent::WallpaperChanged { .. })
        })
        .await?;
        applied_result(&confirmed)
    }

    /// Set the video volume.
    #[tool(description = "Set the video volume (0.0..=1.0, clamped)")]
    pub(crate) async fn set_volume(&self, Parameters(args): Parameters<SetVolumeArgs>) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::SetVolume(args.volume), |event| {
            matches!(event, DomainEvent::VolumeChanged { .. })
        })
        .await?;
        applied_result(&confirmed)
    }

    /// Set the image fit mode.
    #[tool(description = "Set the image fit mode (fill/fit/stretch/tile)")]
    pub(crate) async fn set_fit_mode(&self, Parameters(args): Parameters<SetFitModeArgs>) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::SetFitMode(args.fit), |event| {
            matches!(event, DomainEvent::FitModeChanged { .. })
        })
        .await?;
        applied_result(&confirmed)
    }

    /// Set the item transition kind.
    #[tool(description = "Set the item transition kind (crossfade/fade/slide/rotate/zoom)")]
    pub(crate) async fn set_transition(&self, Parameters(args): Parameters<SetTransitionArgs>) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::SetTransition(args.kind), |event| {
            matches!(event, DomainEvent::TransitionChanged { .. })
        })
        .await?;
        applied_result(&confirmed)
    }
}
