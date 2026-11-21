use thiserror::Error;

/// Errors returned by domain type construction.
///
/// Engine-level errors (unknown references, command rejections, I/O)
/// live in `wallpaper-engine-engine::EngineError`; this type only
/// covers violated newtype invariants.
#[derive(Debug, Error)]
pub enum ModelError {
    /// An identifier or name string must not be empty.
    #[error("identifier or name must not be empty")]
    EmptyIdentifier,
    /// A duration must be strictly positive.
    #[error("duration must be positive, got {0} seconds")]
    NonPositiveDuration(u64),
}
