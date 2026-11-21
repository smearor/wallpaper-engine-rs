use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::fmt;
use std::time::Duration;

/// Display duration of a single wallpaper item.
///
/// Strictly positive; the wire representation is whole seconds (`u64`)
/// - fractional durations have no use case for wallpaper items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[serde(into = "u64", try_from = "u64")]
pub struct ItemDuration(Duration);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(ItemDuration);

impl ItemDuration {
    /// Creates a duration from whole seconds; rejects `0`.
    pub fn from_secs(secs: u64) -> Result<Self, ModelError> {
        if secs == 0 {
            return Err(ModelError::NonPositiveDuration(secs));
        }
        Ok(Self(Duration::from_secs(secs)))
    }

    /// The duration as [`std::time::Duration`].
    pub fn as_duration(&self) -> Duration {
        self.0
    }

    /// The duration in whole seconds.
    pub fn as_secs(&self) -> u64 {
        self.0.as_secs()
    }
}

impl From<ItemDuration> for u64 {
    fn from(duration: ItemDuration) -> Self {
        duration.as_secs()
    }
}

impl TryFrom<u64> for ItemDuration {
    type Error = ModelError;

    fn try_from(secs: u64) -> Result<Self, Self::Error> {
        Self::from_secs(secs)
    }
}

impl From<ItemDuration> for Duration {
    fn from(duration: ItemDuration) -> Self {
        duration.0
    }
}

impl fmt::Display for ItemDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}s", self.0.as_secs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero() {
        assert!(matches!(ItemDuration::from_secs(0), Err(ModelError::NonPositiveDuration(0))));
    }

    #[test]
    fn serde_is_seconds() {
        let duration = ItemDuration::from_secs(300).expect("positive");
        let json = serde_json::to_string(&duration).expect("serialize");
        assert_eq!(json, "300");
        assert_eq!(serde_json::from_str::<ItemDuration>("300").expect("deserialize"), duration);
        assert!(serde_json::from_str::<ItemDuration>("0").is_err());
    }
}
