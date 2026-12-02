//! `TransitionObject` - the `Transition` wire shape (`kind` +
//! `duration` in whole milliseconds), decoding to the model type.

use crate::wire::Screaming;
use serde::Deserialize;
use wallpaper_engine_model::Transition;
use wallpaper_engine_model::TransitionDuration;
use wallpaper_engine_model::TransitionKind;

/// The GraphQL `Transition` object: kind plus duration in whole
/// milliseconds.
#[derive(Debug, Clone, Copy, Deserialize)]
pub(crate) struct TransitionObject {
    /// The transition kind.
    pub kind: Screaming<TransitionKind>,
    /// How long the transition plays.
    pub duration: TransitionDuration,
}

impl From<TransitionObject> for Transition {
    fn from(object: TransitionObject) -> Self {
        Transition {
            kind: object.kind.0,
            duration: object.duration,
        }
    }
}
