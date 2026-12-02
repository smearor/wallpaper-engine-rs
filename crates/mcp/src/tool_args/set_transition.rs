//! `SetTransitionArgs` - arguments for the `set_transition` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::TransitionKind;

/// Arguments for the `set_transition` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetTransitionArgs {
    /// New item transition kind
    /// (`crossfade`/`fade`/`slide`/`rotate`/`zoom`).
    pub kind: TransitionKind,
}
