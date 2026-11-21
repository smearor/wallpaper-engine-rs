use std::fmt;

/// Monotonic liveness token of the transition layer.
///
/// Every [`crate::transition_layer::TransitionLayer::show`] call
/// increments the counter; deferred callbacks (the second phase of a
/// `Fade`) carry the counter value they were staged under and
/// discard themselves once a newer `show` superseded them.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct GenerationCounter(u64);

impl GenerationCounter {
    /// The counter before the first `show`.
    pub const ZERO: Self = Self(0);

    /// Advances the counter by one (saturating - a wrap at
    /// `u64::MAX` stays a valid, highest token).
    pub fn increment(&mut self) {
        self.0 = self.0.saturating_add(1);
    }
}

impl fmt::Display for GenerationCounter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increments_monotonically() {
        let mut counter = GenerationCounter::ZERO;
        assert_eq!(counter, GenerationCounter::ZERO);
        counter.increment();
        counter.increment();
        assert!(counter > GenerationCounter::ZERO);
    }

    #[test]
    fn saturates_at_max() {
        let mut counter = GenerationCounter(u64::MAX);
        counter.increment();
        assert_eq!(counter, GenerationCounter(u64::MAX));
    }
}
