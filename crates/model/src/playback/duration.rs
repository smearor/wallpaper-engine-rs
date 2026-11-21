use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::time::Duration;

/// Duration of a transition between wallpaper items.
///
/// The wire representation is whole milliseconds (`u64`). `0` is a
/// valid value: it renders the transition as an instant cut.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(into = "u64", from = "u64")]
pub struct TransitionDuration(Duration);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(TransitionDuration);

impl TransitionDuration {
    /// Creates a duration from whole milliseconds.
    pub fn from_millis(millis: u64) -> Self {
        Self(Duration::from_millis(millis))
    }

    /// The duration as [`std::time::Duration`].
    pub fn as_duration(&self) -> Duration {
        self.0
    }

    /// The duration in whole milliseconds, saturating at `u64::MAX`.
    pub fn as_millis(&self) -> u64 {
        u64::try_from(self.0.as_millis()).unwrap_or(u64::MAX)
    }
}

impl From<u64> for TransitionDuration {
    fn from(millis: u64) -> Self {
        Self::from_millis(millis)
    }
}

impl From<TransitionDuration> for u64 {
    fn from(duration: TransitionDuration) -> Self {
        duration.as_millis()
    }
}

impl From<TransitionDuration> for Duration {
    fn from(duration: TransitionDuration) -> Self {
        duration.0
    }
}

impl fmt::Display for TransitionDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}ms", self.as_millis())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_zero_as_instant_cut() {
        let duration = TransitionDuration::from_millis(0);
        assert_eq!(duration.as_duration(), Duration::ZERO);
    }

    #[test]
    fn serde_is_milliseconds() {
        let duration = TransitionDuration::from_millis(800);
        let json = serde_json::to_string(&duration).expect("serialize");
        assert_eq!(json, "800");
        assert_eq!(serde_json::from_str::<TransitionDuration>("800").expect("deserialize"), duration);
    }
}
