//! Prints the GraphQL SDL to stdout.
//!
//! Regenerate `schema.graphql` after schema changes:
//! `cargo run -p wallpaper-engine-graphql --bin export_schema`
//! (requires the model's `async-graphql` feature, enabled via the
//! crate's own dependency declaration).

use std::time::Instant;
use wallpaper_engine_engine::ConfigFile;
use wallpaper_engine_engine::Engine;
use wallpaper_engine_graphql::build_schema;
use wallpaper_engine_runtime::WallpaperRuntime;

/// Minimal valid config - the SDL is static, the state only needs
/// to exist so the schema can hold a handle.
const EMPTY: &str = r#"
active_scene = "main"

[[playlists]]
name = "images"
kind = "image"
items = [ { id = "a", image = "a.jpg" } ]

[[scenes]]
name = "main"
content = { playlist = "images" }
"#;

fn main() {
    let config = ConfigFile::from_toml_str(EMPTY)
        .and_then(|file| file.into_config(None))
        .unwrap_or_else(|error| panic!("fixture config: {error}"));
    let engine = Engine::new(config, 0, Instant::now());
    let (runtime, handle) = WallpaperRuntime::with_engine(engine);
    drop(runtime);
    println!("{}", build_schema(handle).sdl());
}
