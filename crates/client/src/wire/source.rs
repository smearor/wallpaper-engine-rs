//! `SourceObject` - the `WallpaperSource` wire one-of (`image`,
//! `video`, `effect`, `application`, `menu`), decoding to the model
//! enum.

use crate::ClientError;
use crate::wire::EffectSourceObject;
use crate::wire::PhotoBookSourceObject;
use serde::Deserialize;
use wallpaper_engine_model::ApplicationRef;
use wallpaper_engine_model::EffectParams;
use wallpaper_engine_model::ImagePath;
use wallpaper_engine_model::MenuRef;
use wallpaper_engine_model::VideoPath;
use wallpaper_engine_model::WallpaperSource;

/// The GraphQL `SourceObject` one-of: exactly one payload field is
/// set, naming the source kind.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct SourceObject {
    /// Image source path (`image` sources).
    pub image: Option<ImagePath>,
    /// Video source path (`video` sources).
    pub video: Option<VideoPath>,
    /// Procedural effect source (`effect` sources).
    pub effect: Option<EffectSourceObject>,
    /// External application reference (`application` sources).
    pub application: Option<ApplicationRef>,
    /// Extra spawn arguments (`application` sources).
    #[serde(rename = "applicationArgs")]
    pub application_args: Option<Vec<String>>,
    /// Photo-book overrides (`photoBook` sources).
    #[serde(rename = "photoBook")]
    pub photo_book: Option<PhotoBookSourceObject>,
    /// Menu reference.
    pub menu: Option<MenuRef>,
}

impl TryFrom<SourceObject> for WallpaperSource {
    type Error = ClientError;

    fn try_from(object: SourceObject) -> Result<Self, Self::Error> {
        if let Some(path) = object.image {
            return Ok(WallpaperSource::Image { path });
        }
        if let Some(path) = object.video {
            return Ok(WallpaperSource::Video { path });
        }
        if let Some(effect) = object.effect {
            return Ok(WallpaperSource::Effect {
                name: effect.name,
                params: EffectParams::new(effect.params),
            });
        }
        if let Some(app) = object.application {
            return Ok(WallpaperSource::Application {
                app,
                args: object.application_args.unwrap_or_default(),
            });
        }
        if let Some(photo_book) = object.photo_book {
            return Ok(WallpaperSource::PhotoBook {
                profile: photo_book.profile,
                image_folder: photo_book.image_folder,
                layer: photo_book.layer,
            });
        }
        if let Some(menu) = object.menu {
            return Ok(WallpaperSource::Menu { menu });
        }
        Err(ClientError::Shape("source must set exactly one of image/video/effect/application/photoBook/menu".to_owned()))
    }
}
