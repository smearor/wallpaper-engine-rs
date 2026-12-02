//! `ItemObject` - the `PlaylistItem` wire shape, decoding to the
//! model type.

use crate::ClientError;
use crate::wire::SourceObject;
use serde::Deserialize;
use wallpaper_engine_model::ItemDuration;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::WallpaperId;
use wallpaper_engine_model::WallpaperSource;

/// The GraphQL `ItemObject`: a playlist entry with its flattened
/// source, optional per-item duration and loop flag.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemObject {
    /// Stable item id.
    pub id: WallpaperId,
    /// The content to render (one field set).
    pub source: SourceObject,
    /// Per-item display duration; `None` falls back to the playlist
    /// default.
    pub duration: Option<ItemDuration>,
    /// Loop this item indefinitely.
    pub loop_item: bool,
}

impl TryFrom<ItemObject> for PlaylistItem {
    type Error = ClientError;

    fn try_from(object: ItemObject) -> Result<Self, Self::Error> {
        Ok(PlaylistItem {
            id: object.id,
            source: WallpaperSource::try_from(object.source)?,
            duration: object.duration,
            loop_item: object.loop_item,
        })
    }
}
