use crate::generation_counter::GenerationCounter;
use gtk4::Widget;
use std::time::Duration;

/// The deferred target of a `Fade` transition, shown once the old
/// page has faded to black.
pub struct PendingItem {
    /// The incoming content widget.
    pub widget: Widget,
    /// The fade-in duration (second half).
    pub duration: Duration,
    /// The generation this item belongs to.
    pub generation: GenerationCounter,
}
