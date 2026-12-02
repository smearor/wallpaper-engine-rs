use async_graphql::Context;
use async_graphql::Result;
use async_graphql::Subscription;
use futures_core::Stream;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::wrappers::WatchStream;
use tokio_stream::wrappers::errors::BroadcastStreamRecvError;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_runtime::WallpaperHandle;

use crate::api::EventKind;
use crate::api::SnapshotObject;
use crate::api::WallpaperEvent;

/// Live streams: domain events and snapshot flips.
#[derive(Debug, Default)]
pub struct SubscriptionRoot;

/// Whether `kinds` (a filter list, `None` = all) admits `event`.
fn admits(kinds: &Option<Vec<EventKind>>, kind: EventKind) -> bool {
    match kinds {
        Some(kinds) => kinds.contains(&kind),
        None => true,
    }
}

fn event_kind(event: &DomainEvent) -> EventKind {
    WallpaperEvent::from(event).kind
}

#[Subscription]
impl SubscriptionRoot {
    /// The engine's domain events.
    ///
    /// `kinds` filters to the listed event kinds (all events when
    /// omitted). A slow subscription emits a `LAGGED` marker event
    /// (`skipped` counts the dropped events) instead of silently
    /// losing them.
    async fn wallpaper_events(&self, context: &Context<'_>, kinds: Option<Vec<EventKind>>) -> Result<impl Stream<Item = WallpaperEvent>> {
        let handle = context.data::<WallpaperHandle>()?;
        let stream = BroadcastStream::new(handle.subscribe()).filter_map(move |received| match received {
            Ok(event) => {
                let kind = event_kind(&event);
                admits(&kinds, kind).then(|| WallpaperEvent::from(&event))
            }
            Err(BroadcastStreamRecvError::Lagged(skipped)) => Some(WallpaperEvent::lagged(skipped)),
        });
        Ok(stream)
    }

    /// The engine snapshot: yields the current snapshot first, then
    /// every published update (all command applications, ticks and
    /// item advances flip the watch channel).
    async fn state_changed(&self, context: &Context<'_>) -> Result<impl Stream<Item = SnapshotObject>> {
        let handle = context.data::<WallpaperHandle>()?;
        let stream = WatchStream::new(handle.watch_snapshot()).map(|snapshot| SnapshotObject::from(&snapshot));
        Ok(stream)
    }
}
