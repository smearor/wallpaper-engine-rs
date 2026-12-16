use serde::Deserialize;
use serde::Serialize;

/// How image content fits the surface.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(rename_all = "lowercase")]
pub enum FitMode {
    /// Scale to cover the surface, cropping overflow.
    #[default]
    Fill,
    /// Scale to fit inside the surface (letterbox).
    Fit,
    /// Stretch to the surface, ignoring aspect ratio.
    Stretch,
    /// Repeat the image at native size.
    Tile,
}

/// `Tile` has no `ContentFit` equivalent (`Picture` cannot tile) and
/// falls back to `Cover`.
#[cfg(feature = "gtk4")]
impl From<FitMode> for gtk4::ContentFit {
    fn from(fit: FitMode) -> Self {
        match fit {
            FitMode::Fill => Self::Cover,
            FitMode::Fit => Self::Contain,
            FitMode::Stretch => Self::Fill,
            FitMode::Tile => Self::Cover,
        }
    }
}

impl smearor_commons_i18n::HasL10nKey for FitMode {
    fn l10n_key(&self) -> &str {
        match self {
            Self::Fill => "fit-fill",
            Self::Fit => "fit-fit",
            Self::Stretch => "fit-stretch",
            Self::Tile => "fit-tile",
        }
    }
}
