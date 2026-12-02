//! `SetVolumeArgs` - arguments for the `set_volume` tool.

use schemars::JsonSchema;
use serde::Deserialize;
use wallpaper_engine_model::Volume;

/// Arguments for the `set_volume` tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetVolumeArgs {
    /// New video volume (`0.0`..=`1.0`).
    pub volume: Volume,
}
