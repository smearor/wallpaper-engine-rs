//! The GraphQL schema: query, mutation and subscription roots plus
//! the mutation input payloads.

pub mod input;
mod mutation;
mod query;
mod subscription;

use async_graphql::Schema;
use wallpaper_engine_runtime::WallpaperHandle;

pub use mutation::MutationRoot;
pub use query::QueryRoot;
pub use subscription::SubscriptionRoot;

/// The executable wallpaper-engine schema.
pub type WallpaperSchema = Schema<QueryRoot, MutationRoot, SubscriptionRoot>;

/// Builds the schema, injecting `handle` as the shared runtime
/// facade every root resolves against.
pub fn build_schema(handle: WallpaperHandle) -> WallpaperSchema {
    Schema::build(QueryRoot, MutationRoot, SubscriptionRoot).data(handle).finish()
}
