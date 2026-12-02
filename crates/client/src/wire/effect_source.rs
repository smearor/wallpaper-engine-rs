//! `EffectSourceObject` - the `effect` source payload (`name` +
//! free-form `params`).

use serde::Deserialize;
use serde_json::Value;
use wallpaper_engine_model::EffectName;

/// The GraphQL `EffectSourceObject`: a registered effect name plus
/// its parameter object.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct EffectSourceObject {
    /// Registered effect name (`water`, `space`, ...).
    pub name: EffectName,
    /// Effect parameters as a JSON object.
    pub params: Value,
}
