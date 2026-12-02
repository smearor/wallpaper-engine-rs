use tokio::time::Duration;
use tokio::time::Instant;
use tokio::time::advance;
use wallpaper_engine_engine::ConfigFile;
use wallpaper_engine_engine::Engine;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_model::WallpaperId;
use wallpaper_engine_runtime::WallpaperRuntime;

const SIMPLE: &str = r#"
active_scene = "main"

[[playlists]]
name = "images"
kind = "image"
default_duration_s = 300
items = [ { id = "a", image = "a.jpg" }, { id = "b", image = "b.jpg" } ]

[[scenes]]
name = "main"
content = { playlist = "images" }
"#;

fn engine_fixture() -> Engine {
    let config = ConfigFile::from_toml_str(SIMPLE)
        .expect("toml parses")
        .into_config(None)
        .expect("config validates");
    // The engine runs on the tokio clock - under start_paused tests
    // its injected `now` freezes with the driver.
    Engine::new(config, 42, Instant::now().into_std())
}

#[tokio::test]
async fn command_produces_event_and_snapshot() {
    let (runtime, handle) = WallpaperRuntime::with_engine(engine_fixture());
    let task = runtime.spawn();
    let mut events = handle.subscribe();
    handle.send_command(WallpaperCommand::Next).await.expect("send");

    let event = events.recv().await.expect("event");
    assert!(matches!(event, DomainEvent::WallpaperChanged { .. }));
    let snapshot = handle.snapshot();
    assert_eq!(snapshot.current_wallpaper, Some(WallpaperId::new("b")));
    drop(handle);
    task.await.expect("runtime ends on channel close");
}

#[tokio::test]
async fn rejected_command_does_not_publish() {
    let (runtime, handle) = WallpaperRuntime::with_engine(engine_fixture());
    let task = runtime.spawn();
    let mut events = handle.subscribe();
    handle.send_command(WallpaperCommand::Select(WallpaperId::new("missing"))).await.expect("send");
    tokio::task::yield_now().await;
    assert!(matches!(events.try_recv(), Err(tokio::sync::broadcast::error::TryRecvError::Empty)));
    drop(handle);
    task.await.expect("runtime ends");
}

#[tokio::test(start_paused = true)]
async fn deadline_fires_tick_and_advances_item() {
    let (runtime, handle) = WallpaperRuntime::with_engine(engine_fixture());
    let task = runtime.spawn();
    let mut events = handle.subscribe();

    advance(Duration::from_secs(300)).await;
    let event = events.recv().await.expect("tick event");
    assert!(matches!(event, DomainEvent::WallpaperChanged { .. }));
    drop(handle);
    task.await.expect("runtime ends");
}

#[tokio::test(start_paused = true)]
async fn suspend_freezes_deadlines_resume_rearms() {
    let (runtime, handle) = WallpaperRuntime::with_engine(engine_fixture());
    let task = runtime.spawn();
    let mut events = handle.subscribe();

    handle.send_command(WallpaperCommand::Suspend).await.expect("suspend");
    while let Ok(event) = events.recv().await {
        if matches!(event, DomainEvent::LifecycleChanged { .. }) {
            break;
        }
    }
    // No deadline is armed while suspended - long advance, no tick.
    advance(Duration::from_secs(9999)).await;
    tokio::task::yield_now().await;
    assert!(matches!(events.try_recv(), Err(tokio::sync::broadcast::error::TryRecvError::Empty)));

    // State commands still apply while suspended.
    handle.send_command(WallpaperCommand::Pause).await.expect("pause");
    let event = events.recv().await.expect("state event");
    assert!(matches!(event, DomainEvent::PlaybackChanged { .. }));

    handle.send_command(WallpaperCommand::Resume).await.expect("resume");
    while let Ok(event) = events.recv().await {
        if matches!(event, DomainEvent::LifecycleChanged { .. }) {
            break;
        }
    }
    // Resume armed the next deadline again: Play first, then tick advance.
    handle.send_command(WallpaperCommand::Play).await.expect("play");
    let event = events.recv().await.expect("play event");
    assert!(matches!(event, DomainEvent::PlaybackChanged { .. }));
    advance(Duration::from_secs(300)).await;
    let event = events.recv().await.expect("tick after resume");
    assert!(matches!(event, DomainEvent::WallpaperChanged { .. }));
    drop(handle);
    task.await.expect("runtime ends");
}

#[tokio::test]
async fn notify_item_ended_advances() {
    let (runtime, handle) = WallpaperRuntime::with_engine(engine_fixture());
    let task = runtime.spawn();
    let mut events = handle.subscribe();
    handle.notify_item_ended();
    let event = events.recv().await.expect("advance event");
    assert!(matches!(event, DomainEvent::WallpaperChanged { .. }));
    drop(handle);
    task.await.expect("runtime ends");
}

#[tokio::test]
async fn send_confirmed_returns_event_and_snapshot() {
    let (runtime, handle) = WallpaperRuntime::with_engine(engine_fixture());
    let task = runtime.spawn();
    let confirmed = handle
        .send_confirmed(WallpaperCommand::Next, |event| matches!(event, DomainEvent::WallpaperChanged { .. }))
        .await
        .expect("confirmed");
    assert!(matches!(confirmed.event, Some(DomainEvent::WallpaperChanged { .. })));
    assert_eq!(confirmed.snapshot.current_wallpaper, Some(WallpaperId::new("b")));
    drop(handle);
    task.await.expect("runtime ends");
}
