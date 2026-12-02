//! `SetOrientationArgs` - arguments for the `set_orientation` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::SceneOrientation;

/// Arguments for the `set_orientation` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetOrientationArgs {
    /// New orientation - `{"seat": {"anchor": ..., "offset": ...}}`
    /// for seat-bound content, `{"degrees": ...}` for an absolute
    /// angle.
    pub orientation: SceneOrientation,
}
