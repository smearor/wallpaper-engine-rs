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
