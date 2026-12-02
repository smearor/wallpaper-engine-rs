//! Client integration tests: a real `wallpaper-engine-graphql`
//! server on an ephemeral loopback port backed by a live
//! `WallpaperRuntime` - query/mutation roundtrips and the
//! `graphql-transport-ws` subscriptions.

use futures_util::StreamExt;
use std::net::TcpListener;
use std::time::Duration;
use std::time::Instant;
use wallpaper_engine_client::ClientError;
use wallpaper_engine_client::Endpoint;
use wallpaper_engine_client::EventKind;
use wallpaper_engine_client::WallpaperClient;
use wallpaper_engine_engine::ConfigFile;
use wallpaper_engine_engine::Engine;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::SceneOrientation;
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

/// A client wired to a freshly-spawned runtime behind a real HTTP
/// server on an ephemeral port.
async fn running_client() -> WallpaperClient {
    let config = ConfigFile::from_toml_str(SIMPLE)
        .expect("toml parses")
        .into_config(None)
        .expect("config validates");
    let engine = Engine::new(config, 42, Instant::now());
    let (runtime, handle) = WallpaperRuntime::with_engine(engine);
    runtime.spawn();

    // An ephemeral port: bind to learn a free port, release, then let
    // the server take it (the tiny race is acceptable for tests).
    let port = TcpListener::bind("127.0.0.1:0")
        .expect("ephemeral port")
        .local_addr()
        .expect("local addr")
        .port();
    tokio::spawn(wallpaper_engine_graphql::serve(format!("127.0.0.1:{port}").parse().expect("addr"), handle));
    let client = WallpaperClient::new(Endpoint::new(format!("http://127.0.0.1:{port}/graphql")));
    // Wait until the listener accepts.
    for _ in 0..50 {
        if tokio::net::TcpStream::connect(format!("127.0.0.1:{port}")).await.is_ok() {
            return client;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    client
}

#[tokio::test]
async fn current_returns_the_engine_snapshot() {
    let client = running_client().await;
    let snapshot = client.current().await.expect("current");
    assert_eq!(snapshot.active_scene.as_str(), "main");
    assert_eq!(snapshot.playlists.len(), 1);
    assert_eq!(snapshot.playlists[0].items.len(), 2);
    assert_eq!(snapshot.scenes.len(), 1);
}

#[tokio::test]
async fn queries_return_typed_collections() {
    let client = running_client().await;
    let playlists = client.playlists().await.expect("playlists");
    assert_eq!(playlists[0].id.as_str(), "images");
    let playlist = client.playlist(&PlaylistId::new("images")).await.expect("playlist");
    assert_eq!(playlist.expect("exists").items[0].id.as_str(), "a");
    assert!(client.playlist(&PlaylistId::new("ghost")).await.expect("ghost").is_none());
    assert_eq!(client.scenes().await.expect("scenes").len(), 1);
    assert!(client.rotations().await.expect("rotations").is_empty());
    assert_eq!(client.playback().await.expect("playback"), wallpaper_engine_model::PlaybackState::Playing);
    assert_eq!(client.lifecycle().await.expect("lifecycle"), wallpaper_engine_model::LifecycleState::Running);
}

#[tokio::test]
async fn next_confirms_with_event_and_snapshot() {
    let client = running_client().await;
    let applied = client.next().await.expect("next");
    let event = applied.event.expect("event").to_domain_event();
    assert_eq!(
        event,
        Some(DomainEvent::WallpaperChanged {
            wallpaper: WallpaperId::new("b"),
        })
    );
    assert_eq!(applied.snapshot.current_wallpaper, Some(WallpaperId::new("b")));
}

#[tokio::test]
async fn select_unknown_item_surfaces_graphql_error() {
    let client = running_client().await;
    match client.select(&WallpaperId::new("nope")).await {
        Err(ClientError::Graphql(errors)) => {
            assert!(errors.to_string().contains("unknown"));
        }
        other => panic!("expected Graphql error, got {other:?}"),
    }
}

#[tokio::test]
async fn wallpaper_events_streams_domain_events() {
    let client = running_client().await;
    let mut events = client.wallpaper_events(None).await.expect("subscription");
    // Let the server-side resolver subscribe the broadcast channel
    // before the trigger mutation - `subscribe()` returns when the
    // subscribe frame is queued, not when the server ran it.
    tokio::time::sleep(Duration::from_millis(150)).await;
    client.next().await.expect("trigger");
    // Drain until the `next` event lands - engine startup events can
    // precede it on the broadcast channel.
    let event = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let event = events.next().await.expect("stream open").expect("decoded event");
            if event.kind == EventKind::WallpaperChanged && event.wallpaper.as_ref().map(|id| id.as_str()) == Some("b") {
                break event;
            }
        }
    })
    .await
    .expect("event within timeout");
    assert_eq!(
        event.to_domain_event(),
        Some(DomainEvent::WallpaperChanged {
            wallpaper: WallpaperId::new("b"),
        })
    );
}

#[tokio::test]
async fn wallpaper_events_filters_kinds() {
    let client = running_client().await;
    let mut events = client.wallpaper_events(Some(vec![EventKind::VisibilityChanged])).await.expect("subscription");
    // See `wallpaper_events_streams_domain_events` for the settle
    // delay - the server subscribes the broadcast channel on frame
    // receipt, after `subscribe()` returns.
    tokio::time::sleep(Duration::from_millis(150)).await;
    client.next().await.expect("filtered out");
    client.set_visible(false).await.expect("kept");
    let event = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let event = events.next().await.expect("stream open").expect("decoded event");
            if event.kind == EventKind::VisibilityChanged {
                break event;
            }
        }
    })
    .await
    .expect("event within timeout");
    assert_eq!(event.to_domain_event(), Some(DomainEvent::VisibilityChanged { visible: false }));
}

#[tokio::test]
async fn state_changed_yields_snapshot_then_updates() {
    let client = running_client().await;
    let mut states = client.state_changed().await.expect("subscription");
    tokio::time::sleep(Duration::from_millis(150)).await;
    let first = tokio::time::timeout(Duration::from_secs(5), states.next())
        .await
        .expect("snapshot within timeout")
        .expect("stream open")
        .expect("decoded snapshot");
    assert_eq!(first.active_scene.as_str(), "main");
    client.set_visible(false).await.expect("trigger");
    let second = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let snapshot = states.next().await.expect("stream open").expect("decoded snapshot");
            if !snapshot.visible {
                break snapshot;
            }
        }
    })
    .await
    .expect("update within timeout");
    assert!(!second.visible);
}

#[tokio::test]
async fn set_orientation_degrees_confirms() {
    let client = running_client().await;
    let applied = client
        .set_orientation(SceneOrientation::Degrees(smearor_commons_geometry::Rotation::from_degrees(90.0)))
        .await
        .expect("set_orientation");
    assert_eq!(
        applied.event.and_then(|e| e.to_domain_event()),
        Some(DomainEvent::OrientationChanged {
            orientation: SceneOrientation::Degrees(smearor_commons_geometry::Rotation::from_degrees(90.0)),
        })
    );
}
