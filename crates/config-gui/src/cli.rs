//! Command line arguments for `wallpaper-engine-config`.

use clap::Parser;
use wallpaper_engine_client::Endpoint;

/// Command line arguments for `wallpaper-engine-config`.
#[derive(Debug, Parser)]
#[command(name = "wallpaper-engine-config", about = "Smearor wallpaper engine configuration", version)]
pub struct Args {
    /// GraphQL endpoint of the wallpaperd daemon
    /// (e.g. `http://127.0.0.1:7180/graphql`). Defaults to the
    /// daemon's `--graphql-listen` default address.
    #[arg(long, default_value = Endpoint::DEFAULT)]
    pub endpoint: String,
    /// GraphQL endpoint of the photo-book daemon - probed for the
    /// availability indicator. Defaults to photo-book's
    /// `--graphql-listen` default address.
    #[arg(long, default_value = "http://127.0.0.1:7380/graphql")]
    pub photo_book_endpoint: String,
}
