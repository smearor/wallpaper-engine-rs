//! `DrivenStream` - a subscription stream whose connection actor
//! runs on the Tokio runtime instead of inside the consumer's
//! `poll_next`: `graphql-ws-client` otherwise only drives the socket
//! while the stream is polled, which would stall a subscription that
//! is not actively being consumed (and never send `subscribe` until
//! the first poll). Aborting the task on drop closes the socket.

use futures_util::Stream;
use futures_util::StreamExt;
use std::pin::Pin;
use std::task::Context;
use std::task::Poll;
use tokio::task::JoinHandle;

/// A `Stream` paired with the task that drives its connection -
/// aborting the task on drop closes the socket.
pub(crate) struct DrivenStream<S> {
    /// The decoded subscription items.
    inner: S,
    /// The spawned connection actor.
    actor_task: JoinHandle<()>,
}

impl<S> DrivenStream<S> {
    /// Wraps `stream` with its driving task.
    pub(crate) fn new(inner: S, actor_task: JoinHandle<()>) -> Self {
        Self { inner, actor_task }
    }
}

impl<S: Stream + Unpin> Stream for DrivenStream<S> {
    type Item = S::Item;

    /// Delegates to the inner stream - the actor is already driven.
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<S::Item>> {
        self.inner.poll_next_unpin(cx)
    }
}

impl<S> Drop for DrivenStream<S> {
    /// Aborts the connection actor, closing the socket.
    fn drop(&mut self) {
        self.actor_task.abort();
    }
}
