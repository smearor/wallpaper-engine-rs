//! `subscribe()` - connects, runs one `graphql-transport-ws`
//! subscription through `graphql-ws-client`, and returns a stream of
//! decoded `data[field]` values. The connection actor is spawned on
//! the current Tokio runtime ([`DrivenStream`]) so the socket is
//! driven independently of the consumer's polling.

use futures_util::Stream;
use futures_util::StreamExt;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::ClientError;
use crate::Endpoint;
use crate::connection::TungsteniteConnection;
use crate::driven_stream::DrivenStream;
use crate::operation::FieldOperation;

/// Connects and sends `payload` as a `subscribe` operation, then
/// yields decoded `data[field]` values until `complete`/`error` or
/// transport end.
///
/// Spawns the connection actor on the current Tokio runtime - must
/// be called from within one.
pub(crate) async fn subscribe<T: DeserializeOwned + 'static>(
    endpoint: &Endpoint,
    field: &'static str,
    payload: impl Serialize,
) -> Result<impl Stream<Item = Result<T, ClientError>> + 'static, ClientError> {
    let payload = serde_json::to_value(payload).map_err(ClientError::Decode)?;
    let connection = TungsteniteConnection::connect(endpoint).await?;
    // `Client::build` performs connection_init/ack; the returned
    // actor must run - joined into the stream by `ClientBuilder` it
    // would only be driven while the consumer polls, so it is spawned
    // here instead. `client` outlives the subscription by staying in
    // the task.
    let (client, actor) = graphql_ws_client::Client::build(connection).await?;
    let stream = client.subscribe(FieldOperation::<T>::new(payload, field)).await?;
    let actor_task = tokio::spawn(async move {
        actor.await;
        drop(client);
    });
    Ok(DrivenStream::new(stream.map(|item| item.map_err(ClientError::from)), actor_task))
}
