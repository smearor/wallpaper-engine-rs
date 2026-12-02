//! `UpsertSceneArgs` - arguments for the `upsert_scene` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::SceneContent;
use wallpaper_engine_model::SceneName;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::Transition;

/// Arguments for the `upsert_scene` tool.
///
/// Flat fields because `Scene` carries a `LayerConfig`, which has no
/// JSON-schema binding - `layer` overrides stay off the wire.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct UpsertSceneArgs {
    /// Display name; also becomes the scene id.
    pub name: SceneName,
    /// What the scene plays.
    pub content: SceneContent,
    /// Content orientation (default `0` degrees).
    pub orientation: Option<SceneOrientation>,
    /// Item transition (default crossfade/800 ms).
    pub transition: Option<Transition>,
}
