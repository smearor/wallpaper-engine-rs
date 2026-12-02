//! `SeatInput` - the `SeatInput` variables shape for
//! `setOrientation`/`upsertScene` (`anchor` + optional `offset`).

use serde::Serialize;
use smearor_commons_geometry::Fraction;
use smearor_commons_layout::Seat;
use smearor_commons_layout::TableAnchor;

/// The GraphQL `SeatInput` input object.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct SeatInput {
    /// The table edge or corner the seat anchors to.
    pub anchor: TableAnchor,
    /// Position along the edge axis; omit to leave distribution to
    /// the strategy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<Fraction>,
}

impl From<Seat> for SeatInput {
    fn from(seat: Seat) -> Self {
        Self {
            anchor: seat.anchor,
            offset: seat.offset,
        }
    }
}
