//! `Screaming<T>` - a serde adapter between GraphQL's
//! `SCREAMING_SNAKE_CASE` enum wire names and the model's
//! `lowercase` serde enums. One generic adapter covers every model
//! enum, so no per-enum mirror types exist.

use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de::DeserializeOwned;
use serde::de::Error as DeError;
use serde_json::Value;

/// Serde adapter wrapping a model enum so it serializes as the
/// GraphQL `SCREAMING_SNAKE_CASE` variant name and deserializes it
/// back. Works for every model enum - they all use
/// `rename_all = "lowercase"` single-word variants. Public because it
/// appears in [`crate::WallpaperEvent`]'s enum payload fields -
/// unwrap the model value via `.0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screaming<T>(pub T);

impl<T: Serialize> Serialize for Screaming<T> {
    /// Emits the model enum's serde string uppercased (`"crossfade"`
    /// becomes `"CROSSFADE"`).
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let value = serde_json::to_value(&self.0).map_err(serde::ser::Error::custom)?;
        match value {
            Value::String(name) => serializer.serialize_str(&name.to_uppercase()),
            other => serializer.collect_str(&other),
        }
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Screaming<T> {
    /// Reads the GraphQL variant name and lowercases it back into the
    /// model enum's serde form.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        serde_json::from_value(Value::String(name.to_lowercase())).map(Self).map_err(D::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::Screaming;
    use wallpaper_engine_model::FitMode;
    use wallpaper_engine_model::TransitionKind;

    #[test]
    fn serializes_model_enums_as_screaming_names() {
        assert_eq!(serde_json::to_value(Screaming(FitMode::Fill)).expect("serialize"), serde_json::json!("FILL"));
        assert_eq!(serde_json::to_value(Screaming(TransitionKind::Crossfade)).expect("serialize"), serde_json::json!("CROSSFADE"));
    }

    #[test]
    fn deserializes_screaming_names_back() {
        assert_eq!(
            serde_json::from_value::<Screaming<FitMode>>(serde_json::json!("STRETCH"))
                .expect("deserialize")
                .0,
            FitMode::Stretch
        );
        assert_eq!(
            serde_json::from_value::<Screaming<TransitionKind>>(serde_json::json!("ROTATE"))
                .expect("deserialize")
                .0,
            TransitionKind::Rotate
        );
    }

    #[test]
    fn rejects_unknown_names() {
        assert!(serde_json::from_value::<Screaming<FitMode>>(serde_json::json!("WOBBLE")).is_err());
    }
}
