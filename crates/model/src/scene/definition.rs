use crate::SceneContent;
use crate::SceneId;
use crate::SceneName;
use crate::SceneOrientation;
use crate::Transition;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_layer::LayerConfig;

/// A scene: a complete background configuration.
///
/// Bundles content (playlist or rotation), orientation, transition
/// and optional layer overrides - switchable through every
/// interface via `WallpaperCommand::SetScene`.
// No wire-schema derives here: `LayerConfig` (commons-layer) has no
// schemars/zvariant support - adapters map scenes in Phase 4.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    /// Stable scene id (equals `name` for configured scenes).
    pub id: SceneId,
    /// Display name.
    pub name: SceneName,
    /// What the scene plays.
    pub content: SceneContent,
    /// How the content is oriented on the tabletop.
    pub orientation: SceneOrientation,
    /// Transition played between items.
    pub transition: Transition,
    /// Layer/namespace/monitor overrides for this scene; unset
    /// fields inherit the daemon's global `[layer]` config.
    #[serde(flatten, default)]
    pub layer: LayerConfig,
}

impl Scene {
    /// Creates a scene with default orientation and transition.
    pub fn new(id: SceneId, name: SceneName, content: SceneContent) -> Self {
        Self {
            id,
            name,
            content,
            orientation: SceneOrientation::default(),
            transition: Transition::default(),
            layer: LayerConfig::default(),
        }
    }
}
