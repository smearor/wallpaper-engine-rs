use async_graphql::Error;
use async_graphql::Result;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_runtime::WallpaperHandle;

use crate::api::Applied;

/// Sends `command` through the runtime and waits for honest
/// confirmation (`WallpaperHandle::send_confirmed`): the broadcast
/// event matching `matches` plus the post-application snapshot.
///
/// Rejections and timeouts surface as GraphQL errors; interface
/// adapters never fire-and-forget.
pub async fn dispatch(handle: &WallpaperHandle, command: WallpaperCommand, matches: impl Fn(&DomainEvent) -> bool + Send) -> Result<Applied> {
    handle
        .send_confirmed(command, matches)
        .await
        .map(Applied::from)
        .map_err(|error| Error::new(error.to_string()))
}
