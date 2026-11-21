use crate::InteractionEvent;
use serde::Deserialize;
use serde::Serialize;

/// Variant tag of an [`InteractionEvent`], without payload.
///
/// Used in `DomainEvent::InteractionDispatched` so subscribers can
/// filter event kinds without cloning positions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::Enum))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(rename_all = "snake_case")]
pub enum InteractionKind {
    /// `InteractionEvent::TangiblePlaced`.
    TangiblePlaced,
    /// `InteractionEvent::TangibleMoved`.
    TangibleMoved,
    /// `InteractionEvent::TangibleLifted`.
    TangibleLifted,
    /// `InteractionEvent::SeatChanged`.
    SeatChanged,
    /// `InteractionEvent::SpellCast`.
    SpellCast,
    /// `InteractionEvent::FieldChanged`.
    FieldChanged,
}

impl From<&InteractionEvent> for InteractionKind {
    fn from(event: &InteractionEvent) -> Self {
        match event {
            InteractionEvent::TangiblePlaced { .. } => Self::TangiblePlaced,
            InteractionEvent::TangibleMoved { .. } => Self::TangibleMoved,
            InteractionEvent::TangibleLifted { .. } => Self::TangibleLifted,
            InteractionEvent::SeatChanged { .. } => Self::SeatChanged,
            InteractionEvent::SpellCast { .. } => Self::SpellCast,
            InteractionEvent::FieldChanged { .. } => Self::FieldChanged,
        }
    }
}
