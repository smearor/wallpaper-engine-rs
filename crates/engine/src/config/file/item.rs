use crate::config::file::photo_book::PhotoBookFile;
use serde::Deserialize;
use serde::Serialize;
use std::path::PathBuf;

/// One playlist entry - exactly one source key required.
#[derive(Debug, Serialize, Deserialize)]
pub struct ItemFile {
    /// Optional stable id; the engine assigns a ULID when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Image source path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<PathBuf>,
    /// Video source path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<PathBuf>,
    /// Effect name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    /// Effect parameters (only together with `effect`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<toml::Table>,
    /// Application source reference - spawned through the
    /// process-manager daemon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application: Option<String>,
    /// Extra spawn arguments (only together with `application`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub application_args: Option<Vec<String>>,
    /// Photo-book source - the photo-book daemon is driven via
    /// `photo-book-client` (and spawned through the process manager
    /// when no instance answers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo_book: Option<PhotoBookFile>,
    /// Menu source reference (Phase 9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menu: Option<String>,
    /// Per-item duration in seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_s: Option<u64>,
    /// Loop this item indefinitely.
    #[serde(rename = "loop", default, skip_serializing_if = "is_false")]
    pub loop_item: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}
