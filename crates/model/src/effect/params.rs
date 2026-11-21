use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

/// Free-form effect parameters.
///
/// A JSON object merged over the effect's registered defaults;
/// per-item `params` tables in the TOML configuration convert to
/// this representation at load time. Wire adapters transport it as
/// `serde_json::Value` (GraphQL `JSON!`, MCP arguments); D-Bus maps
/// it onto `a{sv}`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct EffectParams(Value);

impl EffectParams {
    /// Creates parameters from a JSON value; non-object values are
    /// legal but meaningless - effects only read keys of objects.
    pub fn new(value: Value) -> Self {
        Self(value)
    }

    /// Empty parameters - the effect runs on its defaults.
    pub fn empty() -> Self {
        Self(Value::Object(serde_json::Map::new()))
    }

    /// The parameter object for merging over effect defaults.
    pub fn as_value(&self) -> &Value {
        &self.0
    }

    /// Merges `self` over `defaults`: keys present here win.
    pub fn merged_over(&self, defaults: &EffectParams) -> EffectParams {
        let mut merged = defaults.as_value().as_object().cloned().unwrap_or_default();
        if let Value::Object(overrides) = self.as_value() {
            for (key, value) in overrides {
                merged.insert(key.clone(), value.clone());
            }
        }
        EffectParams::new(Value::Object(merged))
    }
}

impl From<Value> for EffectParams {
    fn from(value: Value) -> Self {
        Self(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn merge_overrides_defaults() {
        let defaults = EffectParams::new(json!({ "a": 1, "b": 2 }));
        let overrides = EffectParams::new(json!({ "b": 3 }));
        let merged = overrides.merged_over(&defaults);
        assert_eq!(merged.as_value(), &json!({ "a": 1, "b": 3 }));
    }

    #[test]
    fn serde_round_trip() {
        let params = EffectParams::new(json!({ "ripple_density": 1.0 }));
        let json = serde_json::to_string(&params).expect("serialize");
        assert_eq!(serde_json::from_str::<EffectParams>(&json).expect("deserialize"), params);
    }
}
