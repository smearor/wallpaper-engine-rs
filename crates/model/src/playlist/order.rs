use serde::Deserialize;
use serde::Serialize;

/// Item traversal order of a playlist.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(rename_all = "lowercase")]
pub enum PlayOrder {
    /// Items play in configuration order.
    #[default]
    Sequential,
    /// Items play in a seeded random order; the queue reshuffles
    /// (without immediate repeats) when exhausted.
    Shuffle,
}

impl smearor_commons_i18n::HasL10nKey for PlayOrder {
    fn l10n_key(&self) -> &str {
        match self {
            Self::Sequential => "order-sequential",
            Self::Shuffle => "order-shuffle",
        }
    }
}
