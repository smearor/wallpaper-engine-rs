//! The daemon GraphQL endpoint as a NewType.

use std::fmt::Display;
use std::fmt::Formatter;

/// The daemon's GraphQL endpoint URL (e.g. `http://host:port/graphql`).
///
/// `ws://`/`wss://` for subscriptions is derived from it; `https://`
/// endpoints get the TLS transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint(String);

impl Endpoint {
    /// Fallback endpoint when no explicit value is given - matches
    /// the daemon's `--graphql-listen` default (`0.0.0.0:7180`).
    pub const DEFAULT: &'static str = "http://127.0.0.1:7180/graphql";

    /// Wraps an endpoint URL - no validation beyond non-emptiness; the
    /// transport surfaces connectivity errors at call time.
    pub fn new(url: impl Into<String>) -> Self {
        Self(url.into())
    }

    /// The endpoint URL.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The WebSocket transport URL derived from the endpoint -
    /// `http(s)://` becomes `ws(s)://` for subscription connections.
    pub fn ws_url(&self) -> String {
        self.0.replacen("http://", "ws://", 1).replacen("https://", "wss://", 1)
    }
}

impl Default for Endpoint {
    /// The loopback default - see [`Endpoint::DEFAULT`].
    fn default() -> Self {
        Self::new(Self::DEFAULT)
    }
}

impl Display for Endpoint {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for Endpoint {
    fn from(url: &str) -> Self {
        Self::new(url)
    }
}

impl From<String> for Endpoint {
    fn from(url: String) -> Self {
        Self::new(url)
    }
}
