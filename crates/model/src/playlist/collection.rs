use crate::ItemDuration;
use crate::PlayOrder;
use crate::PlaylistId;
use crate::PlaylistItem;
use crate::PlaylistKind;
use crate::PlaylistName;
use crate::RepeatMode;
use serde::Deserialize;
use serde::Serialize;

/// A named playlist with items and play rules.
///
/// Configured via `[[playlists]]` in `config.toml` or created/updated
/// at runtime via `WallpaperCommand::UpsertPlaylist`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Playlist {
    /// Stable playlist id (equals `name` for configured playlists).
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
    pub items: Vec<PlaylistItem>,
}

impl Playlist {
    /// Creates an empty playlist; the engine rejects it at
    /// validation unless items are added before activation.
    pub fn new(id: PlaylistId, name: PlaylistName, kind: PlaylistKind) -> Self {
        Self {
            id,
            name,
            kind,
            order: PlayOrder::Sequential,
            repeat: RepeatMode::All,
            default_duration: None,
            items: Vec::new(),
        }
    }

    /// Looks up an item by id.
    pub fn item(&self, id: &crate::WallpaperId) -> Option<&PlaylistItem> {
        self.items.iter().find(|item| &item.id == id)
    }
}
