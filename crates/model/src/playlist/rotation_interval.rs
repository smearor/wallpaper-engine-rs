use crate::ModelError;
use serde::Deserialize;
use serde::Serialize;
use std::time::Duration;

/// Dwell time of a single rotation entry.
///
/// Strictly positive; the wire representation is whole seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(into = "u64", try_from = "u64")]
pub struct RotationInterval(Duration);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(RotationInterval);

impl RotationInterval {
    /// Creates an interval from whole seconds; rejects `0`.
    pub fn from_secs(secs: u64) -> Result<Self, ModelError> {
        if secs == 0 {
            return Err(ModelError::NonPositiveDuration(secs));
        }
        Ok(Self(Duration::from_secs(secs)))
    }

    /// The interval as [`std::time::Duration`].
    pub fn as_duration(&self) -> Duration {
        self.0
    }

    /// The interval in whole seconds.
    pub fn as_secs(&self) -> u64 {
        self.0.as_secs()
    }
}

impl From<RotationInterval> for u64 {
    fn from(interval: RotationInterval) -> Self {
        interval.as_secs()
    }
}

impl TryFrom<u64> for RotationInterval {
    type Error = ModelError;

    fn try_from(secs: u64) -> Result<Self, Self::Error> {
        Self::from_secs(secs)
    }
}
