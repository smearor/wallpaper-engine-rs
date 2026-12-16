//! `wallpaper-engine-config` - the standalone GTK4 configuration
//! app for the wallpaper engine daemon (WALLPAPER_ENGINE.md
//! Phase 7). Pure remote client over `wallpaper-engine-client`:
//! no `runtime`/`engine`/`gtk`-crate imports.

mod app;
mod cli;
mod client_state;
mod daemons;
mod error;
mod i18n;
mod labels;
mod views;
mod widgets;

use clap::Parser;
use cli::Args;
use wallpaper_engine_client::Endpoint;

fn main() -> miette::Result<()> {
    tracing_subscriber::fmt::init();
    let args = Args::parse();
    app::run_app(Endpoint::new(args.endpoint), args.photo_book_endpoint)
}
