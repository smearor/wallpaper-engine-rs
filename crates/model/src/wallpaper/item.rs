use crate::ItemDuration;
use crate::WallpaperId;
use crate::WallpaperSource;
use serde::Deserialize;
use serde::Serialize;

/// A playlist entry: source plus optional individual overrides.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct PlaylistItem {
    /// Stable item id - engine-assigned (ULID) when the
    /// configuration does not set one.
    pub id: WallpaperId,
    /// The content to render.
    pub source: WallpaperSource,
    /// Per-item display duration; `None` falls back to the
    /// playlist's `default_duration` - `None` there too means the
    /// item has no time limit and advances only by command or by its
    /// own end signal (video EOS).
    pub duration: Option<ItemDuration>,
    /// Loop this item indefinitely (`loop = true` in the config) -
    /// e.g. seamless video loops. Equivalent to an item-scoped
    /// [`crate::RepeatMode::One`].
    #[serde(rename = "loop", default)]
    pub loop_item: bool,
}

impl PlaylistItem {
    /// Creates an item for `source`.
    pub fn new(id: WallpaperId, source: WallpaperSource) -> Self {
        Self {
            id,
            source,
            duration: None,
            loop_item: false,
        }
    }

    /// Builder-style duration override.
    pub fn with_duration(mut self, duration: ItemDuration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Builder-style loop flag.
    pub fn with_loop(mut self) -> Self {
        self.loop_item = true;
        self
    }

    /// The display duration: item override, then playlist default.
    pub fn effective_duration(&self, playlist_default: Option<ItemDuration>) -> Option<ItemDuration> {
        self.duration.or(playlist_default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ImagePath;

    #[test]
    fn effective_duration_prefers_item() {
        let item = PlaylistItem::new(WallpaperId::new("a"), WallpaperSource::Image { path: ImagePath::new("a.jpg") })
            .with_duration(ItemDuration::from_secs(10).expect("positive"));
        let default = ItemDuration::from_secs(300).expect("positive");
        assert_eq!(item.effective_duration(Some(default)), Some(ItemDuration::from_secs(10).expect("positive")));
        let item = PlaylistItem::new(WallpaperId::new("a"), WallpaperSource::Image { path: ImagePath::new("a.jpg") });
        assert_eq!(item.effective_duration(Some(default)), Some(default));
        assert_eq!(item.effective_duration(None), None);
    }
}
