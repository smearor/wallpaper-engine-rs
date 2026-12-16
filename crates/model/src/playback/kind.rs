use serde::Deserialize;
use serde::Serialize;

/// Transition kind between wallpaper items.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(rename_all = "lowercase")]
pub enum TransitionKind {
    /// Hard cut.
    None,
    /// Fade through black.
    Fade,
    /// Blend old and new item.
    #[default]
    Crossfade,
    /// Slide the new item in.
    Slide,
    /// Zoom between items.
    Zoom,
    /// Rotate between items (RotationWidget path).
    Rotate,
}

/// `Zoom` and `Fade` have no `StackTransitionType` equivalent and
/// fall back to `Crossfade` (`Fade` plays two-phase through a black
/// page in the renderer; zero-duration `Fade` degrades to a plain
/// crossfade).
#[cfg(feature = "gtk4")]
impl From<TransitionKind> for gtk4::StackTransitionType {
    fn from(kind: TransitionKind) -> Self {
        match kind {
            TransitionKind::None | TransitionKind::Fade | TransitionKind::Crossfade | TransitionKind::Zoom => Self::Crossfade,
            TransitionKind::Slide => Self::SlideLeft,
            TransitionKind::Rotate => Self::RotateLeft,
        }
    }
}

impl smearor_commons_i18n::HasL10nKey for TransitionKind {
    fn l10n_key(&self) -> &str {
        match self {
            Self::None => "transition-none",
            Self::Fade => "transition-fade",
            Self::Crossfade => "transition-crossfade",
            Self::Slide => "transition-slide",
            Self::Zoom => "transition-zoom",
            Self::Rotate => "transition-rotate",
        }
    }
}
