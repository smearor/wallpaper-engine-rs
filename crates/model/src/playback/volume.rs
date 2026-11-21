use serde::Deserialize;
use serde::Serialize;
use std::fmt;

/// Playback volume for video items.
///
/// Clamped to `0.0..=1.0` on construction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct Volume(f32);

#[cfg(feature = "async-graphql")]
async_graphql::scalar!(Volume);

impl Volume {
    /// Maximum volume.
    pub const MAX: Self = Self(1.0);
    /// Muted.
    pub const MUTED: Self = Self(0.0);

    /// Creates a volume, clamped into `0.0..=1.0`.
    pub fn new(volume: f32) -> Self {
        Self(volume.clamp(0.0, 1.0))
    }

    /// The volume in `0.0..=1.0`.
    pub fn get(&self) -> f32 {
        self.0
    }
}

impl Default for Volume {
    fn default() -> Self {
        Self::MAX
    }
}

impl fmt::Display for Volume {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.2}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_into_range() {
        assert_eq!(Volume::new(1.5).get(), 1.0);
        assert_eq!(Volume::new(-0.5).get(), 0.0);
        assert_eq!(Volume::new(0.3).get(), 0.3);
    }
}
