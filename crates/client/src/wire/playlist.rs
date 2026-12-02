//! `PlaylistObject` - the `Playlist` wire shape, decoding to the
//! model type.

use crate::ClientError;
use crate::wire::ItemObject;
use crate::wire::Screaming;
use serde::Deserialize;
use wallpaper_engine_model::ItemDuration;
use wallpaper_engine_model::PlayOrder;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::PlaylistKind;
use wallpaper_engine_model::PlaylistName;
use wallpaper_engine_model::RepeatMode;

/// The GraphQL `PlaylistObject`: identity, traversal policy and the
/// full item list.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PlaylistObject {
    /// Stable playlist id.
    pub id: PlaylistId,
    /// Display name.
    pub name: PlaylistName,
    /// Which item sources this playlist accepts.
    pub kind: Screaming<PlaylistKind>,
    /// Traversal order.
    pub order: Screaming<PlayOrder>,
    /// Behaviour at playlist end.
    pub repeat: Screaming<RepeatMode>,
    /// Fallback display duration for items without their own.
    pub default_duration: Option<ItemDuration>,
    /// The playlist entries.
    pub items: Vec<ItemObject>,
}

impl TryFrom<PlaylistObject> for Playlist {
    type Error = ClientError;

    fn try_from(object: PlaylistObject) -> Result<Self, Self::Error> {
        let items = object.items.into_iter().map(PlaylistItem::try_from).collect::<Result<_, _>>()?;
        Ok(Playlist {
            id: object.id,
            name: object.name,
            kind: object.kind.0,
            order: object.order.0,
            repeat: object.repeat.0,
            default_duration: object.default_duration,
            items,
        })
    }
}
