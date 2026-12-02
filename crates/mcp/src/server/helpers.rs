//! Shared helpers for tool and resource impls - serialization
//! shorthands, confirmed-command dispatch, the `wallpaper://`
//! resource descriptor and id validation against the snapshot.

use rmcp::ErrorData;
use rmcp::model::CallToolResult;
use rmcp::model::ContentBlock;
use rmcp::model::Resource;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_model::WallpaperId;
use wallpaper_engine_runtime::Confirmed;
use wallpaper_engine_runtime::WallpaperHandle;

/// Serializes a value to pretty JSON for tool/resource output.
pub(crate) fn json_pretty<T: serde::Serialize + ?Sized>(value: &T) -> Result<String, ErrorData> {
    serde_json::to_string_pretty(value).map_err(|err| ErrorData::internal_error(format!("serialization failed: {err}"), None))
}

/// `CallToolResult` carrying `value` as pretty-printed JSON.
pub(crate) fn json_result<T: serde::Serialize + ?Sized>(value: &T) -> Result<CallToolResult, ErrorData> {
    Ok(CallToolResult::success(vec![ContentBlock::text(json_pretty(value)?)]))
}

/// `CallToolResult` carrying the applied event plus the
/// post-application snapshot as pretty JSON - the uniform shape of
/// every confirmed mutation, same semantics as GraphQL's `Applied`.
pub(crate) fn applied_result(confirmed: &Confirmed) -> Result<CallToolResult, ErrorData> {
    json_result(&serde_json::json!({
        "event": confirmed.event,
        "snapshot": confirmed.snapshot,
    }))
}

/// Describes one `wallpaper://` resource in `resources/list`.
pub(crate) fn resource(uri: &str, name: &str, description: &str) -> Resource {
    Resource::new(uri, name).with_description(description).with_mime_type("application/json")
}

/// Sends `command` and waits for the runtime's acknowledgement -
/// the MCP-shaped wrapper of
/// [`WallpaperHandle::send_confirmed`].
pub(crate) async fn dispatch(handle: &WallpaperHandle, command: WallpaperCommand, matches: impl Fn(&DomainEvent) -> bool) -> Result<Confirmed, ErrorData> {
    handle
        .send_confirmed(command, matches)
        .await
        .map_err(|err| ErrorData::internal_error(err.to_string(), None))
}

/// Errors unless a playlist `id` exists in the latest snapshot.
pub(crate) fn ensure_playlist(handle: &WallpaperHandle, id: &PlaylistId) -> Result<(), ErrorData> {
    if handle.snapshot().playlists.iter().any(|playlist| &playlist.id == id) {
        Ok(())
    } else {
        Err(ErrorData::invalid_params(format!("unknown playlist: {id}"), None))
    }
}

/// Errors unless a scene `id` exists in the latest snapshot.
pub(crate) fn ensure_scene(handle: &WallpaperHandle, id: &SceneId) -> Result<(), ErrorData> {
    if handle.snapshot().scenes.iter().any(|scene| &scene.id == id) {
        Ok(())
    } else {
        Err(ErrorData::invalid_params(format!("unknown scene: {id}"), None))
    }
}

/// Errors unless a rotation `name` exists in the latest snapshot.
pub(crate) fn ensure_rotation(handle: &WallpaperHandle, name: &RotationName) -> Result<(), ErrorData> {
    if handle.snapshot().rotations.iter().any(|rotation| &rotation.name == name) {
        Ok(())
    } else {
        Err(ErrorData::invalid_params(format!("unknown rotation: {name}"), None))
    }
}

/// Errors unless a wallpaper item `id` exists in the latest
/// snapshot.
pub(crate) fn ensure_wallpaper(handle: &WallpaperHandle, id: &WallpaperId) -> Result<(), ErrorData> {
    let known = handle
        .snapshot()
        .playlists
        .iter()
        .flat_map(|playlist| playlist.items.iter())
        .any(|item| &item.id == id);
    if known {
        Ok(())
    } else {
        Err(ErrorData::invalid_params(format!("unknown wallpaper item: {id}"), None))
    }
}
