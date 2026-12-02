//! `ContentObject` - the `SceneContent` wire one-of (`playlist` or
//! `rotation`), decoding to the model enum.

use crate::ClientError;
use serde::Deserialize;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::SceneContent;

/// The GraphQL `ContentObject` one-of: `playlist` for a single
/// playlist, `rotation` for a named rotation cycle - exactly one is
/// set.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct ContentObject {
    /// A single playlist, played until the scene changes.
    pub playlist: Option<PlaylistId>,
    /// A named playlist rotation.
    pub rotation: Option<RotationName>,
}

impl TryFrom<ContentObject> for SceneContent {
    type Error = ClientError;

    fn try_from(object: ContentObject) -> Result<Self, Self::Error> {
        match (object.playlist, object.rotation) {
            (Some(id), None) => Ok(SceneContent::Playlist(id)),
            (None, Some(name)) => Ok(SceneContent::Rotation(name)),
            _ => Err(ClientError::Shape("content must set exactly one of playlist/rotation".to_owned())),
        }
    }
}
