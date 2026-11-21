use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;

/// Path to an image file in a playlist.
///
/// Kept verbatim from the configuration - `~` expansion and existence
/// checks belong to the loader/renderer, not the model.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct ImagePath(PathBuf);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(ImagePath);

impl ImagePath {
    /// Creates an image path.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    /// The path as [`Path`].
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl fmt::Display for ImagePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.display())
    }
}

impl FromStr for ImagePath {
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
        assert!(ImagePath::from_str("").is_err());
        assert!(ImagePath::from_str("  ").is_err());
    }

    #[test]
    fn serde_round_trip() {
        let path = ImagePath::new("~/Pictures/wall/forest.jpg");
        let json = serde_json::to_string(&path).expect("serialize");
        assert_eq!(json, "\"~/Pictures/wall/forest.jpg\"");
        assert_eq!(serde_json::from_str::<ImagePath>(&json).expect("deserialize"), path);
    }
}
