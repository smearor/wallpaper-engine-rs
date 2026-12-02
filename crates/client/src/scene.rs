//! `Scene` - the client's view of a scene. The wire projection omits
//! `layer` (`LayerConfig` has no GraphQL binding yet), so this is a
//! distinct type from `model::Scene` rather than a partial
//! reconstruction of it.

use wallpaper_engine_model::SceneContent;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneName;
use wallpaper_engine_model::SceneOrientation;
use wallpaper_engine_model::Transition;

/// A scene as the GraphQL API reports it: id, name, content,
/// orientation and transition - without the layer-shell overrides
/// (not on the wire).
#[derive(Debug, Clone)]
pub struct Scene {
    /// Stable scene id.
    pub id: SceneId,
    /// Display name.
    pub name: SceneName,
    /// What the scene plays (one field set).
    pub content: SceneContent,
    /// How the content is oriented on the tabletop.
    pub orientation: SceneOrientation,
    /// Transition played between items.
    pub transition: Transition,
}
