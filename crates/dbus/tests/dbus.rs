//! Integration test against a private `dbus-daemon` session bus:
//! method calls reach the engine (command -> event -> property),
//! signals arrive on the client connection.

use std::io::BufRead;
use std::io::BufReader;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;
use std::time::Duration;
use std::time::Instant;
use wallpaper_engine_dbus::BUS_NAME;
use wallpaper_engine_dbus::OBJECT_PATH;
use wallpaper_engine_dbus::WallpaperService;
use wallpaper_engine_dbus::serve_on_connection;
use wallpaper_engine_engine::ConfigFile;
use wallpaper_engine_engine::Engine;
use wallpaper_engine_runtime::WallpaperRuntime;
use zbus::Connection;
use zbus::connection;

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

/// A private session bus, killed on drop.
struct TestBus {
    child: Child,
    address: String,
}

impl TestBus {
    fn spawn() -> Option<Self> {
        let mut child = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address=1"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdout = child.stdout.take()?;
        let address = BufReader::new(stdout).lines().next()?.ok()?;
        Some(Self { child, address })
    }

    async fn connection(&self) -> Connection {
        connection::Builder::address(self.address.as_str())
            .expect("valid bus address")
            .build()
            .await
            .expect("connect to private bus")
    }
}

impl Drop for TestBus {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

fn engine() -> Engine {
    let config = ConfigFile::from_toml_str(SIMPLE)
        .expect("toml parses")
        .into_config(None)
        .expect("config validates");
    Engine::new(config, 42, Instant::now())
}

/// Server connection carrying the service + signal loop.
async fn serve_connection(bus: &TestBus) -> (Connection, tokio::task::JoinHandle<()>) {
    let (runtime, handle) = WallpaperRuntime::with_engine(engine());
    runtime.spawn();
    let connection = connection::Builder::address(bus.address.as_str())
        .expect("valid bus address")
        .name(BUS_NAME)
        .expect("name")
        .serve_at(OBJECT_PATH, WallpaperService::new(handle.clone()))
        .expect("serve_at")
        .build()
        .await
        .expect("server connection");
    let forward = tokio::spawn({
        let connection = connection.clone();
        async move {
            let _ = serve_on_connection(&connection, handle).await;
        }
    });
    (connection, forward)
}

#[zbus::proxy(
    interface = "io.smearor.WallPaperEngine1",
    default_service = "io.smearor.WallPaperEngine",
    default_path = "/io/smearor/WallPaperEngine"
)]
trait EngineProxy {
    fn next(&self) -> zbus::Result<()>;
    fn set_visible(&self, visible: bool) -> zbus::Result<()>;

    #[zbus(signal)]
    fn wallpaper_changed(&self, wallpaper: String) -> zbus::Result<()>;

    #[zbus(property(emits_changed_signal = "false"))]
    fn visible(&self) -> zbus::Result<bool>;

    #[zbus(property(emits_changed_signal = "false"))]
    fn current_wallpaper(&self) -> zbus::Result<String>;
}

#[tokio::test]
async fn method_calls_reach_engine_and_emit_signals() {
    let Some(bus) = TestBus::spawn() else {
        eprintln!("dbus-daemon unavailable - skipping D-Bus integration test");
        return;
    };
    let (_server, forward) = serve_connection(&bus).await;
    let client = bus.connection().await;
    let proxy = EngineProxyProxy::new(&client).await.expect("proxy");

    assert_eq!(proxy.current_wallpaper().await.expect("property"), "a");
    assert!(proxy.visible().await.expect("property"));

    let mut wallpaper_events = proxy.receive_wallpaper_changed().await.expect("signal stream");
    proxy.next().await.expect("Next call");

    use futures_util::StreamExt;
    let signal = tokio::time::timeout(Duration::from_secs(5), wallpaper_events.next())
        .await
        .expect("WallpaperChanged within 5s")
        .expect("signal body");
    assert_eq!(signal.args().expect("signal args").wallpaper, "b");
    assert_eq!(proxy.current_wallpaper().await.expect("property"), "b");

    proxy.set_visible(false).await.expect("SetVisible call");
    assert!(!proxy.visible().await.expect("property"));

    forward.abort();
}
