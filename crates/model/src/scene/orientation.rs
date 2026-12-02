use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Rotation;
use smearor_commons_layout::Seat;

/// Content orientation of a scene.
///
/// `Seat` binds the wallpaper rotation to a seat/table anchor (the
/// content reads correctly for that viewer); `Degrees` pins an
/// absolute angle. The wire shape is `{ "seat": ... }` /
/// `{ "degrees": ... }`; the TOML config layer additionally accepts
/// cardinal names (`south`, `north`, `east`, `west`) for `seat`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum SceneOrientation {
    /// Rotate so the content reads correctly for this seat.
    Seat(Seat),
    /// Absolute rotation angle.
    Degrees(Rotation),
}

impl Default for SceneOrientation {
    /// Upright content for the bottom edge - the desk's main seat.
    fn default() -> Self {
        Self::Degrees(Rotation::ZERO)
    }
}

/// Resolves the orientation to a `Rotation`: `Seat` maps through
/// `TableAnchor::rotation` (edge seats turn by quarter, corner seats
/// by the diagonal eighth turn), `Degrees` passes through.
impl From<SceneOrientation> for Rotation {
    fn from(orientation: SceneOrientation) -> Self {
        match orientation {
            SceneOrientation::Seat(seat) => seat.anchor.rotation(),
            SceneOrientation::Degrees(rotation) => rotation,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::QuarterTurn;
    use smearor_commons_geometry::RotationRad;
    use smearor_commons_layout::TableCorner;
    use smearor_commons_layout::TableSide;

    #[test]
    fn seat_maps_to_quarter_turn() {
        assert_eq!(
            Rotation::from(SceneOrientation::Seat(Seat::center(TableSide::Left))),
            Rotation::QuarterTurn(QuarterTurn::Deg90)
        );
        assert_eq!(
            Rotation::from(SceneOrientation::Seat(Seat::center(TableSide::Top))),
            Rotation::QuarterTurn(QuarterTurn::Deg180)
        );
    }

    #[test]
    fn corner_seat_maps_to_eighth_turn() {
        assert_eq!(
            Rotation::from(SceneOrientation::Seat(Seat::at_corner(TableCorner::BottomLeft))),
            Rotation::EighthTurn(TableCorner::BottomLeft.diagonal())
        );
    }

    #[test]
    fn degrees_pass_through() {
        let free = Rotation::Free(RotationRad::from_degrees(42.0));
        assert_eq!(Rotation::from(SceneOrientation::Degrees(free)), free);
    }
}
