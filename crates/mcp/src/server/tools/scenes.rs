//! Scene tools - scene switching, orientation, scene CRUD.

use crate::server::WallpaperMcp;
use crate::server::helpers::applied_result;
use crate::server::helpers::dispatch;
use crate::server::helpers::ensure_scene;
use crate::server::helpers::json_result;
use crate::tool_args::GetSceneArgs;
use crate::tool_args::RemoveSceneArgs;
use crate::tool_args::SetOrientationArgs;
use crate::tool_args::SetSceneArgs;
use crate::tool_args::UpsertSceneArgs;
use rmcp::ErrorData;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::tool;
use rmcp::tool_router;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::WallpaperCommand;

/// Scene tools: `set_scene`, `set_orientation`, `list_scenes`,
/// `get_scene`, `upsert_scene`, `remove_scene`.
#[tool_router(router = scenes_router, vis = "pub(crate)")]
impl WallpaperMcp {
    /// Switch the active scene.
    #[tool(description = "Switch the active scene; rejects unknown scene ids")]
    pub(crate) async fn set_scene(&self, Parameters(args): Parameters<SetSceneArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_scene(&self.handle, &args.id)?;
        let confirmed = dispatch(&self.handle, WallpaperCommand::SetScene(args.id.clone()), |event| {
            matches!(event, DomainEvent::SceneChanged { .. })
        })
        .await?;
        applied_result(&confirmed)
    }

    /// Set the content orientation.
    #[tool(description = "Set the content orientation: {\"seat\": {\"side\": \"top\", \"offset\": 0.5}} or {\"degrees\": 90}")]
    pub(crate) async fn set_orientation(&self, Parameters(args): Parameters<SetOrientationArgs>) -> Result<CallToolResult, ErrorData> {
        let confirmed = dispatch(&self.handle, WallpaperCommand::SetOrientation(args.orientation), |event| {
            matches!(event, DomainEvent::OrientationChanged { .. })
        })
        .await?;
        applied_result(&confirmed)
    }

    /// All configured scenes.
    #[tool(description = "List all configured scenes")]
    pub(crate) async fn list_scenes(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.handle.snapshot().scenes)
    }

    /// One scene by id.
    #[tool(description = "Get one scene by id; rejects unknown scene ids")]
    pub(crate) async fn get_scene(&self, Parameters(args): Parameters<GetSceneArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_scene(&self.handle, &args.id)?;
        let scene = self.handle.snapshot().scenes.iter().find(|scene| scene.id == args.id).cloned();
        match scene {
            Some(scene) => json_result(&scene),
            None => Err(ErrorData::invalid_params(format!("unknown scene: {}", args.id), None)),
        }
    }

    /// Create or update a scene.
    #[tool(description = "Create or update a scene (id derived from name; layer overrides stay config-side)")]
    pub(crate) async fn upsert_scene(&self, Parameters(args): Parameters<UpsertSceneArgs>) -> Result<CallToolResult, ErrorData> {
        let mut scene = Scene::new(SceneId::new(args.name.as_str()), args.name, args.content);
        if let Some(orientation) = args.orientation {
            scene.orientation = orientation;
        }
        if let Some(transition) = args.transition {
            scene.transition = transition;
        }
        let confirmed = dispatch(&self.handle, WallpaperCommand::UpsertScene(scene), |event| matches!(event, DomainEvent::SceneDefined { .. })).await?;
        applied_result(&confirmed)
    }

    /// Remove a scene by id.
    #[tool(description = "Remove a scene by id; rejects unknown scene ids")]
    pub(crate) async fn remove_scene(&self, Parameters(args): Parameters<RemoveSceneArgs>) -> Result<CallToolResult, ErrorData> {
        ensure_scene(&self.handle, &args.id)?;
        let confirmed = dispatch(&self.handle, WallpaperCommand::RemoveScene(args.id.clone()), |event| {
            matches!(event, DomainEvent::SceneRemoved { .. })
        })
        .await?;
        applied_result(&confirmed)
    }
}
