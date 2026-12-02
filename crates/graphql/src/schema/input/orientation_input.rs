use async_graphql::Error;
use async_graphql::Result;
use smearor_commons_geometry::Rotation;
use smearor_commons_geometry::RotationRad;
use smearor_commons_layout::Seat;
use wallpaper_engine_model::SceneOrientation;

/// New content orientation: `seat` for seat-bound content,
/// `degrees` for an absolute angle - exactly one must be set.
#[derive(Debug, Clone, Copy, async_graphql::InputObject)]
pub struct OrientationInput {
    /// Rotate so the content reads correctly for this seat.
    pub seat: Option<Seat>,
    /// Absolute rotation angle in degrees.
    pub degrees: Option<f64>,
}

impl TryFrom<OrientationInput> for SceneOrientation {
    type Error = Error;

    fn try_from(input: OrientationInput) -> Result<Self> {
        match (input.seat, input.degrees) {
            (Some(seat), None) => Ok(SceneOrientation::Seat(seat)),
            (None, Some(degrees)) => Ok(SceneOrientation::Degrees(Rotation::Free(RotationRad::from_degrees(degrees)))),
            _ => Err(Error::new("orientation needs exactly one of seat or degrees")),
        }
    }
}
