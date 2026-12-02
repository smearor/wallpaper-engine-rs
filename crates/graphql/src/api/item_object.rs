use crate::api::SourceObject;
use wallpaper_engine_model::ItemDuration;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::WallpaperId;

/// A `PlaylistItem` projected for the wire: `source` flattened to a
/// [`SourceObject`], everything else carried over.
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct ItemObject {
    /// Stable item id.
    pub id: WallpaperId,
    /// The content to render (one field set).
    pub source: SourceObject,
    /// Per-item display duration in milliseconds; `None` falls back
    /// to the playlist default.
    pub duration: Option<ItemDuration>,
    /// Loop this item indefinitely.
    pub loop_item: bool,
}

impl From<&PlaylistItem> for ItemObject {
    fn from(item: &PlaylistItem) -> Self {
        Self {
            id: item.id.clone(),
            source: SourceObject::from(&item.source),
            duration: item.duration,
            loop_item: item.loop_item,
        }
    }
}
