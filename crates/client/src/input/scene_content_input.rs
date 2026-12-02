//! `SceneContentInput` - the `SceneContentInput` variables one-of
//! (`playlist` or `rotation`) for `upsertScene`.

use serde::Serialize;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::SceneContent;

/// The GraphQL `SceneContentInput` input object - exactly one field
/// must be set.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct SceneContentInput {
    /// A single playlist, played until the scene changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub playlist: Option<PlaylistId>,
    /// A named playlist rotation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotation: Option<RotationName>,
}

impl From<&SceneContent> for SceneContentInput {
    fn from(content: &SceneContent) -> Self {
        match content {
            SceneContent::Playlist(id) => Self {
                playlist: Some(id.clone()),
                rotation: None,
            },
            SceneContent::Rotation(name) => Self {
                playlist: None,
                rotation: Some(name.clone()),
            },
        }
    }
}
