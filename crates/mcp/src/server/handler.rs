//! `ServerHandler` impl for [`WallpaperMcp`] - server info,
//! resource listing/reading, `subscriptions/listen` support and the
//! merged tool router collecting every topic module's named router.

use crate::server::WallpaperMcp;
use crate::server::helpers::json_pretty;
use crate::server::helpers::resource;
use rmcp::ErrorData;
use rmcp::ServerHandler;
use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::model::ListResourcesResult;
use rmcp::model::PaginatedRequestParams;
use rmcp::model::ReadResourceRequestParams;
use rmcp::model::ReadResourceResponse;
use rmcp::model::ReadResourceResult;
use rmcp::model::ResourceContents;
use rmcp::model::ServerCapabilities;
use rmcp::model::ServerConfig;
use rmcp::model::SubscriptionFilter;
use rmcp::service::RequestContext;
use rmcp::service::RoleServer;
use rmcp::service::SubscriptionContext;
use rmcp::tool_handler;
use tokio::sync::broadcast::error::RecvError;
use tracing::debug;
use tracing::warn;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::RotationName;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::WallpaperSnapshot;

/// Resource URI of the whole engine snapshot.
pub(crate) const URI_CURRENT: &str = "wallpaper://current";
/// Resource URI listing all playlists.
pub(crate) const URI_PLAYLISTS: &str = "wallpaper://playlists";
/// Resource URI prefix of a single playlist (id appended).
pub(crate) const URI_PLAYLIST_PREFIX: &str = "wallpaper://playlist/";
/// Resource URI listing all playlist rotations.
pub(crate) const URI_ROTATIONS: &str = "wallpaper://rotations";
/// Resource URI prefix of a single rotation (name appended).
pub(crate) const URI_ROTATION_PREFIX: &str = "wallpaper://rotation/";
/// Resource URI listing all scenes.
pub(crate) const URI_SCENES: &str = "wallpaper://scenes";
/// Resource URI prefix of a single scene (id appended).
pub(crate) const URI_SCENE_PREFIX: &str = "wallpaper://scene/";

/// Static `wallpaper://` URIs a client may subscribe to;
/// `{collection}/{id}` URIs are matched by prefix on top of these.
const SUBSCRIBABLE_URIS: [&str; 4] = [URI_CURRENT, URI_PLAYLISTS, URI_ROTATIONS, URI_SCENES];

/// Whether `uri` is a subscribable resource (static or an
/// `/{id}`/`/{name}` member URI).
fn subscribable(uri: &str) -> bool {
    SUBSCRIBABLE_URIS.contains(&uri) || uri.starts_with(URI_PLAYLIST_PREFIX) || uri.starts_with(URI_ROTATION_PREFIX) || uri.starts_with(URI_SCENE_PREFIX)
}

/// Maps one domain event onto the resource URIs it invalidates -
/// drives `notifications/resources/updated` inside `listen`.
fn resource_uris(event: &DomainEvent) -> Vec<String> {
    let playlist_uri = |id: &PlaylistId| format!("{URI_PLAYLIST_PREFIX}{id}");
    let scene_uri = |id: &SceneId| format!("{URI_SCENE_PREFIX}{id}");
    let current = || URI_CURRENT.to_string();
    let playlists = || URI_PLAYLISTS.to_string();
    let scenes = || URI_SCENES.to_string();
    match event {
        DomainEvent::WallpaperChanged { .. }
        | DomainEvent::PlaybackChanged { .. }
        | DomainEvent::OrientationChanged { .. }
        | DomainEvent::VisibilityChanged { .. }
        | DomainEvent::LifecycleChanged { .. }
        | DomainEvent::VolumeChanged { .. }
        | DomainEvent::FitModeChanged { .. }
        | DomainEvent::TransitionChanged { .. } => vec![current()],
        DomainEvent::PlaylistChanged { playlist, .. } => vec![current(), playlists(), playlist_uri(playlist)],
        DomainEvent::SceneChanged { scene } => vec![current(), scenes(), scene_uri(scene)],
        DomainEvent::EffectParamsChanged { playlist } | DomainEvent::PlaylistDefined { playlist } | DomainEvent::PlaylistRemoved { playlist } => {
            vec![current(), playlists(), playlist_uri(playlist)]
        }
        DomainEvent::InteractionDispatched { .. } => vec![],
        DomainEvent::SceneDefined { scene } | DomainEvent::SceneRemoved { scene } => vec![current(), scenes(), scene_uri(scene)],
        DomainEvent::ConfigSaved | DomainEvent::ConfigReloaded => {
            vec![current(), playlists(), scenes(), URI_ROTATIONS.to_string()]
        }
    }
}

/// Renders `uri`'s resource body against the latest snapshot.
fn resource_body(mcp: &WallpaperMcp, uri: &str) -> Result<String, ErrorData> {
    let snapshot = mcp.handle.snapshot();
    match uri {
        URI_CURRENT => json_pretty(&snapshot),
        URI_PLAYLISTS => json_pretty(&snapshot.playlists),
        URI_ROTATIONS => json_pretty(&snapshot.rotations),
        URI_SCENES => json_pretty(&snapshot.scenes),
        uri if uri.starts_with(URI_PLAYLIST_PREFIX) => {
            let id = PlaylistId::new(&uri[URI_PLAYLIST_PREFIX.len()..]);
            member(&snapshot, |s| s.playlists.iter().find(|playlist| playlist.id == id))
                .ok_or_else(|| ErrorData::resource_not_found(format!("no such playlist: {id}"), None))?
        }
        uri if uri.starts_with(URI_ROTATION_PREFIX) => {
            let name = RotationName::new(&uri[URI_ROTATION_PREFIX.len()..]);
            member(&snapshot, |s| s.rotations.iter().find(|rotation| rotation.name == name))
                .ok_or_else(|| ErrorData::resource_not_found(format!("no such rotation: {name}"), None))?
        }
        uri if uri.starts_with(URI_SCENE_PREFIX) => {
            let id = SceneId::new(&uri[URI_SCENE_PREFIX.len()..]);
            member(&snapshot, |s| s.scenes.iter().find(|scene| scene.id == id))
                .ok_or_else(|| ErrorData::resource_not_found(format!("no such scene: {id}"), None))?
        }
        _ => Err(ErrorData::resource_not_found(format!("unknown resource: {uri}"), None)),
    }
}

/// Looks up one member in the snapshot and renders it.
fn member<T: serde::Serialize>(snapshot: &WallpaperSnapshot, find: impl FnOnce(&WallpaperSnapshot) -> Option<&T>) -> Option<Result<String, ErrorData>> {
    find(snapshot).map(|value| json_pretty(value))
}

impl WallpaperMcp {
    /// Merges every topic router into the server-wide tool router.
    fn tool_router() -> ToolRouter<Self> {
        let mut router = Self::playback_router();
        router.merge(Self::scenes_router());
        router.merge(Self::playlists_router());
        router.merge(Self::engine_router());
        router
    }
}

#[tool_handler]
impl ServerHandler for WallpaperMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_resources_subscribe()
                .build(),
        )
        .with_instructions(
            "Wallpaper engine of the Smearor smart desk. Tools control \
             playback, scenes, playlists and the engine lifecycle with \
             the same semantics as the GUI; resources under \
             wallpaper:// provide read-only snapshots; \
             subscriptions/listen pushes notifications/resources/updated \
             for event-backed URIs.",
        )
    }

    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourcesResult, ErrorData>> + Send + '_ {
        std::future::ready(Ok(ListResourcesResult::with_all_items(vec![
            resource(URI_CURRENT, "current", "Whole engine snapshot (items, playback, lifecycle, collections)"),
            resource(URI_PLAYLISTS, "playlists", "All configured playlists"),
            resource(URI_ROTATIONS, "rotations", "All configured playlist rotations"),
            resource(URI_SCENES, "scenes", "All configured scenes"),
        ])))
    }

    fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ReadResourceResponse, ErrorData>> + Send + '_ {
        let mcp = self.clone();
        async move {
            let body = resource_body(&mcp, request.uri.as_str())?;
            Ok(ReadResourceResult::new(vec![ResourceContents::text(body, request.uri).with_mime_type("application/json")]).into())
        }
    }

    /// Accepts the requested URIs that map onto a domain event - the
    /// SDK intersects this with the requested filter and the
    /// advertised `resources.subscribe` capability.
    fn accepted_subscription_filter(&self, requested: &SubscriptionFilter) -> Option<SubscriptionFilter> {
        let uris = requested
            .resource_subscriptions
            .iter()
            .flatten()
            .filter(|uri| subscribable(uri.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        Some(SubscriptionFilter::builder().resource_subscriptions(uris).build())
    }

    /// Forwards domain events of the accepted URIs as
    /// `notifications/resources/updated` until the subscription is
    /// cancelled or the event stream closes.
    fn listen(&self, context: SubscriptionContext) -> impl Future<Output = Result<(), ErrorData>> + Send + '_ {
        let handle = self.handle.clone();
        async move {
            let sink = context.sink().clone();
            let mut events = handle.subscribe();
            loop {
                tokio::select! {
                    biased;
                    _ = context.cancelled() => break,
                    event = events.recv() => match event {
                        Ok(event) => {
                            for uri in resource_uris(&event) {
                                if let Err(err) = sink.notify_resource_updated(uri.clone()).await {
                                    debug!(%err, %uri, "resource update notification failed");
                                }
                            }
                        }
                        Err(RecvError::Lagged(skipped)) => {
                            warn!(skipped, "MCP subscription lagged");
                        }
                        Err(RecvError::Closed) => break,
                    }
                }
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::URI_CURRENT;
    use super::URI_PLAYLIST_PREFIX;
    use super::URI_PLAYLISTS;
    use super::URI_SCENE_PREFIX;
    use super::resource_body;
    use super::resource_uris;
    use super::subscribable;
    use crate::server::WallpaperMcp;
    use crate::tool_args::SelectArgs;
    use crate::tool_args::SetVisibleArgs;
    use rmcp::handler::server::wrapper::Parameters;
    use rmcp::model::ContentBlock;
    use std::time::Instant;
    use wallpaper_engine_engine::ConfigFile;
    use wallpaper_engine_engine::Engine;
    use wallpaper_engine_model::DomainEvent;
    use wallpaper_engine_model::PlaylistId;
    use wallpaper_engine_model::WallpaperId;
    use wallpaper_engine_runtime::WallpaperRuntime;

    const SIMPLE: &str = r#"
active_scene = "main"

[[playlists]]
name = "images"
kind = "image"
items = [ { id = "a", image = "a.jpg" }, { id = "b", image = "b.jpg" } ]

[[scenes]]
name = "main"
content = { playlist = "images" }
"#;

    /// A `WallpaperMcp` wired to a freshly-spawned runtime.
    fn running_mcp() -> WallpaperMcp {
        let config = ConfigFile::from_toml_str(SIMPLE)
            .expect("toml parses")
            .into_config(None)
            .expect("config validates");
        let engine = Engine::new(config, 42, Instant::now());
        let (runtime, handle) = WallpaperRuntime::with_engine(engine);
        runtime.spawn();
        WallpaperMcp::new(handle)
    }

    /// Extracts the text of the first content block of a tool result.
    fn text_of(result: &rmcp::model::CallToolResult) -> String {
        result
            .content
            .first()
            .and_then(ContentBlock::as_text)
            .map(|text| text.text.clone())
            .unwrap_or_default()
    }

    #[test]
    fn subscribable_matches_static_and_member_uris() {
        assert!(subscribable(URI_CURRENT));
        assert!(subscribable(&format!("{URI_PLAYLIST_PREFIX}images")));
        assert!(subscribable(&format!("{URI_SCENE_PREFIX}main")));
        assert!(!subscribable("wallpaper://bogus"));
    }

    #[test]
    fn resource_uris_maps_events() {
        let uris = resource_uris(&DomainEvent::PlaylistChanged {
            playlist: PlaylistId::new("images"),
            via_rotation: false,
        });
        assert!(uris.contains(&URI_CURRENT.to_string()));
        assert!(uris.contains(&URI_PLAYLISTS.to_string()));
        assert!(uris.contains(&format!("{URI_PLAYLIST_PREFIX}images")));
        assert!(
            resource_uris(&DomainEvent::InteractionDispatched {
                event: wallpaper_engine_model::InteractionKind::TangiblePlaced,
            })
            .is_empty()
        );
    }

    #[tokio::test]
    async fn resource_bodies_serialize_snapshot_and_members() {
        let mcp = running_mcp();
        let current = resource_body(&mcp, URI_CURRENT).expect("current body");
        assert!(current.contains("\"active_scene\": \"main\""));
        let playlist = resource_body(&mcp, &format!("{URI_PLAYLIST_PREFIX}images")).expect("playlist body");
        assert!(playlist.contains("\"id\": \"a\""));
        assert!(resource_body(&mcp, &format!("{URI_PLAYLIST_PREFIX}ghost")).is_err());
    }

    #[tokio::test]
    async fn next_tool_returns_applied_event_and_snapshot() {
        let mcp = running_mcp();
        let result = mcp.next().await.expect("next tool");
        let json: serde_json::Value = serde_json::from_str(&text_of(&result)).expect("json");
        assert_eq!(json["event"]["wallpaper_changed"]["wallpaper"], "b");
        assert_eq!(json["snapshot"]["current_wallpaper"], "b");
    }

    #[tokio::test]
    async fn select_tool_rejects_unknown_item() {
        let mcp = running_mcp();
        let result = mcp.select(Parameters(SelectArgs { id: WallpaperId::new("nope") })).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn set_visible_tool_confirms() {
        let mcp = running_mcp();
        let result = mcp.set_visible(Parameters(SetVisibleArgs { visible: false })).await.expect("set_visible");
        let json: serde_json::Value = serde_json::from_str(&text_of(&result)).expect("json");
        assert_eq!(json["event"]["visibility_changed"]["visible"], false);
        assert_eq!(json["snapshot"]["visible"], false);
    }
}
