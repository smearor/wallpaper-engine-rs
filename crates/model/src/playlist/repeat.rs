use serde::Deserialize;
use serde::Serialize;

/// Playlist behaviour when the last item ends.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    /// Stop playback after the last item.
    Off,
    /// Replay the current item indefinitely.
    One,
    /// Restart the playlist from the beginning.
    #[default]
    All,
}

impl smearor_commons_i18n::HasL10nKey for RepeatMode {
    fn l10n_key(&self) -> &str {
        match self {
            Self::Off => "repeat-off",
            Self::One => "repeat-one",
            Self::All => "repeat-all",
        }
    }
}
