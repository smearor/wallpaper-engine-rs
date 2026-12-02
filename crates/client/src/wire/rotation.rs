//! `RotationObject` - the `PlaylistRotation` wire shape (`name`,
//! `entries`, `transition`), decoding to the model type.

use crate::wire::RotationEntryObject;
use crate::wire::Screaming;
use serde::Deserialize;
use wallpaper_engine_model::PlaylistRotation;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::TransitionKind;

/// The GraphQL `RotationObject`: a named playlist cycle with its
/// steps and the switch transition.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct RotationObject {
    /// Stable rotation name.
    pub name: RotationName,
    /// The cycle steps, in order.
    pub entries: Vec<RotationEntryObject>,
    /// Transition played on every rotation switch.
    pub transition: Screaming<TransitionKind>,
}

impl From<RotationObject> for PlaylistRotation {
    fn from(object: RotationObject) -> Self {
        PlaylistRotation {
            name: object.name,
            entries: object.entries.into_iter().map(Into::into).collect(),
            transition: object.transition.0,
        }
    }
}
