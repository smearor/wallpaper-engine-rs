use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::SmearorLayer;
use std::path::PathBuf;

/// `photo_book` table of a playlist item - the photo-book source's
/// optional overrides; every field falls back to the photo-book
/// daemon's own configuration.
///
/// TOML shape:
/// `photo_book = { profile = "natur", image_folder = "~/Pictures", layer = "bottom" }`
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhotoBookFile {
    /// Photo-book profile to activate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// Photo pool override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_folder: Option<PathBuf>,
    /// Layer-shell layer for the photo-book surface.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layer: Option<SmearorLayer>,
}
