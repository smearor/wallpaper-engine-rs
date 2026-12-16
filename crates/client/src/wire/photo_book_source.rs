//! `PhotoBookSourceObject` - the `photoBook` source payload
//! (`profile`, `imageFolder`, `layer`).

use serde::Deserialize;
use wallpaper_engine_model::PhotoBookFolder;
use wallpaper_engine_model::PhotoBookProfile;
use wallpaper_engine_model::SmearorLayer;

/// The GraphQL `PhotoBookSourceObject`: the optional photo-book
/// overrides - `None` fields keep the daemon's own configuration.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PhotoBookSourceObject {
    /// Photo-book profile to activate.
    pub profile: Option<PhotoBookProfile>,
    /// Photo pool override.
    pub image_folder: Option<PhotoBookFolder>,
    /// Layer-shell layer for the photo-book surface.
    pub layer: Option<SmearorLayer>,
}
