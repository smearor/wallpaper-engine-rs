use crate::AdvanceOutcome;
use std::time::Duration;
use std::time::Instant;
use wallpaper_engine_model::PlayOrder;
use wallpaper_engine_model::Playlist;
use wallpaper_engine_model::PlaylistItem;
use wallpaper_engine_model::RepeatMode;

/// Item cursor and timing state of the active playlist.
///
/// Tracks the play-order (`Sequential` = identity, `Shuffle` = a
/// seeded permutation), the position inside it and the elapsed
/// display time of the current item. Time only advances via
/// [`Self::tick`] - the engine injects `Instant`s.
#[derive(Debug)]
pub(crate) struct PlaybackController {
    /// Play order: item indexes in traversal order.
    order: Vec<usize>,
    /// Position within `order` of the current item.
    cursor: usize,
    /// Display time accumulated on the current item.
    elapsed: Duration,
    /// Timestamp of the last `tick`/`load` for `dt` computation.
    last_tick: Instant,
    /// Seeded RNG state (xorshift64*) for deterministic shuffles.
    rng_state: u64,
}

impl PlaybackController {
    /// Creates a controller with an empty order; `load` primes it.
    pub(crate) fn new(seed: u64, now: Instant) -> Self {
        Self {
            order: Vec::new(),
            cursor: 0,
            elapsed: Duration::ZERO,
            last_tick: now,
            rng_state: seed.max(1),
        }
    }

    /// Loads a playlist: builds the play order (reshuffling with the
    /// seeded RNG for `Shuffle`) and resets cursor and elapsed.
    pub(crate) fn load(&mut self, playlist: &Playlist, now: Instant) {
        self.order = match playlist.order {
            PlayOrder::Sequential => (0..playlist.items.len()).collect(),
            PlayOrder::Shuffle => self.shuffled(playlist.items.len(), None),
        };
        self.cursor = 0;
        self.elapsed = Duration::ZERO;
        self.last_tick = now;
    }

    /// The index into `playlist.items` of the current item.
    pub(crate) fn current_index(&self) -> Option<usize> {
        self.order.get(self.cursor).copied()
    }

    /// Advances the elapsed display time by `dt`.
    pub(crate) fn tick(&mut self, dt: Duration) {
        self.elapsed += dt;
    }

    /// Accumulated display time of the current item.
    pub(crate) fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Rebases `last_tick` to `now` (Play/Resume) so the next `Tick`
    /// does not accumulate suspended/paused wall time.
    pub(crate) fn mark_resumed(&mut self, now: Instant) {
        self.last_tick = now;
    }

    /// Rebases `last_tick` to `now` without touching `elapsed`
    /// (Tick while paused or suspended).
    pub(crate) fn mark_tick(&mut self, now: Instant) {
        self.last_tick = now;
    }

    /// The `Instant` `last_tick` was set to.
    pub(crate) fn last_tick(&self) -> Instant {
        self.last_tick
    }

    /// Manual forward jump - always wraps within the playlist.
    pub(crate) fn next(&mut self) -> Option<usize> {
        if self.order.is_empty() {
            return None;
        }
        self.cursor = (self.cursor + 1) % self.order.len();
        self.elapsed = Duration::ZERO;
        self.current_index()
    }

    /// Manual backward jump - always wraps within the playlist.
    pub(crate) fn previous(&mut self) -> Option<usize> {
        if self.order.is_empty() {
            return None;
        }
        self.cursor = if self.cursor == 0 { self.order.len() - 1 } else { self.cursor - 1 };
        self.elapsed = Duration::ZERO;
        self.current_index()
    }

    /// Jumps to the playlist item at `index` (item order, not play
    /// order) - `Select` resolves the id first.
    pub(crate) fn select(&mut self, index: usize) -> Option<usize> {
        self.cursor = self.order.iter().position(|item| *item == index)?;
        self.elapsed = Duration::ZERO;
        self.current_index()
    }

    /// The current playlist item.
    pub(crate) fn current<'a>(&self, playlist: &'a Playlist) -> Option<&'a PlaylistItem> {
        self.current_index().and_then(|index| playlist.items.get(index))
    }

    /// The index the next *natural* advance lands on - the prefetch
    /// hint. `None` when the playlist would end (`RepeatMode::Off` at
    /// the tail). Mirrors [`Self::natural_advance`] without mutating;
    /// for `Shuffle` + `RepeatMode::All` the reshuffle is simulated
    /// on a copy of the RNG state.
    pub(crate) fn peek_next(&self, playlist: &Playlist) -> Option<usize> {
        let effective_repeat = match self.current(playlist) {
            Some(item) if item.loop_item => RepeatMode::One,
            _ => playlist.repeat,
        };
        match effective_repeat {
            RepeatMode::One => self.current_index(),
            _ if self.cursor + 1 < self.order.len() => self.order.get(self.cursor + 1).copied(),
            RepeatMode::All => {
                if playlist.order == PlayOrder::Shuffle && self.order.len() > 1 {
                    let mut rng_state = self.rng_state;
                    Self::shuffled_with(&mut rng_state, self.order.len(), self.current_index()).first().copied()
                } else {
                    self.order.first().copied()
                }
            }
            RepeatMode::Off => None,
        }
    }

    /// Advances after the current item ended naturally (duration
    /// reached or intrinsic end signal), honouring `loop` items and
    /// the playlist's `RepeatMode`.
    pub(crate) fn natural_advance(&mut self, playlist: &Playlist) -> AdvanceOutcome {
        let effective_repeat = match self.current(playlist) {
            Some(item) if item.loop_item => RepeatMode::One,
            _ => playlist.repeat,
        };
        match effective_repeat {
            RepeatMode::One => {
                self.elapsed = Duration::ZERO;
                AdvanceOutcome::Stay
            }
            _ if self.cursor + 1 < self.order.len() => {
                self.cursor += 1;
                self.elapsed = Duration::ZERO;
                match self.current_index() {
                    Some(index) => AdvanceOutcome::Item(index),
                    None => AdvanceOutcome::End,
                }
            }
            RepeatMode::All => {
                if playlist.order == PlayOrder::Shuffle && self.order.len() > 1 {
                    let current = self.current_index();
                    self.order = self.shuffled(self.order.len(), current);
                }
                self.cursor = 0;
                self.elapsed = Duration::ZERO;
                match self.current_index() {
                    Some(index) => AdvanceOutcome::Item(index),
                    None => AdvanceOutcome::End,
                }
            }
            RepeatMode::Off => AdvanceOutcome::End,
        }
    }

    /// Fisher-Yates permutation of `0..len` with the seeded RNG;
    /// `exclude_first` keeps the previously-current item out of the
    /// first slot on reshuffles (no immediate repeat).
    fn shuffled(&mut self, len: usize, exclude_first: Option<usize>) -> Vec<usize> {
        Self::shuffled_with(&mut self.rng_state, len, exclude_first)
    }

    /// The shuffle algorithm on an explicit RNG state - callers
    /// simulate draws without mutating `self` (see `peek_next`).
    fn shuffled_with(rng_state: &mut u64, len: usize, exclude_first: Option<usize>) -> Vec<usize> {
        let mut order: Vec<usize> = (0..len).collect();
        for i in (1..len).rev() {
            let j = (Self::next_rng(rng_state) % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        if let Some(excluded) = exclude_first
            && len > 1
            && order.first() == Some(&excluded)
        {
            let swap_at = (Self::next_rng(rng_state) % (len as u64 - 1)) as usize + 1;
            order.swap(0, swap_at);
        }
        order
    }

    /// xorshift64* - deterministic shuffle RNG without a `rand` dep.
    fn next_rng(state: &mut u64) -> u64 {
        *state ^= *state >> 12;
        *state ^= *state << 25;
        *state ^= *state >> 27;
        state.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}
