//! `Applied` - the result of a confirmed mutation: the domain event
//! that fired plus the post-application snapshot.

use crate::ClientError;
use crate::Snapshot;
use crate::WallpaperEvent;
use crate::wire::AppliedObject;

/// The result of a confirmed mutation: the domain event that fired
/// (`None` for a no-op command that applied without emitting) plus
/// the snapshot published for the same application.
#[derive(Debug)]
pub struct Applied {
    /// The confirming domain event - `None` when the command applied
    /// without emitting.
    pub event: Option<WallpaperEvent>,
    /// The post-application snapshot.
    pub snapshot: Snapshot,
}

impl TryFrom<AppliedObject> for Applied {
    type Error = ClientError;

    fn try_from(object: AppliedObject) -> Result<Self, Self::Error> {
        Ok(Applied {
            event: object.event,
            snapshot: Snapshot::try_from(object.snapshot)?,
        })
    }
}
