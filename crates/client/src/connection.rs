//! `TungsteniteConnection` - the `tokio-tungstenite` socket adapted
//! to `graphql-ws-client`'s [`Connection`] trait; frame and error
//! mapping live here.

use futures_util::FutureExt;
use futures_util::SinkExt;
use futures_util::StreamExt;
use graphql_ws_client::Connection;
use graphql_ws_client::Error;
use graphql_ws_client::Message;
use tokio::net::TcpStream;
use tokio_tungstenite::MaybeTlsStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;

use crate::ClientError;
use crate::Endpoint;

/// Maps an inbound tungstenite frame to the protocol [`Message`];
/// `Binary`/`Frame` frames carry no subscription payload and drop.
fn to_protocol(frame: tungstenite::Message) -> Option<Message> {
    match frame {
        tungstenite::Message::Text(text) => Some(Message::Text(text.to_string())),
        tungstenite::Message::Ping(_) => Some(Message::Ping),
        tungstenite::Message::Pong(_) => Some(Message::Pong),
        tungstenite::Message::Close(frame) => {
            let (code, reason) = frame.map(|f| (Some(u16::from(f.code)), Some(f.reason.to_string()))).unwrap_or_default();
            Some(Message::Close { code, reason })
        }
        _ => None,
    }
}

/// Maps an outbound protocol [`Message`] to a tungstenite frame.
fn into_frame(message: Message) -> tungstenite::Message {
    match message {
        Message::Text(text) => tungstenite::Message::Text(text.into()),
        Message::Ping => tungstenite::Message::Ping(Default::default()),
        Message::Pong => tungstenite::Message::Pong(Default::default()),
        Message::Close { code, reason } => tungstenite::Message::Close(code.map(|code| tungstenite::protocol::CloseFrame {
            code: code.into(),
            reason: reason.unwrap_or_default().into(),
        })),
    }
}

/// `tokio-tungstenite` socket adapted to `graphql-ws-client`'s
/// [`Connection`] trait - message and error mapping live here.
pub(crate) struct TungsteniteConnection {
    /// The connected `graphql-transport-ws` socket.
    socket: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl TungsteniteConnection {
    /// Opens the `graphql-transport-ws` socket to `endpoint`.
    pub(crate) async fn connect(endpoint: &Endpoint) -> Result<Self, ClientError> {
        let mut request = endpoint.ws_url().into_client_request()?;
        request
            .headers_mut()
            .insert("Sec-WebSocket-Protocol", HeaderValue::from_static("graphql-transport-ws"));
        let (socket, _) = connect_async(request).await?;
        Ok(Self { socket })
    }
}

impl Connection for TungsteniteConnection {
    /// Converts inbound tungstenite frames into
    /// `graphql-ws-client` [`Message`]s; transport errors terminate
    /// the stream.
    fn receive(&mut self) -> impl Future<Output = Option<Message>> + Send {
        self.socket.next().map(|item| item.and_then(Result::ok).map(to_protocol)).map(Option::flatten)
    }

    /// Converts outbound [`Message`]s into tungstenite frames.
    async fn send(&mut self, message: Message) -> Result<(), Error> {
        self.socket.send(into_frame(message)).await.map_err(|error| Error::Send(error.to_string()))
    }
}
