use std::fmt;

use serde::de::{
    self, value::SeqAccessDeserializer, Deserialize, DeserializeSeed, Deserializer, MapAccess,
    SeqAccess,
};
use serde_json::{Map, Value};

pub(super) fn deserialize<'de, D: Deserializer<'de>>(input: D) -> Result<Value, D::Error> {
    input.deserialize_any(Payload::Root)
}

enum Payload {
    Root,
    Member,
    Identity,
    InteractionData,
    ThreadMetadata,
}

impl<'de> DeserializeSeed<'de> for Payload {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, input: D) -> Result<Value, D::Error> {
        input.deserialize_any(self)
    }
}

impl<'de> de::Visitor<'de> for Payload {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a gateway payload")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut fields: A) -> Result<Value, A::Error> {
        // A Value alone keeps only the last occurrence. Inspect just the
        // decoded keys used by consumers, at the level where they matter.
        let mut object = Map::new();
        while let Some(key) = fields.next_key::<String>()? {
            let value = match (&self, key.as_str()) {
                (Payload::Root, "content") if object.contains_key(&key) => {
                    return Err(de::Error::custom("duplicate gateway content field"));
                }
                (Payload::Root, "member") => {
                    if object.contains_key(&key) {
                        return Err(de::Error::custom("duplicate gateway member"));
                    }
                    fields.next_value_seed(Payload::Member)?
                }
                (Payload::Root, "user" | "author" | "message") | (Payload::Member, "user") => {
                    if object.contains_key(&key) {
                        return Err(de::Error::custom("duplicate gateway identity"));
                    }
                    fields.next_value_seed(Payload::Identity)?
                }
                (Payload::Identity, "id") if object.contains_key(&key) => {
                    return Err(de::Error::custom("duplicate gateway identity field"));
                }
                (Payload::Root, "data") => {
                    if object.contains_key(&key) {
                        return Err(de::Error::custom("duplicate gateway interaction data"));
                    }
                    fields.next_value_seed(Payload::InteractionData)?
                }
                (Payload::Root, "type")
                | (Payload::InteractionData, "custom_id" | "component_type")
                    if object.contains_key(&key) =>
                {
                    return Err(de::Error::custom("duplicate gateway interaction field"));
                }
                (Payload::Root, "thread_metadata") => {
                    if object.contains_key(&key) {
                        return Err(de::Error::custom("duplicate thread metadata"));
                    }
                    fields.next_value_seed(Payload::ThreadMetadata)?
                }
                (Payload::ThreadMetadata, "archived") if object.contains_key(&key) => {
                    return Err(de::Error::custom("duplicate thread archive state"));
                }
                (
                    Payload::Root,
                    "id" | "guild_id" | "shard" | "channel_id" | "message_id" | "parent_id"
                    | "user_id" | "session_id",
                ) if object.contains_key(&key) => {
                    return Err(de::Error::custom("duplicate gateway payload identifier"));
                }
                _ => fields.next_value()?,
            };
            object.insert(key, value);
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
