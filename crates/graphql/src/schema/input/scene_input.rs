use async_graphql::Error;
use async_graphql::Result;
use wallpaper_engine_model::Scene;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::SceneName;
use wallpaper_engine_model::TransitionDuration;
use wallpaper_engine_model::TransitionKind;

use crate::schema::input::OrientationInput;
use crate::schema::input::SceneContentInput;

/// Full scene payload for `upsertScene` - the id is derived from
/// `name`, mirroring the TOML `[[scene]]` shape. `orientation`
/// defaults to `0` degrees, `transition` to crossfade/800 ms.
#[derive(Debug, Clone, async_graphql::InputObject)]
pub struct SceneInput {
    /// Display name; also becomes the scene id.
    pub name: SceneName,
    /// What the scene plays (one field set).
    pub content: SceneContentInput,
    /// Content orientation (default `degrees = 0`).
    pub orientation: Option<OrientationInput>,
    /// Item transition kind (default `crossfade`).
    pub transition_kind: Option<TransitionKind>,
    /// Item transition duration in milliseconds (default `800`).
    pub transition_ms: Option<u64>,
}

impl TryFrom<SceneInput> for Scene {
    type Error = Error;

    fn try_from(input: SceneInput) -> Result<Self> {
        let mut scene = Scene::new(SceneId::new(input.name.as_str()), input.name, input.content.try_into()?);
        if let Some(orientation) = input.orientation {
            scene.orientation = orientation.try_into()?;
        }
        if let Some(kind) = input.transition_kind {
            scene.transition.kind = kind;
        }
        if let Some(millis) = input.transition_ms {
            scene.transition.duration = TransitionDuration::from_millis(millis);
        }
        Ok(scene)
    }
}
