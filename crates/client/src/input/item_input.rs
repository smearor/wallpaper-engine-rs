//! `ItemInput` - the `PlaylistItemInput` variables shape: the source
//! flattened like the TOML config - exactly one of `image`, `video`,
//! `effect`, `application`, `menu` must be set.

use serde::Serialize;
use wallpaper_engine_model::ApplicationRef;
use wallpaper_engine_model::EffectName;
use wallpaper_engine_model::ImagePath;
use wallpaper_engine_model::MenuRef;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::VideoPath;
use wallpaper_engine_model::WallpaperId;
use wallpaper_engine_model::WallpaperSource;

/// The GraphQL `PlaylistItemInput` input object.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemInput {
    /// Stable item id; generates a fresh ULID when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<WallpaperId>,
    /// Image source path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<ImagePath>,
    /// Video source path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<VideoPath>,
    /// Effect name for procedural sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<EffectName>,
    /// Effect parameters (only with `effect`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<serde_json::Value>,
    /// Embedded application reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application: Option<ApplicationRef>,
    /// Menu reference.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu: Option<MenuRef>,
    /// Per-item display duration in whole seconds; `None` falls back
    /// to the playlist default.
    #[serde(rename = "durationS", skip_serializing_if = "Option::is_none")]
    pub duration_s: Option<u64>,
    /// Loop this item indefinitely.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loop_item: Option<bool>,
}

impl From<&PlaylistItem> for ItemInput {
    /// Projects a model item onto the input shape - `id` is kept so
    /// an upserted playlist preserves item identity.
    fn from(item: &PlaylistItem) -> Self {
        let mut input = Self {
            id: Some(item.id.clone()),
            image: None,
            video: None,
            effect: None,
            params: None,
            application: None,
            menu: None,
            duration_s: item.duration.map(|duration| duration.as_duration().as_secs()),
            loop_item: item.loop_item.then_some(true),
        };
        match &item.source {
            WallpaperSource::Image { path } => input.image = Some(path.clone()),
            WallpaperSource::Video { path } => input.video = Some(path.clone()),
            WallpaperSource::Effect { name, params } => {
                input.effect = Some(name.clone());
                input.params = Some(params.as_value().clone());
            }
            WallpaperSource::Application { app } => input.application = Some(app.clone()),
            WallpaperSource::Menu { menu } => input.menu = Some(menu.clone()),
        }
        input
    }
}
