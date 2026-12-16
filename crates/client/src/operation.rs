//! `FieldOperation` - the [`GraphqlOperation`] for the serde decode
//! path: serializes the operation payload verbatim and decodes each
//! `next` frame's `data[field]` through serde.

use graphql_ws_client::graphql::GraphqlOperation;
use serde::Serialize;
use serde::Serializer;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::marker::PhantomData;

/// Serializes to the subscribe payload (`{query, variables,
/// operationName}`) and decodes each `next` frame's `data[field]`
/// through serde into `T`.
pub(crate) struct FieldOperation<T> {
    /// Serialized operation payload.
    payload: Value,
    /// Root field inside `data` carrying the `T`.
    field: &'static str,
    /// The decode target.
    marker: PhantomData<fn() -> T>,
}

impl<T> FieldOperation<T> {
    /// Wraps a serialized operation for field `field`.
    pub(crate) fn new(payload: Value, field: &'static str) -> Self {
        Self {
            payload,
            field,
            marker: PhantomData,
        }
    }
}

impl<T> Serialize for FieldOperation<T> {
    /// Emits the inner operation payload verbatim.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.payload.serialize(serializer)
    }
}

impl<T: DeserializeOwned> GraphqlOperation for FieldOperation<T> {
    type Response = T;
    type Error = serde_json::Error;

    /// `data` is the frame's `payload` - `{data: {field: value}}` -
    /// the field extracts through serde.
    fn decode(&self, data: Value) -> Result<Self::Response, Self::Error> {
        serde_json::from_value(data.get("data").and_then(|data| data.get(self.field)).cloned().unwrap_or(Value::Null))
    }
}
