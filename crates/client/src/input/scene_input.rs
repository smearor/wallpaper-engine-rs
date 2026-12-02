//! `SceneInput` - the `SceneInput` variables shape for
//! `upsertScene`; the id derives from `name` server-side and `layer`
//! overrides are not on the wire.

use crate::input::OrientationInput;
use crate::input::SceneContentInput;
use crate::wire::Screaming;
use serde::Serialize;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneName;
use wallpaper_engine_model::TransitionKind;

/// The GraphQL `SceneInput` input object - mirrors the TOML
/// `[[scene]]` shape. `orientation` defaults to `0` degrees,
/// `transition` to crossfade/800 ms.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneInput {
    /// Display name; also becomes the scene id.
    pub name: SceneName,
    /// What the scene plays (one field set).
    pub content: SceneContentInput,
    /// Content orientation (default `degrees = 0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orientation: Option<OrientationInput>,
    /// Item transition kind (default `crossfade`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition_kind: Option<Screaming<TransitionKind>>,
    /// Item transition duration in milliseconds (default `800`).
    #[serde(rename = "transitionMs", skip_serializing_if = "Option::is_none")]
    pub transition_ms: Option<u64>,
}

impl From<&Scene> for SceneInput {
    /// Projects a model scene onto the input shape - the server
    /// derives the id from `name`, and `scene.layer` has no wire
    /// binding and is dropped.
    fn from(scene: &Scene) -> Self {
        Self {
            name: scene.name.clone(),
            content: SceneContentInput::from(&scene.content),
            orientation: Some(OrientationInput::from(scene.orientation)),
            transition_kind: Some(Screaming(scene.transition.kind)),
            transition_ms: Some(scene.transition.duration.as_millis()),
        }
    }
}
