//! Availability probes for the ecosystem daemons the wallpaper
//! engine integrates with: the photo-book GraphQL endpoint and the
//! process-manager's session-bus name. Both checks are passive and
//! cheap - they answer "is the daemon reachable", nothing more.

use gio::prelude::*;
use glib::variant::ToVariant;

/// photo-book's GraphQL default port (its `--graphql-listen` default).
pub(crate) const PHOTO_BOOK_PORT: u16 = 7380;

/// The session-bus name `process-managerd` owns when it runs.
const PROCESS_MANAGER_BUS_NAME: &str = "io.smearor.ProcessManager";

/// Extracts `host:port` from an endpoint URL like
/// `http://127.0.0.1:7380/graphql`; unknown input passes through
/// unchanged so a bare `host:port` also works.
fn host_and_port(endpoint: &str) -> String {
    let without_scheme = endpoint.split("://").nth(1).unwrap_or(endpoint);
    without_scheme.split('/').next().unwrap_or(without_scheme).to_string()
}

/// Whether `process-managerd` currently owns its session-bus name.
/// The supervisor drives applications through exactly this name -
/// an absent owner means application wallpapers cannot start.
pub(crate) async fn process_manager_available() -> bool {
    let Ok(connection) = gio::bus_get_future(gio::BusType::Session).await else {
        return false;
    };
    let Ok(reply) = connection
        .call_future(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus",
            "NameHasOwner",
            Some(&(PROCESS_MANAGER_BUS_NAME,).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            2_000,
        )
        .await
    else {
        return false;
    };
    reply.get::<(bool,)>().map(|(has_owner,)| has_owner).unwrap_or(false)
}

/// Whether a TCP connection to the photo-book endpoint succeeds -
/// the GraphQL daemon accepts connections when it runs.
pub(crate) async fn photo_book_available(endpoint: &str) -> bool {
    let client = gio::SocketClient::new();
    client.set_timeout(2);
    client.connect_to_host_future(&host_and_port(endpoint), PHOTO_BOOK_PORT).await.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_and_port_strips_scheme_and_path() {
        assert_eq!(host_and_port("http://127.0.0.1:7380/graphql"), "127.0.0.1:7380");
        assert_eq!(host_and_port("https://desk.local:9999/graphql"), "desk.local:9999");
        assert_eq!(host_and_port("127.0.0.1:7380"), "127.0.0.1:7380");
        assert_eq!(host_and_port("[::1]:7380/graphql"), "[::1]:7380");
    }
}
