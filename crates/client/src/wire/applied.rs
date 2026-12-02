//! `AppliedObject` - the `Applied` wire shape (`event` plus
//! `snapshot`), decoding to [`crate::Applied`].

use crate::WallpaperEvent;
use crate::wire::SnapshotObject;
use serde::Deserialize;

/// The GraphQL `Applied` object: the confirming event plus the
/// post-application snapshot.
#[derive(Debug, Deserialize)]
pub(crate) struct AppliedObject {
    /// The confirming domain event.
    pub event: Option<WallpaperEvent>,
    /// The post-application snapshot.
    pub snapshot: SnapshotObject,
}
