//! `OrientationInput` - the `OrientationInput` variables one-of
//! (`seat` or `degrees`) for `setOrientation`/`upsertScene`.

use crate::input::SeatInput;
use serde::Serialize;
use wallpaper_engine_model::SceneOrientation;

/// The GraphQL `OrientationInput` input object: `seat` for
/// seat-bound content, `degrees` for an absolute angle - exactly one
/// must be set.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct OrientationInput {
    /// Rotate so the content reads correctly for this seat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seat: Option<SeatInput>,
    /// Absolute rotation angle in degrees.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub degrees: Option<f64>,
}

impl From<SceneOrientation> for OrientationInput {
    fn from(orientation: SceneOrientation) -> Self {
        match orientation {
            SceneOrientation::Seat(seat) => Self {
                seat: Some(SeatInput::from(seat)),
                degrees: None,
            },
            SceneOrientation::Degrees(rotation) => Self {
                seat: None,
                degrees: Some(rotation.degrees()),
            },
        }
    }
}
