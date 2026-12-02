//! D-Bus wire helpers: seat/orientation tuples, enum spellings,
//! `a{sv}` dictionaries and the `serde_json::Value` bridge.
//!
//! Conventions follow memo: `Seat` rides as `(anchor, offset)` with
//! `NaN` for an unpinned offset; enum-ish arguments travel as
//! lowercase serde spellings (the model's `rename_all` is the single
//! source of truth); payloads with `Option` fields go as `a{sv}`
//! dicts.

use crate::error::invalid_args;
use serde::Serialize;
use serde::de::DeserializeOwned;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Rotation;
use smearor_commons_layout::Seat;
use smearor_commons_layout::TableAnchor;
use std::collections::HashMap;
use wallpaper_engine_model::SceneOrientation;
use zvariant::Type;
use zvariant::Value;

/// `a{sv}` dictionary - the wire shape for complex payloads (items,
/// playlists, scenes, snapshots, effect params).
pub(crate) type Dict = HashMap<String, Value<'static>>;

/// Serializes `seat` into its `(anchor, offset)` tuple; an unpinned
/// offset becomes `NaN`.
pub(crate) fn seat_tuple(seat: Seat) -> (String, f64) {
    (seat.anchor.to_string(), seat.offset.map(Fraction::as_f64).unwrap_or(f64::NAN))
}

/// Serializes an orientation: seat-bound content yields the seat
/// tuple, absolute angles yield `("", degrees)`.
pub(crate) fn orientation_tuple(orientation: SceneOrientation) -> (String, f64) {
    match orientation {
        SceneOrientation::Seat(seat) => seat_tuple(seat),
        SceneOrientation::Degrees(rotation) => (String::new(), rotation.degrees()),
    }
}

/// Parses `SetOrientation`'s `(anchor, value)` pair: an empty
/// `anchor` yields an absolute `value` degrees rotation, otherwise a
/// seat assignment (`NaN` = unpinned offset). `anchor` accepts every
/// `TableAnchor` spelling - table sides and corners.
pub(crate) fn orientation_from_tuple(anchor: &str, value: f64) -> Result<SceneOrientation, zbus::fdo::Error> {
    if anchor.is_empty() {
        return Ok(SceneOrientation::Degrees(Rotation::from_degrees(value)));
    }
    let anchor = anchor.parse::<TableAnchor>().map_err(|error| invalid_args(format!("table anchor: {error}")))?;
    let offset = if value.is_nan() { None } else { Some(Fraction::new(value).clamped()) };
    Ok(SceneOrientation::Seat(Seat { anchor, offset }))
}

/// The lowercase serde spelling of an enum-ish domain type.
pub(crate) fn name_of<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|json| json.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Parses an enum-ish domain type from its lowercase serde
/// spelling; unknown spellings become `InvalidArgs`.
pub(crate) fn parse_name<T: DeserializeOwned>(name: &str, what: &str) -> Result<T, zbus::fdo::Error> {
    serde_json::from_value(serde_json::Value::String(name.to_owned())).map_err(|error| invalid_args(format!("{what} '{name}': {error}")))
}

/// Converts a `zvariant::Value` (from an `a{sv}` argument) into
/// `serde_json::Value`; containers are walked recursively, variant
/// wrappers unwrapped, signatures/paths read as strings.
pub(crate) fn variant_to_json(value: &Value) -> Result<serde_json::Value, zbus::fdo::Error> {
    use serde_json::Value as Json;
    let json = match value {
        Value::U8(v) => Json::from(*v),
        Value::Bool(v) => Json::from(*v),
        Value::I16(v) => Json::from(*v),
        Value::U16(v) => Json::from(*v),
        Value::I32(v) => Json::from(*v),
        Value::U32(v) => Json::from(*v),
        Value::I64(v) => Json::from(*v),
        Value::U64(v) => Json::from(*v),
        Value::F64(v) => Json::from(*v),
        Value::Str(v) => Json::from(v.as_str()),
        Value::Signature(v) => Json::from(v.to_string()),
        Value::ObjectPath(v) => Json::from(v.as_str()),
        Value::Value(inner) => variant_to_json(inner)?,
        Value::Array(array) => {
            let mut items = Vec::new();
            for item in array.iter() {
                items.push(variant_to_json(item)?);
            }
            Json::Array(items)
        }
        Value::Dict(dict) => {
            let mut map = serde_json::Map::new();
            for entry in dict.iter() {
                let (key, value) = entry;
                let key = match key {
                    Value::Str(key) => key.to_string(),
                    other => return Err(invalid_args(format!("dict key must be a string, got {other:?}"))),
                };
                map.insert(key, variant_to_json(value)?);
            }
            Json::Object(map)
        }
        other => return Err(invalid_args(format!("unsupported dict value: {other:?}"))),
    };
    Ok(json)
}

/// Converts an `a{sv}` dictionary argument into `serde_json::Value`
/// (an object).
pub(crate) fn dict_to_json(dict: HashMap<String, Value<'_>>) -> Result<serde_json::Value, zbus::fdo::Error> {
    let mut map = serde_json::Map::new();
    for (key, value) in dict {
        map.insert(key, variant_to_json(&value)?);
    }
    Ok(serde_json::Value::Object(map))
}

/// Converts `serde_json::Value` into a `zvariant::Value` for output
/// dicts; JSON `null` becomes an empty string (D-Bus has no null -
/// consumers treat `""`/`NaN` as absent), objects become `a{sv}`.
pub(crate) fn json_to_variant(json: &serde_json::Value) -> Value<'static> {
    match json {
        serde_json::Value::Null => Value::new(String::new()),
        serde_json::Value::Bool(v) => Value::new(*v),
        serde_json::Value::Number(number) => {
            if let Some(v) = number.as_u64() {
                Value::new(v)
            } else if let Some(v) = number.as_i64() {
                Value::new(v)
            } else {
                Value::new(number.as_f64().unwrap_or(0.0))
            }
        }
        serde_json::Value::String(v) => Value::new(v.clone()),
        serde_json::Value::Array(items) => {
            let values: Vec<Value<'static>> = items.iter().map(json_to_variant).collect();
            Value::new(values)
        }
        serde_json::Value::Object(map) => {
            let mut dict = zvariant::Dict::new(str::SIGNATURE, Value::SIGNATURE);
            for (key, value) in map {
                // Adding can only fail on signature conflicts - all
                // keys are `s`, all values `v`.
                let _ = dict.add(key.clone(), json_to_variant(value));
            }
            Value::Dict(dict)
        }
    }
}

/// Serializes a domain object to JSON and then into an `a{sv}`
/// output dictionary.
pub(crate) fn dict_of<T: Serialize>(value: &T) -> Dict {
    let mut dict = Dict::new();
    if let Ok(serde_json::Value::Object(map)) = serde_json::to_value(value) {
        for (key, value) in map {
            dict.insert(key, json_to_variant(&value));
        }
    }
    dict
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_layout::TableSide;
    use wallpaper_engine_model::FitMode;
    use wallpaper_engine_model::PlaybackState;

    #[test]
    fn seat_tuple_roundtrip_seat_orientation() {
        let seat = Seat::center(TableSide::Left);
        let (anchor, offset) = seat_tuple(seat);
        assert_eq!(anchor, "left");
        assert_eq!(offset, 0.5);
        let orientation = orientation_from_tuple(&anchor, offset).expect("parses");
        assert!(matches!(orientation, SceneOrientation::Seat(s) if s == seat));
    }

    #[test]
    fn seat_tuple_nan_means_unpinned() {
        let (anchor, offset) = seat_tuple(Seat::new(TableSide::Top));
        assert_eq!(anchor, "top");
        assert!(offset.is_nan());
        let orientation = orientation_from_tuple(&anchor, offset).expect("parses");
        assert!(matches!(orientation, SceneOrientation::Seat(s) if s.offset.is_none()));
    }

    #[test]
    fn orientation_tuple_empty_side_is_degrees() {
        let (anchor, value) = orientation_tuple(SceneOrientation::Degrees(Rotation::ZERO));
        assert!(anchor.is_empty());
        assert_eq!(value, 0.0);
        let orientation = orientation_from_tuple("", 90.0).expect("parses");
        assert!(matches!(orientation, SceneOrientation::Degrees(rotation) if (rotation.degrees() - 90.0).abs() < 1e-9));
    }

    #[test]
    fn enum_names_roundtrip_via_serde() {
        assert_eq!(name_of(&PlaybackState::Playing), "playing");
        assert_eq!(name_of(&FitMode::Stretch), "stretch");
        assert_eq!(parse_name::<FitMode>("tile", "fit").unwrap(), FitMode::Tile);
        assert!(parse_name::<FitMode>("bogus", "fit").is_err());
    }

    #[test]
    fn dict_json_roundtrip() {
        let mut dict: HashMap<String, Value<'_>> = HashMap::new();
        dict.insert("speed".into(), Value::new(0.5));
        dict.insert("name".into(), Value::new("water"));
        dict.insert("depth".into(), Value::new(3u32));
        let json = dict_to_json(dict).expect("dict converts");
        assert_eq!(json["speed"], 0.5);
        assert_eq!(json["name"], "water");
        assert_eq!(json["depth"], 3);
    }

    #[test]
    fn nested_dict_roundtrip() {
        let mut inner: HashMap<String, Value<'_>> = HashMap::new();
        inner.insert("x".into(), Value::new(1.5));
        let inner_dict = zvariant::Dict::from(inner);
        let mut outer: HashMap<String, Value<'_>> = HashMap::new();
        outer.insert("inner".into(), Value::Dict(inner_dict));
        let json = dict_to_json(outer).expect("nested dict converts");
        assert_eq!(json["inner"]["x"], 1.5);
    }
}
