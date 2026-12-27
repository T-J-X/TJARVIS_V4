use serde_json::{json, Value};
use tjarvis_discord::gateway::event::{NormalizedGatewayEvent as Event, RawGatewayEvent as Raw};

fn frame(name: &str, shard: Option<[u32; 2]>, d: Value) -> Raw {
    Raw {
        op: 0,
        event_type: Some(name.into()),
        sequence: Some(42),
        shard,
        d,
    }
}

fn wire(raw: &Raw) -> Value {
    let mut value = json!({"op":raw.op, "t":raw.event_type, "s":raw.sequence, "d":raw.d});
    if let Some(pair) = raw.shard {
        value["shard"] = json!(pair);
    }
    value
}

fn decode(value: &Value) -> Result<Event, String> {
    let raw = Raw::from_json_str(&value.to_string()).map_err(|error| error.to_string())?;
    Event::from_raw(raw)
}

#[track_caller]
fn reject(raw: Raw) {
    assert!(decode(&wire(&raw)).is_err(), "accepted wire metadata");
    assert!(
        Event::from_raw(raw).is_err(),
        "accepted directly constructed metadata"
    );
}

#[track_caller]
fn accept(raw: Raw, source: Option<u32>, guild: Option<&str>, key: &str) {
    for event in [
        decode(&wire(&raw)).unwrap(),
        Event::from_raw(raw.clone()).unwrap(),
    ] {
        assert_eq!(event.source_shard, source);
        assert_eq!(event.source_op, raw.op);
        assert_eq!(Some(event.event_type.as_str()), raw.event_type.as_deref());
        assert_eq!(event.sequence, raw.sequence);
        assert_eq!(event.payload, raw.d);
        assert_eq!(event.guild_id.as_deref(), guild);
        assert_eq!(event.dedupe_key, key);
    }
}

#[test]
fn ready_can_take_either_source_or_both_without_selecting_a_guild() {
    for pair in [[0, 2], [0, 1], [3, 4], [u32::MAX - 1, u32::MAX]] {
        let payload = json!({"guilds":[{"id":"only"}],"guild_id":"ignored","shard":pair});
        for mut raw in [
            frame("READY", Some(pair), json!({})),
            frame("READY", None, payload.clone()),
            frame("READY", Some(pair), payload),
        ] {
            accept(raw.clone(), Some(pair[0]), None, "READY:noguild:42");
            raw.op = 10; // The existing synthetic bot READY fixture uses this opcode.
            accept(raw, Some(pair[0]), None, "READY:noguild:42");
        }
    }
}

#[test]
fn ready_rejects_disagreement_in_either_id_or_count() {
    for other in [[0, 2], [1, 3], [2, 3]] {
        reject(frame("READY", Some([1, 2]), json!({"shard":other})));
        reject(frame("READY", Some(other), json!({"shard":[1,2]})));
    }
}

#[test]
fn an_invalid_pair_cannot_be_masked_by_a_valid_source() {
    for bad in [[0, 0], [1, 0], [1, 1], [9, 2], [u32::MAX, u32::MAX]] {
        reject(frame("GUILD_UPDATE", Some(bad), json!({"id":"a"})));
        reject(frame("READY", Some(bad), json!({})));
        reject(frame("READY", Some(bad), json!({"shard":[0,2]})));
        reject(frame("READY", None, json!({"shard":bad})));
        reject(frame("READY", Some([0, 2]), json!({"shard":bad})));
    }
}

#[test]
fn present_ready_shard_must_be_exactly_two_unsigned_32_bit_integers() {
    for bad in [
        json!(null),
        json!(false),
        json!(1),
        json!("[0,2]"),
        json!({"id":0,"count":2}),
        json!([]),
        json!([0]),
        json!([0, 2, 3]),
        json!([-1, 2]),
        json!([0, -1]),
        json!([1.0, 2]),
        json!([0, 2.5]),
        json!(["0", 2]),
        json!([0, "2"]),
        json!([false, 2]),
        json!([0, null]),
        json!([0, 4_294_967_296_u64]),
        json!([4_294_967_296_u64, 2]),
    ] {
        for envelope in [None, Some([0, 2])] {
            reject(frame("READY", envelope, json!({"shard":bad})));
        }
        // The optional envelope field already treats JSON null as absent.
        if !bad.is_null() {
            let envelope = json!({"op":0,"t":"READY","shard":bad,"d":{"shard":[0,2]}});
            assert!(decode(&envelope).is_err());
        }
    }
}

#[test]
fn missing_metadata_stays_absent_even_for_non_object_payloads() {
    for payload in [
        json!({}),
        json!({"guilds":[{"id":"a","shard":[1,2]}]}),
        json!(null),
        json!(false),
        json!(7),
        json!("opaque"),
        json!([0, 2]),
    ] {
        accept(
            frame("READY", None, payload.clone()),
            None,
            None,
            "READY:noguild:42",
        );
        accept(
            frame("MESSAGE_CREATE", None, payload),
            None,
            None,
            "MESSAGE_CREATE:noguild:42",
        );
    }
}

#[test]
fn non_ready_payload_shards_are_opaque_and_never_affect_tenant_or_key() {
    for nested in [json!([0, 2]), json!([7, 0]), json!(null), json!("opaque")] {
        for envelope in [None, Some([1, 2])] {
            let source = envelope.map(|pair| pair[0]);
            let payload = json!({"id":"resource","guild_id":"tenant","shard":nested});
            accept(
                frame("CHANNEL_UPDATE", envelope, payload),
                source,
                Some("tenant"),
                "CHANNEL_UPDATE:tenant:42",
            );
            let mut message = frame(
                "MESSAGE_CREATE",
                envelope,
                json!({"id":"resource","shard":nested}),
            );
            message.sequence = None;
            accept(message, source, None, "MESSAGE_CREATE:noguild:0");
            accept(
                frame(
                    "GUILD_UPDATE",
                    envelope,
                    json!({"id":"tenant","shard":nested}),
                ),
                source,
                Some("tenant"),
                "GUILD_UPDATE:tenant:42",
            );
        }
    }
}

#[test]
fn a_null_optional_envelope_still_allows_ready_payload_metadata() {
    for (payload, source) in [(json!({}), None), (json!({"shard":[1,2]}), Some(1))] {
        let ready = json!({"op":0,"t":"READY","shard":null,"d":payload});
        let event = decode(&ready).unwrap();
        assert_eq!(event.source_shard, source);
        assert_eq!(event.guild_id, None);
        assert_eq!(event.payload, payload);
    }
}
