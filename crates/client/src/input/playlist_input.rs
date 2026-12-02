//! `PlaylistInput` - the `PlaylistInput` variables shape for
//! `upsertPlaylist`; the id derives from `name` server-side.

use crate::input::ItemInput;
use crate::wire::Screaming;
use serde::Serialize;
use wallpaper_engine_model::PlayOrder;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistKind;
use wallpaper_engine_model::PlaylistName;
use wallpaper_engine_model::RepeatMode;

/// The GraphQL `PlaylistInput` input object - mirrors the TOML
/// `[[playlist]]` shape.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PlaylistInput {
    /// Display name; also becomes the playlist id.
    pub name: PlaylistName,
    /// Which item sources this playlist accepts.
    pub kind: Screaming<PlaylistKind>,
    /// Traversal order (config default when omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<Screaming<PlayOrder>>,
    /// Behaviour at playlist end (config default when omitted).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Screaming<RepeatMode>>,
    /// Fallback display duration in whole seconds for items without
    /// their own.
    #[serde(rename = "defaultDurationS", skip_serializing_if = "Option::is_none")]
    pub default_duration_s: Option<u64>,
    /// The playlist entries.
    pub items: Vec<ItemInput>,
}

impl From<&Playlist> for PlaylistInput {
    /// Projects a model playlist onto the input shape - the server
    /// derives the id from `name`, so `playlist.id` is not sent.
    fn from(playlist: &Playlist) -> Self {
        Self {
            name: playlist.name.clone(),
            kind: Screaming(playlist.kind),
            order: Some(Screaming(playlist.order)),
            repeat: Some(Screaming(playlist.repeat)),
            default_duration_s: playlist.default_duration.map(|duration| duration.as_duration().as_secs()),
            items: playlist.items.iter().map(ItemInput::from).collect(),
        }
    }
}
