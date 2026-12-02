use crate::TransitionDuration;
use crate::TransitionKind;
use serde::Deserialize;
use serde::Serialize;
use std::time::Duration;

/// A transition: kind plus duration.
///
/// TOML shape: `transition = { kind = "crossfade", duration_ms = 800 }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "async-graphql", derive(async_graphql::SimpleObject))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Transition {
    /// The transition kind.
    pub kind: TransitionKind,
    /// How long the transition plays (whole milliseconds on the wire).
    #[serde(rename = "duration_ms", default = "Transition::default_duration")]
    pub duration: TransitionDuration,
}

impl Transition {
    /// The transition duration.
    pub fn as_duration(&self) -> Duration {
        self.duration.as_duration()
    }

    fn default_duration() -> TransitionDuration {
        TransitionDuration::from_millis(800)
    }
}

impl Default for Transition {
    fn default() -> Self {
        Self {
            kind: TransitionKind::default(),
            duration: Self::default_duration(),
        }
    }
}

impl From<TransitionKind> for Transition {
    fn from(kind: TransitionKind) -> Self {
        Self { kind, ..Self::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_duration_is_800ms() {
        let transition = Transition::default();
        assert_eq!(transition.kind, TransitionKind::Crossfade);
        assert_eq!(transition.as_duration(), Duration::from_millis(800));
    }
}
