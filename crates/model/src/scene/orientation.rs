use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Rotation;
use smearor_commons_layout::Seat;

/// Content orientation of a scene.
///
/// `Seat` binds the wallpaper rotation to a seat/table edge (the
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
