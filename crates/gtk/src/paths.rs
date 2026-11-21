use std::path::Path;
use std::path::PathBuf;

/// Expands a leading `~/` against `$HOME`; other paths pass through.
pub fn expand_tilde(path: &Path) -> PathBuf {
    match path.to_str() {
        Some(rest) if rest == "~" || rest.starts_with("~/") => std::env::var("HOME")
            .map(|home| PathBuf::from(home).join(rest.trim_start_matches("~/")))
            .unwrap_or_else(|_| path.to_path_buf()),
        _ => path.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_tilde_to_home() {
        let expanded = expand_tilde(Path::new("~/Videos/a.mp4"));
        let home = std::env::var("HOME").expect("HOME set");
        assert_eq!(expanded, PathBuf::from(home).join("Videos/a.mp4"));
    }

    #[test]
    fn absolute_paths_pass_through() {
        let path = Path::new("/opt/wall/a.mp4");
        assert_eq!(expand_tilde(path), PathBuf::from("/opt/wall/a.mp4"));
    }
}
