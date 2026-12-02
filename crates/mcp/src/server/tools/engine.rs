//! Engine tools - visibility, lifecycle, config persistence,
//! current state.

use crate::server::WallpaperMcp;
use crate::server::helpers::applied_result;
use crate::server::helpers::dispatch;
use crate::server::helpers::json_result;
use crate::tool_args::SetVisibleArgs;
use rmcp::ErrorData;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::tool;
use rmcp::tool_router;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::WallpaperCommand;

/// Engine tools: `get_current`, `set_visible`, `suspend`, `resume`,
/// `save_config`, `reload`.
#[tool_router(router = engine_router, vis = "pub(crate)")]
impl WallpaperMcp {
    /// The full current engine snapshot.
    #[tool(description = "Get the full current engine snapshot")]
    pub(crate) async fn get_current(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.handle.snapshot())
    }

    /// Show or hide the surface.
    #[tool(description = "Show or hide the wallpaper surface; engine state persists while hidden")]
    pub(crate) async fn set_visible(&self, Parameters(args): Parameters<SetVisibleArgs>) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::SetVisible(args.visible), |event| {
            matches!(event, DomainEvent::VisibilityChanged { .. })
        })
        .await?;
        applied_result(&confirmed)
    }

    /// Suspend the engine.
    #[tool(description = "Suspend the engine: render surfaces tear down, the item clock freezes")]
    pub(crate) async fn suspend(&self) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::Suspend, |event| {
            matches!(
                event,
                DomainEvent::LifecycleChanged {
                    state: LifecycleState::Suspended
                }
            )
        })
        .await?;
        applied_result(&confirmed)
    }

    /// Resume the engine after a suspend.
    #[tool(description = "Resume the engine after a suspend: surfaces rebuild")]
    pub(crate) async fn resume(&self) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::Resume, |event| {
            matches!(
                event,
                DomainEvent::LifecycleChanged {
                    state: LifecycleState::Running
                }
            )
        })
        .await?;
        applied_result(&confirmed)
    }

    /// Persist the configuration to disk.
    #[tool(description = "Persist the current configuration to disk")]
    pub(crate) async fn save_config(&self) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::SaveConfig, |event| matches!(event, DomainEvent::ConfigSaved)).await?;
        applied_result(&confirmed)
    }

    /// Reload the configuration from disk.
    #[tool(description = "Reload the configuration from disk")]
    pub(crate) async fn reload(&self) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::Reload, |event| matches!(event, DomainEvent::ConfigReloaded)).await?;
        applied_result(&confirmed)
    }
}
