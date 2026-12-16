use wallpaper_engine_model::PhotoBookFolder;
use wallpaper_engine_model::PhotoBookProfile;
use wallpaper_engine_model::SmearorLayer;

/// `photoBook` payload of a [`crate::schema::input::PlaylistItemInput`]:
/// the optional photo-book overrides - every field falls back to the
/// photo-book daemon's own configuration.
#[derive(Debug, Clone, async_graphql::InputObject)]
pub struct PhotoBookInput {
    /// Photo-book profile to activate.
    pub profile: Option<PhotoBookProfile>,
    /// Photo pool override.
    pub image_folder: Option<PhotoBookFolder>,
    /// Layer-shell layer for the photo-book surface.
    pub layer: Option<SmearorLayer>,
}
