use serde_json::Value;
use wallpaper_engine_model::EffectName;
use wallpaper_engine_model::EffectParams;

/// `Effect` payload of a [`crate::api::SourceObject`]: the effect
/// name plus its free-form parameter table.
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct EffectSourceObject {
    /// Registered effect name (`water`, `space`, ...).
    pub name: EffectName,
    /// Effect parameters as a JSON object.
    pub params: Value,
}

impl EffectSourceObject {
    /// Projects a domain `Effect` source onto the wire shape.
    pub fn new(name: EffectName, params: &EffectParams) -> Self {
        Self {
            name,
            params: params.as_value().clone(),
        }
    }
}
