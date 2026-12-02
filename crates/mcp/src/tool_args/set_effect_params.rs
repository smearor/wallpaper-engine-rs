//! `SetEffectParamsArgs` - arguments for the `set_effect_params`
//! tool.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use wallpaper_engine_model::PlaylistId;

/// Arguments for the `set_effect_params` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetEffectParamsArgs {
    /// The playlist whose `effect` items are re-parameterized.
    pub playlist: PlaylistId,
    /// Free-form effect parameters (a JSON object).
    pub params: Value,
}
