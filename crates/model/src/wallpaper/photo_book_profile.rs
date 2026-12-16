use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::str::FromStr;

/// Name of a photo-book profile.
///
/// Profiles are the photo-book daemon's configuration unit - the
/// wallpaper engine only references them by name; the daemon
/// resolves the stored configuration on `switchProfile`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct PhotoBookProfile(String);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(PhotoBookProfile);

impl PhotoBookProfile {
    /// Creates a profile reference.
    pub fn new(profile: impl Into<String>) -> Self {
        Self(profile.into())
    }

    /// The raw profile name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PhotoBookProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for PhotoBookProfile {
    type Err = ModelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.trim().is_empty() {
            return Err(ModelError::EmptyIdentifier);
        }
        Ok(Self(s.to_owned()))
    }
}
