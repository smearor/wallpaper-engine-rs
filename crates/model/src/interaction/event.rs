use crate::FieldName;
use crate::PatternName;
use crate::SpellName;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Millimeters;
use smearor_commons_geometry::Vec2;
use smearor_commons_layout::Seat;

/// Normalized interaction an effect can consume.
///
/// Produced by the `wallpaper-engine-interaction` adapter from
/// `tangible-objects` events - the wire format of the source daemon
/// never reaches the effects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum InteractionEvent {
    /// A tangible was placed on the surface (position in mm).
    TangiblePlaced {
        /// Surface position in millimeters.
        position: Vec2<Millimeters>,
        /// The tangible's pattern name.
        name: PatternName,
    },
    /// A tangible was moved (ripples, tracers, attraction).
    TangibleMoved {
        /// Surface position in millimeters.
        position: Vec2<Millimeters>,
        /// The tangible's pattern name.
        name: PatternName,
    },
    /// A tangible was lifted off the surface.
    TangibleLifted {
        /// Last surface position in millimeters.
        position: Vec2<Millimeters>,
        /// The tangible's pattern name.
        name: PatternName,
    },
    /// A seat became occupied or free - orientation, seat effects.
    SeatChanged {
        /// The seat that changed.
        seat: Seat,
        /// Whether the seat is now occupied.
        occupied: bool,
    },
    /// A spell was recognized (dispatch point plus name).
    SpellCast {
        /// The spell name.
        name: SpellName,
        /// Dispatch point in millimeters.
        center: Vec2<Millimeters>,
    },
    /// A field became occupied or free - local effects in the region.
    FieldChanged {
        /// The field name.
        field: FieldName,
        /// Whether the field is now occupied.
        occupied: bool,
    },
}

impl InteractionEvent {
    /// The surface position this event happened at, if the variant
    /// carries one (`TangiblePlaced`/`Moved`/`Lifted`,
    /// `SpellCast`). Seat/field events are region-scoped and
    /// return `None`.
    pub fn position(&self) -> Option<Vec2<Millimeters>> {
        match self {
            Self::TangiblePlaced { position, .. } | Self::TangibleMoved { position, .. } | Self::TangibleLifted { position, .. } => Some(*position),
            Self::SpellCast { center, .. } => Some(*center),
            Self::SeatChanged { .. } | Self::FieldChanged { .. } => None,
        }
    }
}
