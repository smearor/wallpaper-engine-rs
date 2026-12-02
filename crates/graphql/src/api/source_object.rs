use crate::api::EffectSourceObject;
use wallpaper_engine_model::ApplicationRef;
use wallpaper_engine_model::ImagePath;
use wallpaper_engine_model::MenuRef;
use wallpaper_engine_model::VideoPath;
use wallpaper_engine_model::WallpaperSource;

/// A `WallpaperSource` flattened for the wire: exactly one of the
/// payload fields is set - the same shape the TOML config and the
/// mutation inputs use.
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct SourceObject {
    /// Image source path (`image` sources).
    pub image: Option<ImagePath>,
    /// Video source path (`video` sources).
    pub video: Option<VideoPath>,
    /// Procedural effect source (`effect` sources).
    pub effect: Option<EffectSourceObject>,
    /// Embedded application reference (Phase-9 renderer).
    pub application: Option<ApplicationRef>,
    /// Menu reference (Phase-9 renderer).
    pub menu: Option<MenuRef>,
}

impl From<&WallpaperSource> for SourceObject {
    fn from(source: &WallpaperSource) -> Self {
        let empty = Self {
            image: None,
            video: None,
            effect: None,
            application: None,
            menu: None,
        };
        match source {
            WallpaperSource::Image { path } => Self {
                image: Some(path.clone()),
                ..empty
            },
            WallpaperSource::Video { path } => Self {
                video: Some(path.clone()),
                ..empty
            },
            WallpaperSource::Effect { name, params } => Self {
                effect: Some(EffectSourceObject::new(name.clone(), params)),
                ..empty
            },
            WallpaperSource::Application { app } => Self {
                application: Some(app.clone()),
                ..empty
            },
            WallpaperSource::Menu { menu } => Self {
                menu: Some(menu.clone()),
                ..empty
            },
        }
    }
}
