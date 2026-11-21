use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// Name of a playlist rotation.
///
/// Rotations are referenced by name from `SceneContent::Rotation`
/// and `WallpaperCommand::SetRotation`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(transparent)]
pub struct RotationName(String);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(RotationName);

impl RotationName {
    /// Creates a rotation name.
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    /// The raw name string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for RotationName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for RotationName {
    type Err = ModelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.trim().is_empty() {
            return Err(ModelError::EmptyIdentifier);
        }
        Ok(Self(s.to_owned()))
    }
}
