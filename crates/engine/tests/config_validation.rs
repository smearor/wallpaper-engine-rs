use smearor_commons_layout::{TableAnchor, TableSide};
use std::path::PathBuf;
use wallpaper_engine_engine::Config;
use wallpaper_engine_engine::ConfigFile;
use wallpaper_engine_engine::EngineError;
use wallpaper_engine_model::PlaylistId;
use wallpaper_engine_model::SceneId;
use wallpaper_engine_model::{ModelError, SceneOrientation};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

#[test]
fn valid_fixture_validates() {
    let config = Config::load(fixture("valid.toml")).expect("valid fixture loads");
    assert_eq!(config.active_scene, SceneId::new("desk"));
    assert_eq!(config.playlists.len(), 3);
    assert_eq!(config.rotations.len(), 1);
    assert_eq!(config.scenes.len(), 2);
    // Effect params converted from TOML table to JSON.
    let ambient = config
        .playlists
        .iter()
        .find(|playlist| playlist.id == PlaylistId::new("ambient"))
        .expect("ambient");
    let wallpaper_engine_model::WallpaperSource::Effect { params, .. } = &ambient.items[0].source else {
        panic!("first ambient item must be an effect")
    };
    assert_eq!(params.as_value()["ripple_density"], serde_json::json!(1.0));
    // Seat name "south" maps to the bottom table side.
    let desk = config.scenes.iter().find(|scene| scene.id == SceneId::new("desk")).expect("desk");
    assert!(matches!(desk.orientation, SceneOrientation::Seat(seat) if seat.anchor == TableAnchor::Side(TableSide::Bottom)));
}

#[test]
fn duplicate_playlist_names_rejected() {
    assert!(matches!(
        Config::load(fixture("duplicate_playlist.toml")),
        Err(EngineError::DuplicatePlaylistName(name)) if name == "dup"
    ));
}

#[test]
fn dead_playlist_reference_rejected() {
    assert!(matches!(
        Config::load(fixture("dead_reference.toml")),
        Err(EngineError::PlaylistNotFound(playlist)) if playlist == PlaylistId::new("missing")
    ));
}

#[test]
fn empty_playlist_rejected() {
    assert!(matches!(Config::load(fixture("empty_playlist.toml")), Err(EngineError::EmptyPlaylist(name)) if name == "empty"));
}

#[test]
fn kind_mismatch_rejected() {
    assert!(matches!(
        Config::load(fixture("kind_mismatch.toml")),
        Err(EngineError::IncompatibleItem { playlist, index: 0, .. }) if playlist == "videos"
    ));
}

#[test]
fn zero_duration_rejected() {
    assert!(matches!(
        Config::load(fixture("zero_duration.toml")),
        Err(EngineError::Model(ModelError::NonPositiveDuration(0)))
    ));
}

#[test]
fn ambiguous_or_missing_source_rejected() {
    assert!(matches!(
        Config::load(fixture("invalid_item.toml")),
        Err(EngineError::InvalidItemSource { playlist, index: 0 }) if playlist == "broken"
    ));
}

#[test]
fn invalid_orientation_rejected() {
    let document = r#"
active_scene = "main"
[[playlists]]
name = "p"
kind = "image"
items = [ { image = "a.jpg" } ]
[[scenes]]
name = "main"
content = { playlist = "p" }
orientation = { seat = "upside-down" }
"#;
    let file = ConfigFile::from_toml_str(document).expect("parses");
    assert!(matches!(file.into_config(None), Err(EngineError::UnknownSeatName { seat, .. }) if seat == "upside-down"));
}

#[test]
fn missing_active_scene_defaults_to_first() {
    let document = r#"
[[playlists]]
name = "p"
kind = "image"
items = [ { image = "a.jpg" } ]
[[scenes]]
name = "fallback"
content = { playlist = "p" }
"#;
    let file = ConfigFile::from_toml_str(document).expect("parses");
    let config = file.into_config(None).expect("validates");
    assert_eq!(config.active_scene, SceneId::new("fallback"));
}
