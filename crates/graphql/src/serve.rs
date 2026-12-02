use async_graphql::http::GraphiQLSource;
use async_graphql_axum::GraphQL;
use async_graphql_axum::GraphQLSubscription;
use axum::Router;
use axum::response::Html;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::routing::post_service;
use std::io;
use std::net::SocketAddr;
use std::thread;
use tokio::net::TcpListener;
use tokio::runtime::Builder;
use tracing::error;
use tracing::info;
use wallpaper_engine_runtime::WallpaperHandle;

use crate::schema::build_schema;

/// GraphiQL explorer on `/` (queries and subscriptions go to
/// `/graphql`).
async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/graphql").subscription_endpoint("/graphql").finish())
}

/// Serves the GraphQL API.
///
/// Routes: `GET /` serves GraphiQL, `POST /graphql` executes
/// queries and mutations, `GET /graphql` upgrades to WebSocket for
/// subscriptions.
pub async fn serve(addr: SocketAddr, handle: WallpaperHandle) -> io::Result<()> {
    let schema = build_schema(handle);
    let app = Router::new()
        .route("/", get(graphiql))
        .route("/graphql", post_service(GraphQL::new(schema.clone())).get_service(GraphQLSubscription::new(schema)));
    let listener = TcpListener::bind(addr).await?;
    info!(%addr, "wallpaper GraphQL API listening");
    axum::serve(listener, app).await
}

/// Spawns [`serve`] on a dedicated thread with its own Tokio
/// runtime, so the GraphQL server never shares the engine task's
/// executor.
///
/// The thread runs forever; the daemon's process lifetime bounds it.
pub fn spawn(addr: SocketAddr, handle: WallpaperHandle) {
    let spawned = thread::Builder::new().name("wallpaper-graphql".to_owned()).spawn(move || {
        let runtime = Builder::new_current_thread().enable_all().build();
        match runtime {
            Ok(runtime) => {
                if let Err(error) = runtime.block_on(serve(addr, handle)) {
                    error!(%error, %addr, "wallpaper GraphQL server stopped");
                }
            }
            Err(error) => error!(%error, "could not build GraphQL tokio runtime"),
        }
    });
    if let Err(error) = spawned {
        error!(%error, "could not spawn GraphQL server thread");
    }
}
