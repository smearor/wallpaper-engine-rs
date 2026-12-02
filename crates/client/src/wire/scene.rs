//! `SceneObject` - the `Scene` wire projection; `layer` is not on
//! the wire, so it decodes to the client's [`crate::Scene`] view,
//! not the model type.

use crate::ClientError;
use crate::Scene;
use crate::wire::ContentObject;
use crate::wire::OrientationObject;
use crate::wire::TransitionObject;
use serde::Deserialize;
use wallpaper_engine_model::SceneContent;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneName;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::Transition;

/// The GraphQL `SceneObject`: the full scene minus `layer` (which
/// has no GraphQL binding yet).
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct SceneObject {
    /// Stable scene id.
    pub id: SceneId,
    /// Display name.
    pub name: SceneName,
    /// What the scene plays (one field set).
    pub content: ContentObject,
    /// How the content is oriented on the tabletop.
    pub orientation: OrientationObject,
    /// Transition played between items.
    pub transition: TransitionObject,
}

impl TryFrom<SceneObject> for Scene {
    type Error = ClientError;

    fn try_from(object: SceneObject) -> Result<Self, Self::Error> {
        Ok(Scene {
            id: object.id,
            name: object.name,
            content: SceneContent::try_from(object.content)?,
            orientation: SceneOrientation::try_from(object.orientation)?,
            transition: Transition::from(object.transition),
        })
    }
}
