use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::SceneContent;

/// A `SceneContent` flattened for the wire: `playlist` for a single
/// playlist, `rotation` for a named rotation cycle - exactly one is
/// set.
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct ContentObject {
    /// A single playlist, played until the scene changes.
    pub playlist: Option<PlaylistId>,
    /// A named playlist rotation.
    pub rotation: Option<RotationName>,
}

impl From<&SceneContent> for ContentObject {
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
