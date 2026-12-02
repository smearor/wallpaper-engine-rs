use crate::api::ContentObject;
use crate::api::OrientationObject;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneName;
use wallpaper_engine_model::Transition;

/// A `Scene` projected for the wire. `layer` stays off the wire -
/// `LayerConfig` has no GraphQL binding yet (commons-layer is pure
/// serde today).
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct SceneObject {
    /// Stable scene id.
    pub id: SceneId,
    /// Display name.
    pub name: SceneName,
    /// What the scene plays (one field set).
    pub content: ContentObject,
    /// How the content is oriented on the tabletop.
    pub orientation: OrientationObject,
    /// Transition played between items.
    pub transition: Transition,
}

impl From<&Scene> for SceneObject {
    fn from(scene: &Scene) -> Self {
        Self {
            id: scene.id.clone(),
            name: scene.name.clone(),
            content: ContentObject::from(&scene.content),
            orientation: OrientationObject::from(scene.orientation),
            transition: scene.transition,
        }
    }
}
