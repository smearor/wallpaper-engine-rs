use async_graphql::Error;
use async_graphql::Result;
use wallpaper_engine_model::ItemDuration;
use wallpaper_engine_model::PlayOrder;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::PlaylistKind;
use wallpaper_engine_model::PlaylistName;
use wallpaper_engine_model::RepeatMode;

use crate::schema::input::PlaylistItemInput;

/// Full playlist payload for `upsertPlaylist` - the id is derived
/// from `name`, mirroring the TOML `[[playlist]]` shape.
#[derive(Debug, Clone, async_graphql::InputObject)]
pub struct PlaylistInput {
    /// Display name; also becomes the playlist id.
    pub name: PlaylistName,
    /// Which item sources this playlist accepts.
    pub kind: PlaylistKind,
    /// Traversal order (config default when omitted).
    pub order: Option<PlayOrder>,
    /// Behaviour at playlist end (config default when omitted).
    pub repeat: Option<RepeatMode>,
    /// Fallback display duration in seconds for items without
    /// their own.
    pub default_duration_s: Option<u64>,
    /// The playlist entries.
    pub items: Vec<PlaylistItemInput>,
}

impl TryFrom<PlaylistInput> for Playlist {
    type Error = Error;

    fn try_from(input: PlaylistInput) -> Result<Self> {
        let default_duration = input
            .default_duration_s
            .map(|seconds| ItemDuration::from_secs(seconds).map_err(|error| Error::new(format!("default duration: {error}"))))
            .transpose()?;
        Ok(Playlist {
            id: PlaylistId::new(input.name.as_str()),
            name: input.name,
            kind: input.kind,
            order: input.order.unwrap_or_default(),
            repeat: input.repeat.unwrap_or_default(),
            default_duration,
            items: input.items.into_iter().map(PlaylistItem::try_from).collect::<Result<Vec<_>>>()?,
        })
    }
}
