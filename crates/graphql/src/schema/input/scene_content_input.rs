use async_graphql::Error;
use async_graphql::Result;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::SceneContent;

/// What a scene plays: `playlist` for a single playlist,
/// `rotation` for a named rotation cycle - exactly one must be set.
#[derive(Debug, Clone, async_graphql::InputObject)]
pub struct SceneContentInput {
    /// A single playlist, played until the scene changes.
    pub playlist: Option<PlaylistId>,
    /// A named playlist rotation.
    pub rotation: Option<RotationName>,
}

impl TryFrom<SceneContentInput> for SceneContent {
    type Error = Error;

    fn try_from(input: SceneContentInput) -> Result<Self> {
        match (input.playlist, input.rotation) {
            (Some(id), None) => Ok(SceneContent::Playlist(id)),
            (None, Some(name)) => Ok(SceneContent::Rotation(name)),
            _ => Err(Error::new("scene content needs exactly one of playlist or rotation")),
        }
    }
}
