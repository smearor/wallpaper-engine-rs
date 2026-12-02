use crate::api::ItemObject;
use wallpaper_engine_model::ItemDuration;
use wallpaper_engine_model::PlayOrder;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::PlaylistKind;
use wallpaper_engine_model::PlaylistName;
use wallpaper_engine_model::RepeatMode;

/// A `Playlist` projected for the wire.
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct PlaylistObject {
    /// Stable playlist id.
    pub id: PlaylistId,
    /// Display name.
    pub name: PlaylistName,
    /// Which item sources this playlist accepts.
    pub kind: PlaylistKind,
    /// Traversal order.
    pub order: PlayOrder,
    /// Behaviour at playlist end.
    pub repeat: RepeatMode,
    /// Fallback display duration for items without their own.
    pub default_duration: Option<ItemDuration>,
    /// The playlist entries.
    pub items: Vec<ItemObject>,
}

impl From<&Playlist> for PlaylistObject {
    fn from(playlist: &Playlist) -> Self {
        Self {
            id: playlist.id.clone(),
            name: playlist.name.clone(),
            kind: playlist.kind,
            order: playlist.order,
            repeat: playlist.repeat,
            default_duration: playlist.default_duration,
            items: playlist.items.iter().map(ItemObject::from).collect(),
        }
    }
}
