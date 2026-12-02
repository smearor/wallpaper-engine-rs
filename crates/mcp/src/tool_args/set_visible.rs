//! `SetVisibleArgs` - arguments for the `set_visible` tool.

use schemars::JsonSchema;
use serde::Deserialize;

/// Arguments for the `set_visible` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetVisibleArgs {
    /// `true` shows the surface, `false` hides it (engine state
    /// persists while hidden).
    pub visible: bool,
}
