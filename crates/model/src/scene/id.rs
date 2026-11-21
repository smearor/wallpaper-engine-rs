use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// Stable identifier of a scene.
///
/// Equals the configured `name` - scenes are addressed by name in
/// TOML, GraphQL, D-Bus and MCP alike.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(transparent)]
pub struct SceneId(String);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(SceneId);

impl SceneId {
    /// Creates a scene id.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The raw id string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SceneId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for SceneId {
    type Err = ModelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.trim().is_empty() {
            return Err(ModelError::EmptyIdentifier);
        }
        Ok(Self(s.to_owned()))
    }
}
