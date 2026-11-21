use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;

/// Path to a video file in a playlist.
///
/// Kept verbatim from the configuration - `~` expansion and existence
/// checks belong to the loader/renderer, not the model.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct VideoPath(PathBuf);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(VideoPath);

impl VideoPath {
    /// Creates a video path.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    /// The path as [`Path`].
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl fmt::Display for VideoPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.display())
    }
}

impl FromStr for VideoPath {
    type Err = ModelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.trim().is_empty() {
            return Err(ModelError::EmptyIdentifier);
        }
        Ok(Self(PathBuf::from(s)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_paths() {
        assert!(VideoPath::from_str("").is_err());
        assert!(VideoPath::from_str("  ").is_err());
    }
}
