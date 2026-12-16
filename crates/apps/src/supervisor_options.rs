//! `SupervisorOptions` - the tunables of `ApplicationSupervisor`.

use photo_book_client::Endpoint;

/// Configuration for [`crate::ApplicationSupervisor`].
#[derive(Debug, Clone, Default)]
pub struct SupervisorOptions {
    /// The photo-book daemon's GraphQL endpoint. A spawned
    /// instance binds its `host:port` part; `Default` is the
    /// photo-book loopback endpoint (`http://127.0.0.1:7380/graphql`).
    pub photo_book_endpoint: Endpoint,
}

impl SupervisorOptions {
    /// The `host:port` the spawned `photo-bookd` binds via
    /// `--graphql-listen` - derived from the endpoint URL
    /// (`scheme://host:port/path`).
    pub(crate) fn photo_book_listen(&self) -> String {
        let url = self.photo_book_endpoint.as_str();
        let authority = url.split("://").nth(1).unwrap_or(url);
        authority.split('/').next().unwrap_or(authority).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listen_strips_scheme_and_path() {
        let options = SupervisorOptions {
            photo_book_endpoint: Endpoint::new("http://127.0.0.1:7380/graphql"),
        };
        assert_eq!(options.photo_book_listen(), "127.0.0.1:7380");
    }
}
