use crate::PlaylistId;
use crate::RotationEntry;
use crate::RotationName;
use crate::TransitionKind;
use serde::Deserialize;
use serde::Serialize;

/// A timed rotation between playlists.
///
/// The engine cycles `entries` in order; every switch plays the
/// `transition` and emits `DomainEvent::PlaylistChanged` with
/// `via_rotation = true`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PlaylistRotation {
    /// Stable rotation name (config key and command target).
    pub name: RotationName,
    /// The cycle steps, in order.
    pub entries: Vec<RotationEntry>,
    /// Transition played on every rotation switch.
    pub transition: TransitionKind,
}

impl PlaylistRotation {
    /// Creates a rotation.
    pub fn new(name: RotationName, entries: Vec<RotationEntry>, transition: TransitionKind) -> Self {
        Self { name, entries, transition }
    }

    /// The playlist the entry at `index` activates.
    pub fn playlist_at(&self, index: usize) -> Option<&PlaylistId> {
        self.entries.get(index).map(|entry| &entry.playlist)
    }
}
