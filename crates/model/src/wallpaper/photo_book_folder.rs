use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;

/// Image folder of a photo-book wallpaper source.
///
/// Overrides the active profile's photo pool - `None` keeps whatever
/// the photo-book daemon has configured. Kept verbatim from the
/// configuration - `~` expansion and existence checks belong to the
/// photo-book daemon, not the model.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct PhotoBookFolder(PathBuf);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(PhotoBookFolder);

impl PhotoBookFolder {
    /// Creates a folder path.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    /// The path as [`Path`].
    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl fmt::Display for PhotoBookFolder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.display())
    }
}

impl FromStr for PhotoBookFolder {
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
        assert!(PhotoBookFolder::from_str("").is_err());
        assert!(PhotoBookFolder::from_str("  ").is_err());
    }

    #[test]
    fn serde_round_trip() {
        let folder = PhotoBookFolder::new("~/Pictures");
        let json = serde_json::to_string(&folder).expect("serialize");
        assert_eq!(json, "\"~/Pictures\"");
        assert_eq!(serde_json::from_str::<PhotoBookFolder>(&json).expect("deserialize"), folder);
    }
}
