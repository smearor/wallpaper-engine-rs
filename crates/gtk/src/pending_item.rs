use crate::generation_counter::GenerationCounter;
use gtk4::Picture;
use std::time::Duration;

/// The deferred target of a `Fade` transition, shown once the old
/// page has faded to black.
pub struct PendingItem {
    /// The incoming picture.
    pub picture: Picture,
    /// The fade-in duration (second half).
    pub duration: Duration,
    /// The generation this item belongs to.
    pub generation: GenerationCounter,
}
