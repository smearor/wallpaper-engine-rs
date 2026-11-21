use std::time::Duration;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::PlaylistRotation;
use wallpaper_engine_model::RotationName;

/// Countdown for the active playlist rotation.
///
/// Wall-clock driven: the countdown runs while the engine runs
/// (independent of `Paused`, but frozen while `Suspended` - the
/// runtime arms no deadlines then).
#[derive(Debug, Default)]
pub(crate) struct RotationScheduler {
    /// The active rotation, if any.
    active: Option<RotationName>,
    /// Index of the current entry in `rotation.entries`.
    entry: usize,
    /// Time accumulated on the current entry.
    elapsed: Duration,
}

impl RotationScheduler {
    /// Activates `rotation` at entry `0`.
    pub(crate) fn start(&mut self, name: RotationName) {
        self.active = Some(name);
        self.entry = 0;
        self.elapsed = Duration::ZERO;
    }

    /// Deactivates the rotation; the current playlist stays.
    pub(crate) fn stop(&mut self) {
        self.active = None;
    }

    /// The current entry index.
    pub(crate) fn entry_index(&self) -> usize {
        self.entry
    }

    /// Accumulates `dt`; returns the playlist to switch to when the
    /// current entry's dwell time expired (wrapping to `0` after the
    /// last entry). `rotation` is the named rotation's current
    /// definition - an `UpsertPlaylist`-style change mid-cycle is
    /// tolerated via index clamping.
    pub(crate) fn tick(&mut self, dt: Duration, rotation: &PlaylistRotation) -> Option<PlaylistId> {
        if self.active.as_ref() != Some(&rotation.name) || rotation.entries.is_empty() {
            return None;
        }
        self.entry %= rotation.entries.len();
        self.elapsed += dt;
        if self.elapsed < rotation.entries[self.entry].duration.as_duration() {
            return None;
        }
        self.elapsed = Duration::ZERO;
        self.entry = (self.entry + 1) % rotation.entries.len();
        Some(rotation.entries[self.entry].playlist.clone())
    }

    /// Remaining dwell time of the current entry.
    pub(crate) fn remaining(&self, rotation: &PlaylistRotation) -> Option<Duration> {
        if self.active.as_ref() != Some(&rotation.name) || rotation.entries.is_empty() {
            return None;
        }
        let entry = self.entry % rotation.entries.len();
        Some(rotation.entries[entry].duration.as_duration().saturating_sub(self.elapsed))
    }
}
