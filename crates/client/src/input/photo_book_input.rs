//! `PhotoBookInput` - the `photoBook` payload of `ItemInput`: the
//! optional photo-book overrides.

use serde::Serialize;
use wallpaper_engine_model::PhotoBookFolder;
use wallpaper_engine_model::PhotoBookProfile;
use wallpaper_engine_model::SmearorLayer;

/// The GraphQL `PhotoBookInput` input object - `None` fields keep
/// the photo-book daemon's own configuration.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PhotoBookInput {
    /// Photo-book profile to activate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<PhotoBookProfile>,
    /// Photo pool override.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_folder: Option<PhotoBookFolder>,
    /// Layer-shell layer for the photo-book surface - the GraphQL
    /// enum spells lowercase (`bottom`), the serde form capitalizes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer: Option<String>,
}

impl PhotoBookInput {
    /// Builds the input from the source's optional layer pick.
    pub fn new(profile: Option<PhotoBookProfile>, image_folder: Option<PhotoBookFolder>, layer: Option<SmearorLayer>) -> Self {
        Self {
            profile,
            image_folder,
            layer: layer.map(|layer| format!("{layer:?}").to_lowercase()),
        }
    }
}
