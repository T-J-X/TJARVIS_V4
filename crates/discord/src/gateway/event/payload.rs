use std::fmt;

use serde::de::{
    self, value::SeqAccessDeserializer, Deserialize, Deserializer, MapAccess, SeqAccess,
};
use serde_json::{Map, Value};

pub(super) fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<Value, D::Error> {
    input.deserialize_any(Payload)
}

struct Payload;

impl<'de> de::Visitor<'de> for Payload {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a gateway payload")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut fields: A) -> Result<Value, A::Error> {
        // A Value alone keeps only the last occurrence. Check decoded keys
        // before insertion while leaving nested resource objects untouched.
        let mut object = Map::new();
        while let Some(key) = fields.next_key::<String>()? {
            // A later null channel must never turn a conflicting voice update
            // into a departure. Compare decoded names before reading the value.
            if matches!(
                key.as_str(),
                "id" | "guild_id"
                    | "shard"
                    | "channel_id"
                    | "message_id"
                    | "parent_id"
                    | "user_id"
                    | "session_id"
            ) && object.contains_key(&key)
            {
                return Err(de::Error::custom("duplicate gateway payload identifier"));
            }
            object.insert(key, fields.next_value()?);
        }
        Ok(Value::Object(object))
    }

    // Session and control frames can carry any JSON value.
    fn visit_seq<A: SeqAccess<'de>>(self, items: A) -> Result<Value, A::Error> {
        Value::deserialize(SeqAccessDeserializer::new(items))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_string<E>(self, value: String) -> Result<Value, E> {
        Ok(value.into())
    }
}
