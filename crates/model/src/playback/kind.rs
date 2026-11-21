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
