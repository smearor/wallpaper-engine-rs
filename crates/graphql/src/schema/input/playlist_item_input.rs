use crate::schema::input::PhotoBookInput;
use async_graphql::Error;
use async_graphql::Result;
use serde_json::Value;
use ulid::Ulid;
use wallpaper_engine_model::ApplicationRef;
use wallpaper_engine_model::EffectName;
use wallpaper_engine_model::EffectParams;
use wallpaper_engine_model::ImagePath;
use wallpaper_engine_model::ItemDuration;
use wallpaper_engine_model::MenuRef;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::VideoPath;
use wallpaper_engine_model::WallpaperId;
use wallpaper_engine_model::WallpaperSource;

/// A playlist item for `upsertPlaylist`: `source` flattened like
/// the TOML config - exactly one of `image`, `video`, `effect`,
/// `application`, `photoBook`, `menu` must be set.
#[derive(Debug, Clone, async_graphql::InputObject)]
pub struct PlaylistItemInput {
    /// Stable item id; generates a fresh ULID when omitted.
    pub id: Option<WallpaperId>,
    /// Image source path.
    pub image: Option<ImagePath>,
    /// Video source path.
    pub video: Option<VideoPath>,
    /// Effect name for procedural sources.
    pub effect: Option<EffectName>,
    /// Effect parameters (only with `effect`).
    pub params: Option<Value>,
    /// External application reference (spawned through the
    /// process-manager daemon).
    pub application: Option<ApplicationRef>,
    /// Extra spawn arguments (only with `application`).
    pub application_args: Option<Vec<String>>,
    /// Photo-book source - the daemon is driven via
    /// `photo-book-client`.
    pub photo_book: Option<PhotoBookInput>,
    /// Menu reference.
    pub menu: Option<MenuRef>,
    /// Per-item display duration in seconds; `None` falls back to
    /// the playlist default.
    pub duration_s: Option<u64>,
    /// Loop this item indefinitely.
    pub loop_item: Option<bool>,
}

impl TryFrom<PlaylistItemInput> for PlaylistItem {
    type Error = Error;

    fn try_from(input: PlaylistItemInput) -> Result<Self> {
        let sources = [
            input.image.is_some(),
            input.video.is_some(),
            input.effect.is_some(),
            input.application.is_some(),
            input.photo_book.is_some(),
            input.menu.is_some(),
        ]
        .into_iter()
        .filter(|set| *set)
        .count();
        if sources != 1 {
            return Err(Error::new("item needs exactly one of image, video, effect, application, photoBook, menu"));
        }
        if input.application_args.is_some() && input.application.is_none() {
            return Err(Error::new("applicationArgs requires application"));
        }
        let source = if let Some(path) = input.image {
            WallpaperSource::Image { path }
        } else if let Some(path) = input.video {
            WallpaperSource::Video { path }
        } else if let Some(name) = input.effect {
            WallpaperSource::Effect {
                name,
                params: input.params.map(EffectParams::new).unwrap_or_default(),
            }
        } else if let Some(app) = input.application {
            WallpaperSource::Application {
                app,
                args: input.application_args.unwrap_or_default(),
            }
        } else if let Some(photo_book) = input.photo_book {
            WallpaperSource::PhotoBook {
                profile: photo_book.profile,
                image_folder: photo_book.image_folder,
                layer: photo_book.layer,
            }
        } else if let Some(menu) = input.menu {
            WallpaperSource::Menu { menu }
        } else {
            unreachable!("exactly one source checked above")
        };
        let duration = input
            .duration_s
            .map(|seconds| ItemDuration::from_secs(seconds).map_err(|error| Error::new(format!("item duration: {error}"))))
            .transpose()?;
        Ok(PlaylistItem {
            id: input.id.unwrap_or_else(|| WallpaperId::new(Ulid::new().to_string())),
            source,
            duration,
            loop_item: input.loop_item.unwrap_or(false),
        })
    }
}
