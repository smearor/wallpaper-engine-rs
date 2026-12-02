//! `OrientationObject` - the `SceneOrientation` wire one-of
//! (`seat` or `degrees`), decoding to the model enum.

use crate::ClientError;
use crate::wire::SeatObject;
use serde::Deserialize;
use smearor_commons_geometry::Rotation;
use smearor_commons_layout::Seat;
use wallpaper_engine_model::SceneOrientation;

/// The GraphQL `OrientationObject` one-of: `seat` for seat-bound
/// content, `degrees` for an absolute angle - exactly one is set.
/// Public because it appears in [`crate::WallpaperEvent`]'s
/// `orientation` payload - convert via `SceneOrientation::try_from`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct OrientationObject {
    /// Rotate so the content reads correctly for this seat.
    pub seat: Option<SeatObject>,
    /// Absolute rotation angle in degrees.
    pub degrees: Option<f64>,
}

impl TryFrom<OrientationObject> for SceneOrientation {
    type Error = ClientError;

    fn try_from(object: OrientationObject) -> Result<Self, Self::Error> {
        match (object.seat, object.degrees) {
            (Some(seat), None) => Ok(SceneOrientation::Seat(Seat::from(seat))),
            (None, Some(degrees)) => Ok(SceneOrientation::Degrees(Rotation::from_degrees(degrees))),
            _ => Err(ClientError::Shape("orientation must set exactly one of seat/degrees".to_owned())),
        }
    }
}
