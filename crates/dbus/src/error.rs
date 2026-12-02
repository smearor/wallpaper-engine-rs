//! [`fdo::Error`] conversion helpers - `From` impls can not be used
//! (`fdo::Error` and the domain error types are both foreign).

use zbus::fdo;

/// Maps a dispatch/validation failure to `org.freedesktop.DBus.Error.Failed`.
pub(crate) fn failed(error: impl std::fmt::Display) -> fdo::Error {
    fdo::Error::Failed(error.to_string())
}

/// Maps a malformed wire argument to
/// `org.freedesktop.DBus.Error.InvalidArgs`.
pub(crate) fn invalid_args(message: impl Into<String>) -> fdo::Error {
    fdo::Error::InvalidArgs(message.into())
}
