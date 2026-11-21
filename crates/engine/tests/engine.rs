use std::path::PathBuf;
use std::time::Duration;
use std::time::Instant;
use wallpaper_engine_engine::Engine;
use wallpaper_engine_engine::EngineError;
use wallpaper_engine_model::DomainEvent;
use wallpaper_engine_model::LifecycleState;
use wallpaper_engine_model::PlaybackState;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::WallpaperCommand;
use wallpaper_engine_model::WallpaperId;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

fn engine_fixture(name: &str, seed: u64, now: Instant) -> Engine {
    Engine::load(fixture(name), seed, now).expect("fixture loads")
}

fn engine_from_toml(document: &str, seed: u64, now: Instant) -> Engine {
    let file = wallpaper_engine_engine::ConfigFile::from_toml_str(document).expect("parses");
    Engine::new(file.into_config(None).expect("validates"), seed, now)
}

const SIMPLE: &str = r#"
active_scene = "main"

[[playlists]]
name = "seq"
kind = "image"
order = "sequential"
repeat = "all"
default_duration_s = 10
items = [
  { id = "a", image = "a.jpg" },
  { id = "b", image = "b.jpg" },
  { id = "c", image = "c.jpg" },
]

[[scenes]]
name = "main"
content = { playlist = "seq" }
orientation = { degrees = 90 }
"#;

fn wallpaper(id: &str) -> DomainEvent {
    DomainEvent::WallpaperChanged {
        wallpaper: WallpaperId::new(id),
    }
}

#[test]
fn valid_fixture_loads_and_activates_rotation() {
    let engine = engine_fixture("valid.toml", 42, Instant::now());
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.active_scene, SceneId::new("desk"));
    // The rotation's first entry activates "nature".
    assert_eq!(snapshot.active_playlist, Some(PlaylistId::new("nature")));
    assert!(snapshot.current_wallpaper.is_some());
    assert_eq!(snapshot.playback, PlaybackState::Playing);
    assert_eq!(snapshot.lifecycle, LifecycleState::Running);
    assert_eq!(engine.interaction().endpoint.as_deref(), Some("http://localhost:8080/graphql"));
}

#[test]
fn shuffle_is_seeded_and_deterministic() {
    let now = Instant::now();
    let first: Vec<_> = (0..3)
        .map(|seed| engine_fixture("valid.toml", seed, now).snapshot().current_wallpaper)
        .collect();
    let repeat: Vec<_> = (0..3)
        .map(|seed| engine_fixture("valid.toml", seed, now).snapshot().current_wallpaper)
        .collect();
    assert_eq!(first, repeat, "same seeds must produce the same order");
}

#[test]
fn sequential_items_advance_on_tick() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(SIMPLE, 1, t0);
    assert_eq!(engine.snapshot().current_wallpaper, Some(WallpaperId::new("a")));

    assert!(engine.tick(t0 + Duration::from_secs(9)).is_empty());
    assert_eq!(engine.tick(t0 + Duration::from_secs(10)), vec![wallpaper("b")]);
    assert_eq!(engine.tick(t0 + Duration::from_secs(20)), vec![wallpaper("c")]);
    // Repeat::All wraps back to the first item.
    assert_eq!(engine.tick(t0 + Duration::from_secs(30)), vec![wallpaper("a")]);
}

#[test]
fn repeat_off_stops_at_playlist_end() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(&SIMPLE.replace("repeat = \"all\"", "repeat = \"off\""), 1, t0);
    engine.tick(t0 + Duration::from_secs(10));
    engine.tick(t0 + Duration::from_secs(20));
    assert_eq!(
        engine.tick(t0 + Duration::from_secs(30)),
        vec![DomainEvent::PlaybackChanged { state: PlaybackState::Stopped }]
    );
    assert_eq!(engine.snapshot().playback, PlaybackState::Stopped);
}

#[test]
fn repeat_one_replays_current_item() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(&SIMPLE.replace("repeat = \"all\"", "repeat = \"one\""), 1, t0);
    assert!(engine.tick(t0 + Duration::from_secs(10)).is_empty());
    assert!(engine.tick(t0 + Duration::from_secs(20)).is_empty());
    assert_eq!(engine.snapshot().current_wallpaper, Some(WallpaperId::new("a")));
}

#[test]
fn loop_item_replays_itself() {
    let t0 = Instant::now();
    let mut engine = engine_fixture("valid.toml", 42, t0);
    engine.apply(&WallpaperCommand::SetPlaylist(PlaylistId::new("lofi")), t0).expect("set playlist");
    // The single looping item never advances - even past its end.
    assert_eq!(engine.item_ended(t0), Vec::<DomainEvent>::new());
    assert_eq!(engine.snapshot().current_wallpaper, Some(WallpaperId::new("lofi-loop")));
}

#[test]
fn next_previous_and_select_move_the_cursor() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(SIMPLE, 1, t0);
    assert_eq!(engine.apply(&WallpaperCommand::Next, t0).expect("next"), vec![wallpaper("b")]);
    assert_eq!(engine.apply(&WallpaperCommand::Next, t0).expect("next"), vec![wallpaper("c")]);
    // Manual next wraps as well.
    assert_eq!(engine.apply(&WallpaperCommand::Next, t0).expect("next"), vec![wallpaper("a")]);
    assert_eq!(engine.apply(&WallpaperCommand::Previous, t0).expect("prev"), vec![wallpaper("c")]);
    assert_eq!(engine.apply(&WallpaperCommand::Select(WallpaperId::new("a")), t0).expect("select"), vec![wallpaper("a")]);
    assert!(matches!(
        engine.apply(&WallpaperCommand::Select(WallpaperId::new("missing")), t0),
        Err(EngineError::WallpaperNotFound(_))
    ));
}

#[test]
fn set_scene_resets_cursor_and_emits_changes() {
    let t0 = Instant::now();
    let mut engine = engine_fixture("valid.toml", 42, t0);
    let events = engine.apply(&WallpaperCommand::SetScene(SceneId::new("presentation")), t0).expect("set scene");
    assert!(
        events
            .iter()
            .any(|event| matches!(event, DomainEvent::SceneChanged { scene } if scene == &SceneId::new("presentation")))
    );
    let snapshot = engine.snapshot();
    assert_eq!(snapshot.active_scene, SceneId::new("presentation"));
    assert_eq!(snapshot.active_playlist, Some(PlaylistId::new("nature")));
    // Degrees-180 orientation replaced the seat orientation.
    assert!(matches!(snapshot.orientation, wallpaper_engine_model::SceneOrientation::Degrees(_)));
    assert!(matches!(
        engine.apply(&WallpaperCommand::SetScene(SceneId::new("missing")), t0),
        Err(EngineError::SceneNotFound(_))
    ));
}

#[test]
fn playlist_rotation_switches_via_ticks() {
    let t0 = Instant::now();
    let mut engine = engine_fixture("valid.toml", 42, t0);
    // daycycle: nature 3600s, then ambient 1800s.
    assert_eq!(engine.snapshot().active_playlist, Some(PlaylistId::new("nature")));
    let events = engine.tick(t0 + Duration::from_secs(3600));
    assert!(events.iter().any(|event| matches!(
        event,
        DomainEvent::PlaylistChanged { playlist, via_rotation: true } if playlist == &PlaylistId::new("ambient")
    )));
    let events = engine.tick(t0 + Duration::from_secs(3600 + 1800));
    assert!(events.iter().any(|event| matches!(
        event,
        DomainEvent::PlaylistChanged { playlist, via_rotation: true } if playlist == &PlaylistId::new("nature")
    )));
}

#[test]
fn set_rotation_enable_and_disable() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(SIMPLE, 1, t0);
    // No rotation named in SIMPLE - rejected.
    assert!(matches!(
        engine.apply(
            &WallpaperCommand::SetRotation {
                name: wallpaper_engine_model::RotationName::new("daycycle"),
                enabled: true
            },
            t0
        ),
        Err(EngineError::RotationNotFound(_))
    ));

    let mut engine2 = engine_fixture("valid.toml", 42, t0);
    engine2
        .apply(&WallpaperCommand::SetPlaylist(PlaylistId::new("lofi")), t0)
        .expect("set playlist");
    // Disabling freezes on the current playlist - no events, no more switches.
    assert!(
        engine2
            .apply(
                &WallpaperCommand::SetRotation {
                    name: wallpaper_engine_model::RotationName::new("daycycle"),
                    enabled: false
                },
                t0
            )
            .expect("disable")
            .is_empty()
    );
    assert_eq!(engine2.snapshot().active_playlist, Some(PlaylistId::new("lofi")));
    assert!(engine2.tick(t0 + Duration::from_secs(9999)).is_empty());
    assert_eq!(engine2.snapshot().current_wallpaper, Some(WallpaperId::new("lofi-loop")));
}

#[test]
fn suspend_freezes_ticks_resume_rebases() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(SIMPLE, 1, t0);
    engine.apply(&WallpaperCommand::Suspend, t0).expect("suspend");
    assert_eq!(engine.snapshot().lifecycle, LifecycleState::Suspended);
    // Ticks while suspended neither advance nor emit.
    assert!(engine.tick(t0 + Duration::from_secs(60)).is_empty());
    assert_eq!(engine.snapshot().current_wallpaper, Some(WallpaperId::new("a")));
    // State commands still apply while suspended.
    assert_eq!(engine.apply(&WallpaperCommand::Next, t0).expect("next"), vec![wallpaper("b")]);
    engine.apply(&WallpaperCommand::Previous, t0).expect("back");
    // Resume rebases the clock - the suspended gap does not advance.
    engine.apply(&WallpaperCommand::Resume, t0 + Duration::from_secs(60)).expect("resume");
    assert!(engine.tick(t0 + Duration::from_secs(60)).is_empty());
    assert_eq!(engine.tick(t0 + Duration::from_secs(70)), vec![wallpaper("b")]);
}

#[test]
fn pause_freezes_item_elapsed() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(SIMPLE, 1, t0);
    engine.tick(t0 + Duration::from_secs(9));
    engine.apply(&WallpaperCommand::Pause, t0 + Duration::from_secs(9)).expect("pause");
    engine.apply(&WallpaperCommand::Play, t0 + Duration::from_secs(60)).expect("play");
    assert!(engine.tick(t0 + Duration::from_secs(60)).is_empty());
    assert_eq!(engine.tick(t0 + Duration::from_secs(61)), vec![wallpaper("b")]);
}

#[test]
fn next_due_reports_earliest_deadline() {
    let t0 = Instant::now();
    let engine = engine_fixture("valid.toml", 42, t0);
    // nature items have 300s default (shuffled first may differ, so
    // just check it is before the 3600s rotation boundary).
    let due = engine.next_due(t0).expect("running engine has a due");
    assert!(due <= t0 + Duration::from_secs(3600));
    let mut suspended = engine_from_toml(SIMPLE, 1, t0);
    suspended.apply(&WallpaperCommand::Suspend, t0).expect("suspend");
    assert_eq!(suspended.next_due(t0), None);
}

#[test]
fn playlist_crud_enforces_references() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(SIMPLE, 1, t0);
    // The active playlist cannot be removed.
    assert!(matches!(
        engine.apply(&WallpaperCommand::RemovePlaylist(PlaylistId::new("seq")), t0),
        Err(EngineError::PlaylistInUse(_))
    ));
    // Upsert a fresh playlist, then remove it.
    let mut playlist = wallpaper_engine_model::Playlist::new(
        PlaylistId::new("extra"),
        wallpaper_engine_model::PlaylistName::new("extra"),
        wallpaper_engine_model::PlaylistKind::Image,
    );
    playlist.items.push(wallpaper_engine_model::PlaylistItem::new(
        WallpaperId::new("x"),
        wallpaper_engine_model::WallpaperSource::Image {
            path: wallpaper_engine_model::ImagePath::new("x.jpg"),
        },
    ));
    assert_eq!(
        engine.apply(&WallpaperCommand::UpsertPlaylist(playlist), t0).expect("upsert"),
        vec![DomainEvent::PlaylistDefined {
            playlist: PlaylistId::new("extra")
        }]
    );
    assert_eq!(
        engine.apply(&WallpaperCommand::RemovePlaylist(PlaylistId::new("extra")), t0).expect("remove"),
        vec![DomainEvent::PlaylistRemoved {
            playlist: PlaylistId::new("extra")
        }]
    );
    // An empty playlist is rejected on upsert.
    let empty = wallpaper_engine_model::Playlist::new(
        PlaylistId::new("empty"),
        wallpaper_engine_model::PlaylistName::new("empty"),
        wallpaper_engine_model::PlaylistKind::Image,
    );
    assert!(matches!(engine.apply(&WallpaperCommand::UpsertPlaylist(empty), t0), Err(EngineError::EmptyPlaylist(_))));
}

#[test]
fn scene_crud_enforces_active_and_refs() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(SIMPLE, 1, t0);
    // The active scene cannot be removed.
    assert!(matches!(
        engine.apply(&WallpaperCommand::RemoveScene(SceneId::new("main")), t0),
        Err(EngineError::SceneIsActive(_))
    ));
    // A scene referencing a missing playlist is rejected.
    let bad = wallpaper_engine_model::Scene::new(
        SceneId::new("bad"),
        wallpaper_engine_model::SceneName::new("bad"),
        wallpaper_engine_model::SceneContent::Playlist(PlaylistId::new("missing")),
    );
    assert!(matches!(engine.apply(&WallpaperCommand::UpsertScene(bad), t0), Err(EngineError::PlaylistNotFound(_))));
    // A valid scene upserts and removes cleanly.
    let scene = wallpaper_engine_model::Scene::new(
        SceneId::new("alt"),
        wallpaper_engine_model::SceneName::new("alt"),
        wallpaper_engine_model::SceneContent::Playlist(PlaylistId::new("seq")),
    );
    assert_eq!(
        engine.apply(&WallpaperCommand::UpsertScene(scene), t0).expect("upsert"),
        vec![DomainEvent::SceneDefined { scene: SceneId::new("alt") }]
    );
    assert_eq!(
        engine.apply(&WallpaperCommand::RemoveScene(SceneId::new("alt")), t0).expect("remove"),
        vec![DomainEvent::SceneRemoved { scene: SceneId::new("alt") }]
    );
}

#[test]
fn set_effect_params_updates_effect_items() {
    let t0 = Instant::now();
    let mut engine = engine_fixture("valid.toml", 42, t0);
    let params = wallpaper_engine_model::EffectParams::new(serde_json::json!({ "speed": 2.0 }));
    let events = engine
        .apply(
            &WallpaperCommand::SetEffectParams {
                playlist: PlaylistId::new("ambient"),
                params,
            },
            t0,
        )
        .expect("set params");
    assert_eq!(
        events,
        vec![DomainEvent::EffectParamsChanged {
            playlist: PlaylistId::new("ambient")
        }]
    );
    let ambient = engine
        .playlists()
        .find(|playlist| playlist.id == PlaylistId::new("ambient"))
        .expect("ambient exists");
    for item in &ambient.items {
        let wallpaper_engine_model::WallpaperSource::Effect { params, .. } = &item.source else {
            panic!("effect item")
        };
        assert_eq!(params.as_value()["speed"], serde_json::json!(2.0));
    }
    assert!(matches!(
        engine.apply(
            &WallpaperCommand::SetEffectParams {
                playlist: PlaylistId::new("missing"),
                params: wallpaper_engine_model::EffectParams::empty()
            },
            t0
        ),
        Err(EngineError::PlaylistNotFound(_))
    ));
}

#[test]
fn settings_commands_emit_change_events() {
    let t0 = Instant::now();
    let mut engine = engine_from_toml(SIMPLE, 1, t0);
    use wallpaper_engine_model::FitMode;
    use wallpaper_engine_model::TransitionKind;
    use wallpaper_engine_model::Volume;
    assert_eq!(
        engine.apply(&WallpaperCommand::SetVolume(Volume::new(0.5)), t0).expect("volume"),
        vec![DomainEvent::VolumeChanged { volume: Volume::new(0.5) }]
    );
    assert!(engine.apply(&WallpaperCommand::SetVolume(Volume::new(0.5)), t0).expect("idempotent").is_empty());
    assert_eq!(
        engine.apply(&WallpaperCommand::SetFitMode(FitMode::Tile), t0).expect("fit"),
        vec![DomainEvent::FitModeChanged { fit: FitMode::Tile }]
    );
    assert_eq!(
        engine.apply(&WallpaperCommand::SetTransition(TransitionKind::Fade), t0).expect("transition"),
        vec![DomainEvent::TransitionChanged {
            transition: TransitionKind::Fade
        }]
    );
    assert_eq!(
        engine.apply(&WallpaperCommand::SetVisible(false), t0).expect("hide"),
        vec![DomainEvent::VisibilityChanged { visible: false }]
    );
}

#[test]
fn save_and_reload_roundtrip() {
    let t0 = Instant::now();
    let dir = std::env::temp_dir().join(format!("wallpaper-engine-test-{}", ulid::Ulid::new()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("config.toml");
    std::fs::copy(fixture("valid.toml"), &path).expect("copy fixture");

    let mut engine = Engine::load(&path, 42, t0).expect("load");
    assert_eq!(engine.apply(&WallpaperCommand::SaveConfig, t0).expect("save"), vec![DomainEvent::ConfigSaved]);
    let events = engine.apply(&WallpaperCommand::Reload, t0).expect("reload");
    assert!(events.contains(&DomainEvent::ConfigReloaded));
    assert_eq!(engine.snapshot().active_scene, SceneId::new("desk"));
    std::fs::remove_dir_all(&dir).ok();

    // An in-memory engine cannot save or reload.
    let mut memory = engine_from_toml(SIMPLE, 1, t0);
    assert!(matches!(memory.apply(&WallpaperCommand::SaveConfig, t0), Err(EngineError::NoConfigPath)));
    assert!(matches!(memory.apply(&WallpaperCommand::Reload, t0), Err(EngineError::NoConfigPath)));
}
