//! `SeatObject` - the `Seat` wire shape (`anchor` + optional
//! `offset`), decoding to `smearor_commons_layout::Seat`.

use serde::Deserialize;
use smearor_commons_geometry::Fraction;
use smearor_commons_layout::Seat;
use smearor_commons_layout::TableAnchor;

/// The GraphQL `Seat` object: `anchor` (the `TableAnchor` scalar -
/// `"bottom"` or `"bottom_left"`) plus an optional edge `offset`.
/// Public because it appears in [`crate::WallpaperEvent`]'s
/// `orientation` payload - convert to `Seat` via `Seat::from`.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct SeatObject {
    /// The table edge or corner the seat anchors to.
    pub anchor: TableAnchor,
    /// Position along the edge axis; `None` leaves distribution to
    /// the strategy.
    pub offset: Option<Fraction>,
}

impl From<SeatObject> for Seat {
    fn from(object: SeatObject) -> Self {
        Seat {
            anchor: object.anchor,
            offset: object.offset,
        }
    }
}
