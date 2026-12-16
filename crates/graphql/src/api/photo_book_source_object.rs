use wallpaper_engine_model::PhotoBookFolder;
use wallpaper_engine_model::PhotoBookProfile;
use wallpaper_engine_model::SmearorLayer;

/// `PhotoBook` payload of a [`crate::api::SourceObject`]: the
/// optional overrides the supervisor applies on the photo-book
/// daemon (profile, photo pool, surface layer).
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct PhotoBookSourceObject {
    /// Photo-book profile to activate (`None` keeps the daemon's).
    pub profile: Option<PhotoBookProfile>,
    /// Photo pool override (`None` keeps the profile's folder).
    pub image_folder: Option<PhotoBookFolder>,
    /// Layer-shell layer for the photo-book surface (`None` leaves
    /// the daemon's own display setting alone).
    pub layer: Option<SmearorLayer>,
}
