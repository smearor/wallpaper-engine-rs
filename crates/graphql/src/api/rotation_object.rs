use crate::api::RotationEntryObject;
use wallpaper_engine_model::PlaylistRotation;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::TransitionKind;

/// A `PlaylistRotation` projected for the wire.
#[derive(Debug, Clone, async_graphql::SimpleObject)]
pub struct RotationObject {
    /// Stable rotation name.
    pub name: RotationName,
    /// The cycle steps, in order.
    pub entries: Vec<RotationEntryObject>,
    /// Transition played on every rotation switch.
    pub transition: TransitionKind,
}

impl From<&PlaylistRotation> for RotationObject {
    fn from(rotation: &PlaylistRotation) -> Self {
        Self {
            name: rotation.name.clone(),
            entries: rotation.entries.iter().map(RotationEntryObject::from).collect(),
            transition: rotation.transition,
        }
    }
}
