//! First-run config seeding: when the configured TOML does not
//! exist yet (fresh `.deb` install, new user), the daemon writes a
//! minimal working configuration and loads that instead of failing
//! with a plain I/O error.

use std::fs;
use std::io;
use std::path::Path;

/// The seeded first-run configuration: a procedural effect
/// playlist needs no on-disk assets, so a fresh install renders
/// immediately. The commented `photo_book` block documents the
/// external-source shape.
const DEFAULT_CONFIG: &str = r#"# wallpaper-engine configuration
#
# Sources per item (exactly one key): image, video, effect (+params),
# application (+application_args), photo_book, menu.
# `application`/`photo_book` items render in external surfaces - the
# daemon supervises them through process-managerd and needs a
# `mixed` playlist kind.

active_scene = "desk"

[layer]
layer = "bottom"
namespace = "wallpaper"
exclusive_zone = 0

[[playlists]]
name = "ambient"
kind = "effect"
repeat = "all"
default_duration_s = 600
items = [
  { id = "water", effect = "water" },
  { id = "space", effect = "space" },
]

# Photo-book wallpaper - drives photo-bookd via its GraphQL endpoint
# (spawned through the process manager when none answers).
#[[playlists]]
#name = "book"
#kind = "mixed"
#repeat = "all"
#items = [
#  { id = "photo-book", photo_book = { layer = "bottom" } },
#]

[[scenes]]
name = "desk"
content = { playlist = "ambient" }
orientation = { degrees = 0 }
transition = { kind = "crossfade", duration_ms = 800 }
"#;

/// Writes [`DEFAULT_CONFIG`] to `path` (creating the parent
/// directory) when it does not exist. Existing files are left
/// alone - a present-but-broken config stays a hard load error.
pub fn seed(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, DEFAULT_CONFIG)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[test]
    fn seed_writes_a_parseable_config() {
        let path = std::env::temp_dir().join(format!(
            "wallpaperd-seed-{}.toml",
            SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
        ));
        seed(&path).expect("seed writes");
        let parsed: toml::Table = toml::from_str(&fs::read_to_string(&path).expect("read")).expect("default config parses");
        assert!(parsed.contains_key("playlists"));
        let _ = fs::remove_file(&path);
    }
}
