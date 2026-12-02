use smearor_commons_layout::Seat;
use wallpaper_engine_model::SceneOrientation;

/// A `SceneOrientation` flattened for the wire: `seat` for
/// seat-bound content, `degrees` for an absolute angle - exactly one
/// is set.
#[derive(Debug, Clone, Copy, async_graphql::SimpleObject)]
pub struct OrientationObject {
    /// Rotate so the content reads correctly for this seat.
    pub seat: Option<Seat>,
    /// Absolute rotation angle in degrees.
    pub degrees: Option<f64>,
}

impl From<SceneOrientation> for OrientationObject {
    fn from(orientation: SceneOrientation) -> Self {
        match orientation {
            SceneOrientation::Seat(seat) => Self {
                seat: Some(seat),
                degrees: None,
            },
            SceneOrientation::Degrees(rotation) => Self {
                seat: None,
                degrees: Some(rotation.degrees()),
            },
        }
    }
}
