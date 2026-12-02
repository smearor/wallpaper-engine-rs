//! `SetFitModeArgs` - arguments for the `set_fit_mode` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::FitMode;

/// Arguments for the `set_fit_mode` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetFitModeArgs {
    /// New image fit mode (`fill`/`fit`/`stretch`/`tile`).
    pub fit: FitMode,
}
