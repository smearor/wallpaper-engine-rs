use serde::Deserialize;
use serde::Serialize;

/// Playlist type - determines the allowed item sources.
///
/// Homogeneous playlists keep renderer switching cheap; `Mixed`
/// accepts any [`crate::WallpaperSource`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(rename_all = "lowercase")]
pub enum PlaylistKind {
    /// Only `Video` items.
    Video,
    /// Only `Image` items.
    Image,
    /// Only `Effect` items.
    Effect,
    /// Any source combination (required for `Application`/`Menu`).
    #[default]
    Mixed,
}

impl smearor_commons_i18n::HasL10nKey for PlaylistKind {
    fn l10n_key(&self) -> &str {
        match self {
            Self::Video => "kind-video",
            Self::Image => "kind-image",
            Self::Effect => "kind-effect",
            Self::Mixed => "kind-mixed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde_is_lowercase() {
        assert_eq!(serde_json::to_string(&PlaylistKind::Video).expect("serialize"), "\"video\"");
        assert_eq!(serde_json::from_str::<PlaylistKind>("\"mixed\"").expect("deserialize"), PlaylistKind::Mixed);
    }
}
