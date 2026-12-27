use serde_json::{json, Value};
use tjarvis_discord::gateway::{event::RawGatewayEvent, NormalizedGatewayEvent};

fn parse_both(input: &str) -> [serde_json::Result<RawGatewayEvent>; 2] {
    [
        RawGatewayEvent::from_json_str(input),
        serde_json::from_str(input),
    ]
}

// Construct the duplicate members as wire text. A Value would already have
// discarded the earlier occurrence before the gateway parser sees it.
fn reject_duplicate(kind: &str, members: &str) {
    for frame in [
        format!(r#"{{"op":0,"t":"{kind}","d":{{{members}}}}}"#),
        format!(r#"{{"d":{{{members}}},"t":"{kind}","op":0}}"#),
    ] {
        // A syntax error in a fixture must not count as a successful rejection.
        serde_json::from_str::<Value>(&frame).unwrap();
        for result in parse_both(&frame) {
            let error = result.expect_err("duplicate payload identity accepted");
            let message = error.to_string();
            for marker in ["tenant-alpha", "tenant-beta", "resource-gamma", "7423579"] {
                assert!(!message.contains(marker), "error included a payload value");
            }
        }
    }
}

#[test]
fn repeated_guild_scope_is_rejected_in_either_order() {
    for kind in [
        "MESSAGE_CREATE",
        "INTERACTION_CREATE",
        "CHANNEL_UPDATE",
        "GUILD_UPDATE",
    ] {
        for members in [
            r#""guild_id":"tenant-alpha","guild_id":"tenant-beta""#,
            r#""guild_id":"tenant-beta","guild_id":"tenant-alpha""#,
            r#""guild_id":"tenant-alpha","guild_id":"tenant-alpha""#,
            r#""guild_id":"tenant-alpha","id":"resource-gamma","guild\u005fid":"tenant-beta""#,
            r#""\u0067uild_id":"tenant-beta","guild_id":"tenant-alpha""#,
        ] {
            reject_duplicate(kind, members);
        }
    }
}

#[test]
fn repeated_payload_id_is_ambiguous_even_when_guild_id_is_present() {
    for kind in [
        "GUILD_CREATE",
        "GUILD_UPDATE",
        "GUILD_DELETE",
        "MESSAGE_CREATE",
    ] {
        for members in [
            r#""id":"tenant-alpha","id":"tenant-beta""#,
            r#""id":"tenant-beta","id":"tenant-alpha""#,
            r#""id":"tenant-alpha","id":"tenant-alpha""#,
            r#""id":"tenant-beta","guild_id":"tenant-alpha","\u0069d":"tenant-alpha""#,
            r#""i\u0064":"tenant-alpha","id":"resource-gamma","guild_id":"tenant-beta""#,
        ] {
            reject_duplicate(kind, members);
        }
    }
}

#[test]
fn a_second_shard_pair_cannot_hide_the_first() {
    for members in [
        r#""shard":[1,2],"shard":[0,2]"#,
        r#""shard":null,"sh\u0061rd":[0,1]"#,
        r#""shard":[0,1],"shard":[0,1]"#,
    ] {
        reject_duplicate("READY", members);
    }
    for result in parse_both(r#"{"op":0,"t":"READY","shard":[0,2],"shard":[1,2],"d":{}}"#) {
        assert!(result.is_err());
    }
}

#[test]
fn duplicate_detection_does_not_depend_on_value_type() {
    for (kind, key) in [("GUILD_CREATE", "id"), ("MESSAGE_CREATE", "guild_id")] {
        for value in [
            "null",
            "false",
            "7423579",
            "[]",
            r#"{"id":"resource-gamma"}"#,
        ] {
            reject_duplicate(kind, &format!(r#""{key}":{value},"{key}":"tenant-alpha""#));
            reject_duplicate(kind, &format!(r#""{key}":"tenant-alpha","{key}":{value}"#));
        }
    }
}

#[test]
fn single_resource_and_guild_ids_remain_distinct_and_nested_fields_are_opaque() {
    let frame = r#"{
        "d":{
            "id":"resource-gamma","guild\u005fid":"tenant-alpha",
            "nested":{"id":"nested","guild_id":"tenant-beta","guild_id":"nested"},
            "items":[{"id":"one"},{"id":"two"}],
            "note":"\"guild_id\":\"tenant-beta\""
        },
        "op":0,"t":"MESSAGE_CREATE","s":17,"shard":[1,2]
    }"#;
    let expected: Value = serde_json::from_str(frame).unwrap();
    for result in parse_both(frame) {
        let event = NormalizedGatewayEvent::from_raw(result.unwrap()).unwrap();
        assert_eq!(event.payload, expected["d"]);
        assert_eq!(event.guild_id.as_deref(), Some("tenant-alpha"));
        assert_eq!(event.source_shard, Some(1));
        assert_eq!(event.sequence, Some(17));
        assert_eq!(event.dedupe_key, "MESSAGE_CREATE:tenant-alpha:17");
    }
}

#[test]
fn separate_lifecycle_fields_preserve_existing_normalization_precedence() {
    for payload in [
        json!({"id":"tenant-alpha"}),
        json!({"guild_id":"tenant-alpha"}),
        json!({"id":"tenant-alpha","guild_id":"tenant-alpha"}),
        // Cross-field disagreement is rejected at dispatch, not at decoding.
        json!({"id":"tenant-alpha","guild_id":"tenant-beta"}),
    ] {
        let frame = json!({"op":0,"t":"GUILD_UPDATE","d":payload}).to_string();
        for result in parse_both(&frame) {
            let event = NormalizedGatewayEvent::from_raw(result.unwrap()).unwrap();
            assert_eq!(event.guild_id.as_deref(), Some("tenant-alpha"));
            assert_eq!(event.payload, payload);
        }
    }
}

#[test]
fn ready_and_control_payloads_keep_their_shape_without_acquiring_guild_scope() {
    for frame in [
        r#"{"op":0,"t":"READY","d":{"guilds":[{"id":"tenant-alpha"},{"id":"tenant-beta"}]}}"#,
        r#"{"op":10,"d":{"heartbeat_interval":45000}}"#,
        r#"{"op":11,"d":null}"#,
        r#"{"op":9,"d":false}"#,
        r#"{"op":1,"d":17}"#,
        r#"{"op":1,"d":18446744073709551615}"#,
        r#"{"op":1,"d":-1}"#,
        r#"{"op":1,"d":1.25}"#,
        r#"{"op":1,"d":"synthetic"}"#,
        r#"{"op":1,"d":[null,{"id":"resource-gamma"},[true]]}"#,
    ] {
        let expected: Value = serde_json::from_str(frame).unwrap();
        for result in parse_both(frame) {
            let raw = result.unwrap();
            assert_eq!(expected["op"], raw.op);
            assert_eq!(expected["t"].as_str(), raw.event_type.as_deref());
            assert_eq!(raw.d, expected["d"]);
            let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
            assert!(event.guild_id.is_none());
        }
    }
}
