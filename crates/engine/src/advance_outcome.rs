/// Result of advancing past an item's natural end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AdvanceOutcome {
    /// Replay the same item (`loop` item or `RepeatMode::One`).
    Stay,
    /// Move to the item at the returned play-order index.
    Item(usize),
    /// Playlist exhausted under `RepeatMode::Off` - stop playback.
    End,
}
