//! In-process GraphQL tests: a real `WallpaperRuntime` behind the
//! schema, queries/mutations/subscriptions executed through
//! `async-graphql` itself (no HTTP).

use std::time::Instant;
use tokio_stream::StreamExt;
use wallpaper_engine_engine::ConfigFile;
use wallpaper_engine_engine::Engine;
use wallpaper_engine_graphql::build_schema;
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

/// A schema wired to a freshly-spawned runtime.
fn running_schema() -> wallpaper_engine_graphql::WallpaperSchema {
    let (runtime, handle) = runtime_handle();
    runtime.spawn();
    build_schema(handle)
}

/// A schema whose handle has no running runtime - for SDL-only
/// assertions that never execute an operation.
fn static_schema() -> wallpaper_engine_graphql::WallpaperSchema {
    let (runtime, handle) = runtime_handle();
    drop(runtime);
    build_schema(handle)
}

fn runtime_handle() -> (WallpaperRuntime, wallpaper_engine_runtime::WallpaperHandle) {
    let config = ConfigFile::from_toml_str(SIMPLE)
        .expect("toml parses")
        .into_config(None)
        .expect("config validates");
    let engine = Engine::new(config, 42, Instant::now());
    WallpaperRuntime::with_engine(engine)
}

#[tokio::test]
async fn query_current_reports_playing_item() {
    let schema = running_schema();
    let response = schema
        .execute("{ current { activeScene activePlaylist currentWallpaper playback visible } }")
        .await;
    assert!(response.errors.is_empty(), "errors: {:?}", response.errors);
    let json = serde_json::to_value(&response.data).expect("data serializes");
    assert_eq!(json["current"]["activeScene"], "main");
    assert_eq!(json["current"]["activePlaylist"], "images");
    assert_eq!(json["current"]["currentWallpaper"], "a");
    assert_eq!(json["current"]["playback"], "PLAYING");
    assert_eq!(json["current"]["visible"], true);
}

#[tokio::test]
async fn query_playlists_lists_items() {
    let schema = running_schema();
    let response = schema.execute("{ playlists { id name items { id source { image } } } }").await;
    assert!(response.errors.is_empty(), "errors: {:?}", response.errors);
    let json = serde_json::to_value(&response.data).expect("data serializes");
    let items = &json["playlists"][0]["items"];
    assert_eq!(items[0]["id"], "a");
    assert_eq!(items[0]["source"]["image"], "a.jpg");
    assert_eq!(items[1]["id"], "b");
}

#[tokio::test]
async fn mutation_next_returns_applied_event_and_snapshot() {
    let schema = running_schema();
    let response = schema
        .execute("mutation { next { event { kind wallpaper } snapshot { currentWallpaper } } }")
        .await;
    assert!(response.errors.is_empty(), "errors: {:?}", response.errors);
    let json = serde_json::to_value(&response.data).expect("data serializes");
    assert_eq!(json["next"]["event"]["kind"], "WALLPAPER_CHANGED");
    assert_eq!(json["next"]["event"]["wallpaper"], "b");
    assert_eq!(json["next"]["snapshot"]["currentWallpaper"], "b");
}

#[tokio::test]
async fn mutation_noop_command_applies_without_event() {
    let schema = running_schema();
    // Suspend while already suspended never emits; the snapshot flip
    // alone confirms - event must be null.
    let response = schema.execute("mutation { suspend { event { kind } } }").await;
    assert!(response.errors.is_empty(), "errors: {:?}", response.errors);
    let json = serde_json::to_value(&response.data).expect("data serializes");
    assert_eq!(json["suspend"]["event"]["kind"], "LIFECYCLE_CHANGED");
    let again = schema.execute("mutation { suspend { event { kind } } }").await;
    assert!(again.errors.is_empty(), "errors: {:?}", again.errors);
    let json = serde_json::to_value(&again.data).expect("data serializes");
    assert!(json["suspend"]["event"].is_null());
}

#[tokio::test]
async fn mutation_select_rejects_unknown_wallpaper() {
    let schema = running_schema();
    let response = schema.execute(r#"mutation { select(id: "nope") { event { kind } } }"#).await;
    assert_eq!(response.errors.len(), 1);
    assert!(response.errors[0].message.contains("unknown wallpaper item: nope"));
}

#[tokio::test]
async fn mutation_set_playlist_rejects_unknown_playlist() {
    let schema = running_schema();
    let response = schema.execute(r#"mutation { setPlaylist(id: "ghost") { event { kind } } }"#).await;
    assert_eq!(response.errors.len(), 1);
    assert!(response.errors[0].message.contains("unknown playlist: ghost"));
}

#[tokio::test]
async fn subscription_state_changed_yields_current_first() {
    let schema = running_schema();
    let mut stream = schema.execute_stream("subscription { stateChanged { currentWallpaper playback } }");
    let first = stream.next().await.expect("initial snapshot");
    assert!(first.errors.is_empty(), "errors: {:?}", first.errors);
    let json = serde_json::to_value(&first.data).expect("data serializes");
    assert_eq!(json["stateChanged"]["currentWallpaper"], "a");
}

#[tokio::test]
async fn subscription_wallpaper_events_follows_mutations() {
    let schema = running_schema();
    // The subscription resolver subscribes on first poll - consume
    // the stream in a task so it registers before the mutation's
    // event fires.
    let mut stream = schema.execute_stream("subscription { wallpaperEvents { kind wallpaper } }");
    let (events_tx, mut events_rx) = tokio::sync::mpsc::channel(4);
    let forward = tokio::spawn(async move {
        while let Some(item) = stream.next().await {
            if events_tx.send(item).await.is_err() {
                break;
            }
        }
    });
    tokio::task::yield_now().await;
    let response = schema.execute("mutation { next { event { kind } } }").await;
    assert!(response.errors.is_empty(), "errors: {:?}", response.errors);
    let event = tokio::time::timeout(std::time::Duration::from_secs(5), events_rx.recv())
        .await
        .expect("wallpaper event within 5s")
        .expect("stream stays open");
    forward.abort();
    assert!(event.errors.is_empty(), "errors: {:?}", event.errors);
    let json = serde_json::to_value(&event.data).expect("data serializes");
    assert_eq!(json["wallpaperEvents"]["kind"], "WALLPAPER_CHANGED");
    assert_eq!(json["wallpaperEvents"]["wallpaper"], "b");
}

#[test]
fn committed_sdl_matches_generated() {
    let schema = static_schema();
    let committed = include_str!("../schema.graphql");
    assert_eq!(
        schema.sdl().trim(),
        committed.trim(),
        "schema.graphql is stale - regenerate via `cargo run -p wallpaper-engine-graphql --bin export_schema`"
    );
}
