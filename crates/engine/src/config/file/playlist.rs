use crate::config::file::item::ItemFile;
use serde::Deserialize;
use serde::Serialize;
use wallpaper_engine_model::PlayOrder;
use wallpaper_engine_model::PlaylistKind;
use wallpaper_engine_model::RepeatMode;

/// One `[[playlists]]` table.
#[derive(Debug, Serialize, Deserialize)]
pub struct PlaylistFile {
    /// Playlist name (also its id).
    pub name: String,
    /// Item source constraint.
    #[serde(default)]
    pub kind: PlaylistKind,
    /// Traversal order.
    #[serde(default)]
    pub order: PlayOrder,
    /// Repeat behaviour.
    #[serde(default)]
    pub repeat: RepeatMode,
    /// Fallback item duration in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_duration_s: Option<u64>,
    /// Playlist entries.
    #[serde(default)]
    pub items: Vec<ItemFile>,
}
