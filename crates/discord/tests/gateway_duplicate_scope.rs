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
            let Err(error) = result else {
                panic!("duplicate gateway field accepted");
            };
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

fn reject_repeated_resource(kind: &str, key: &str) {
    let escaped = key.replace('_', r"\u005f");
    let guild = r#""guild_id":"tenant-alpha""#;
    for members in [
        format!(r#""{key}":"resource-gamma","{key}":"tenant-beta",{guild}"#),
        format!(r#"{guild},"{key}":"resource-gamma","{key}":"resource-gamma""#),
        format!(r#""{escaped}":"resource-gamma",{guild},"{key}":null"#),
        format!(r#""{key}":null,{guild},"{escaped}":"resource-gamma""#),
        format!(r#"{guild},"{key}":null,"{key}":null"#),
        format!(r#""{key}":7423579,"{key}":{{"id":"resource-gamma"}},{guild}"#),
    ] {
        reject_duplicate(kind, &members);
    }
}

#[test]
fn repeated_channel_id_is_ambiguous_for_messages_and_voice() {
    for kind in ["MESSAGE_CREATE", "VOICE_STATE_UPDATE"] {
        reject_repeated_resource(kind, "channel_id");
    }
}

#[test]
fn repeated_user_id_is_ambiguous_for_voice_and_reactions() {
    for kind in ["VOICE_STATE_UPDATE", "MESSAGE_REACTION_ADD"] {
        reject_repeated_resource(kind, "user_id");
    }
}

#[test]
fn repeated_message_id_is_ambiguous_for_reactions() {
    reject_repeated_resource("MESSAGE_REACTION_ADD", "message_id");
}

#[test]
fn repeated_parent_id_is_ambiguous_for_threads() {
    for kind in ["THREAD_CREATE", "THREAD_UPDATE", "THREAD_DELETE"] {
        reject_repeated_resource(kind, "parent_id");
    }
}

#[test]
fn single_resource_keys_preserve_opaque_nested_objects() {
    for frame in [
        r#"{"op":0,"t":"MESSAGE_REACTION_ADD","d":{
            "channel_id":"channel","guild_id":"tenant-alpha",
            "user\u005fid":"user","message_id":"message",
            "opaque":{"user_id":"one","user_id":"two",
                      "message_id":"one","message_id":"two"},
            "items":[{"channel_id":"one","channel_id":"two"}]
        }}"#,
        r#"{"op":0,"t":"THREAD_CREATE","d":{
            "id":"thread","parent\u005fid":"parent","guild_id":"tenant-alpha",
            "opaque":{"parent_id":"one","parent_id":"two"}
        }}"#,
    ] {
        let expected: Value = serde_json::from_str(frame).unwrap();
        for result in parse_both(frame) {
            let event = NormalizedGatewayEvent::from_raw(result.unwrap()).unwrap();
            assert_eq!(event.guild_id.as_deref(), Some("tenant-alpha"));
            assert_eq!(event.payload, expected["d"]);
        }
    }
}

#[test]
fn normalized_voice_state_distinguishes_a_null_channel_from_an_absent_field() {
    for channel in [None, Some(Value::Null), Some(json!("channel"))] {
        let mut payload = json!({"guild_id":"tenant-alpha","user_id":"user"});
        if let Some(value) = &channel {
            payload["channel_id"] = value.clone();
        }
        let frame = json!({"op":0,"t":"VOICE_STATE_UPDATE","d":payload}).to_string();
        for result in parse_both(&frame) {
            let event = NormalizedGatewayEvent::from_raw(result.unwrap()).unwrap();
            assert_eq!(event.payload.get("channel_id"), channel.as_ref());
        }
    }
}

#[test]
fn repeated_voice_session_id_cannot_select_a_source_session() {
    reject_repeated_resource("VOICE_STATE_UPDATE", "session_id");
}

fn reject_archive_duplicates(members: &str) {
    // The payload can precede the wire name. Rejection belongs to decoding.
    for kind in [
        "THREAD_CREATE",
        "THREAD_UPDATE",
        "THREAD_DELETE",
        "MESSAGE_CREATE",
    ] {
        reject_duplicate(kind, members);
    }
}

#[test]
fn repeated_thread_metadata_cannot_replace_archive_state() {
    for members in [
        r#""thread_metadata":{"archived":false},"thread_metadata":{"archived":true}"#,
        r#""thread_metadata":{"archived":true},"guild_id":"tenant-alpha","thread\u005fmetadata":{"archived":false}"#,
        r#""\u0074hread_metadata":{"archived":true},"thread_metadata":{"archived":true}"#,
        r#""guild_id":"tenant-alpha","thread_metadata":null,"thread_metadata":{"archived":false}"#,
        r#""thread_metadata":{"archived":true},"thread_metadata":null,"guild_id":"tenant-alpha""#,
        r#""thread_metadata":null,"thread_metadata":null"#,
        r#""thread_metadata":7423579,"thread_metadata":["resource-gamma"]"#,
    ] {
        reject_archive_duplicates(members);
    }
}

#[test]
fn repeated_archived_cannot_select_thread_state() {
    for members in [
        r#""thread_metadata":{"archived":false,"archived":true}"#,
        r#""thread\u005fmetadata":{"archived":true,"extra":"resource-gamma","archiv\u0065d":false}"#,
        r#""thread_metadata":{"\u0061rchived":true,"archived":true},"guild_id":"tenant-alpha""#,
        r#""guild_id":"tenant-alpha","thread_metadata":{"archived":null,"archived":false}"#,
        r#""thread_metadata":{"archived":true,"archived":null}"#,
        r#""thread_metadata":{"archived":null,"archived":null}"#,
        r#""thread_metadata":{"archived":"resource-gamma","archived":7423579}"#,
        r#""thread_metadata":{"archived":{},"archived":[]}"#,
    ] {
        reject_archive_duplicates(members);
    }
}

#[test]
fn archive_duplicate_checks_are_limited_to_the_exact_payload_paths() {
    for frame in [
        r#"{"d":{
            "guild_id":"tenant-alpha","archived":true,"archived":false,
            "thread\u005fmetadata":{
                "archiv\u0065d":true,"extra":1,"extra":2,"id":"a","id":"b",
                "nested":{"archived":false,"archived":true},
                "items":[{"archived":true,"archived":false}]
            },
            "opaque":{"thread_metadata":null,"thread_metadata":{"archived":true,"archived":false}}
        },"s":17,"op":0,"t":"THREAD_UPDATE"}"#,
        r#"{"op":0,"t":"THREAD_CREATE","d":{"thread_metadata":[{"archived":true,"archived":false}]}}"#,
        r#"{"op":1,"d":[{"thread_metadata":{},"thread_metadata":{"archived":true,"archived":false}}]}"#,
    ] {
        let expected: Value = serde_json::from_str(frame).unwrap();
        for result in parse_both(frame) {
            let event = NormalizedGatewayEvent::from_raw(result.unwrap()).unwrap();
            assert_eq!(event.payload, expected["d"]);
        }
    }
}

#[test]
fn single_metadata_values_reach_the_consumer_without_coercion() {
    // The consumer decides whether a single value supplies a usable state.
    for value in [
        Value::Null,
        json!(false),
        json!("synthetic"),
        json!(-1),
        json!(u64::MAX),
        json!(1.25),
        json!([]),
        json!({}),
    ] {
        for metadata in [value.clone(), json!({"archived":value})] {
            let data = json!({"guild_id":"tenant-alpha","thread_metadata":metadata});
            let frame = json!({"op":0,"t":"THREAD_UPDATE","d":data}).to_string();
            for result in parse_both(&frame) {
                let event = NormalizedGatewayEvent::from_raw(result.unwrap()).unwrap();
                assert_eq!(event.payload, data);
            }
        }
    }
}

#[test]
fn repeated_content_cannot_mask_an_unavailable_body() {
    // Use only markers covered by reject_duplicate's error privacy checks.
    for members in [
        r#""content":"tenant-alpha","content":"tenant-alpha""#,
        r#""content":"tenant-alpha","content":"tenant-beta""#,
        r#""content":null,"content":"resource-gamma""#,
        r#""content":"resource-gamma","content":null"#,
        r#""content":null,"content":null"#,
        r#""content":"","guild_id":"tenant-alpha","con\u0074ent":"tenant-beta""#,
        r#""\u0063ontent":"tenant-beta","content":"""#,
        r#""content":7423579,"content":["resource-gamma"]"#,
    ] {
        for wire in ["MESSAGE_CREATE", "MESSAGE_UPDATE"] {
            reject_duplicate(wire, members);
        }
    }
    reject_duplicate(
        "SYNTHETIC_UNKNOWN",
        r#""conten\u0074":null,"content":"resource-gamma""#,
    );
    let control = r#"{"op":1,"d":{"content":"resource-gamma","content":null}}"#;
    for result in parse_both(control) {
        let Err(error) = result else {
            panic!("ambiguous control payload accepted");
        };
        let message = error.to_string();
        assert!(message.starts_with("duplicate gateway content field"));
        assert!(!message.contains("resource-gamma"));
    }
}

#[test]
fn content_checks_leave_nested_fields_and_arrays_opaque() {
    for frame in [
        r#"{"op":0,"t":"MESSAGE_CREATE","d":{
            "con\u0074ent":"tenant-alpha",
            "opaque":{"content":null,"content":"tenant-beta"},
            "items":[{"content":"resource-gamma","content":null}]
        }}"#,
        r#"{"d":{"content":[{"content":null,"content":false}]},"op":0,"t":"MESSAGE_UPDATE"}"#,
        r#"{"op":1,"d":[{"content":true,"content":null}]}"#,
    ] {
        let expected: Value = serde_json::from_str(frame).unwrap();
        for result in parse_both(frame) {
            let event = NormalizedGatewayEvent::from_raw(result.unwrap()).unwrap();
            assert!(event.payload == expected["d"]);
        }
    }
}

#[test]
fn absent_and_single_content_values_keep_their_original_shape() {
    for content in [
        None,
        Some(Value::Null),
        Some(json!("")),
        Some(json!("tenant-alpha")),
        Some(json!(false)),
        Some(json!(7423579)),
        Some(json!([])),
        Some(json!({})),
    ] {
        let mut data = json!({});
        if let Some(value) = &content {
            data["content"] = value.clone();
        }
        let frame = json!({"op":0,"t":"MESSAGE_CREATE","d":data}).to_string();
        for result in parse_both(&frame) {
            let event = NormalizedGatewayEvent::from_raw(result.unwrap()).unwrap();
            assert!(event.payload.get("content") == content.as_ref());
        }
    }
}

#[test]
fn repeated_actor_paths_cannot_replace_the_original_identity() {
    for kind in [
        "GUILD_MEMBER_ADD",
        "MESSAGE_CREATE",
        "INTERACTION_CREATE",
        "UNKNOWN_EVENT",
    ] {
        for members in [
            r#""user":{"id":"tenant-alpha"},"u\u0073er":null"#,
            r#""author":null,"\u0061uthor":{"id":"tenant-beta"}"#,
            r#""member":{"user":null},"memb\u0065r":{"user":{"id":"tenant-beta"}}"#,
            r#""member":{"user":{"id":"a"},"\u0075ser":{"id":"a"}}"#,
            r#""user":{"id":null,"i\u0064":"resource-gamma"}"#,
            r#""user":{"id":"a","id":"a"}"#,
            r#""author":{"\u0069d":"resource-gamma","id":7423579}"#,
            r#""member":{"user":{"id":"tenant-alpha","id":"tenant-beta"}}"#,
            r#""member":{"user":{"id":[],"i\u0064":{}}}"#,
        ] {
            reject_duplicate(kind, members);
        }
    }
}

#[test]
fn actor_identity_checks_are_limited_to_direct_consumed_paths() {
    for input in [
        r#"{"d":{
            "user":{"id":"alpha","tag":"first","tag":"last","extra":{"id":"a","id":"b"}},
            "author":{"id":"beta","user":{"id":1,"id":2}},
            "member":{"id":1,"id":2,"user":{"id":"gamma","details":[{"id":3,"id":4}]}},
            "unrelated":{"user":null,"user":{"id":1,"id":2}},
            "others":[{"member":null,"member":{"user":{"id":"a","id":"b"}}}]
        },"op":0,"t":"UNKNOWN_EVENT"}"#,
        r#"{"op":0,"t":"GUILD_MEMBER_ADD","d":{"user":[{"id":1,"id":2}],"member":false}}"#,
        r#"{"op":0,"t":"INTERACTION_CREATE","d":{"author":null,"member":{"user":"opaque"}}}"#,
        r#"{"op":1,"d":[{"user":null,"user":{"id":"a","id":"b"}}]}"#,
    ] {
        let expected: Value = serde_json::from_str(input).unwrap();
        for raw in parse_both(input) {
            let event = NormalizedGatewayEvent::from_raw(raw.unwrap()).unwrap();
            assert_eq!(event.payload, expected["d"]);
        }
    }
}

#[test]
fn actor_paths_are_checked_before_materialization_from_bytes_or_a_reader() {
    for input in [
        r#"{"op":0,"d":{"author":{"id":null,"id":"resource-gamma"}}}"#,
        r#"{"op":0,"d":{"user":{"id":"tenant-alpha"},"user":null}}"#,
        r#"{"op":0,"d":{"member":{"user":{"id":null,"id":"tenant-beta"}}}}"#,
    ] {
        let bytes = input.as_bytes();
        serde_json::from_slice::<Value>(bytes).unwrap();
        assert!(serde_json::from_slice::<RawGatewayEvent>(bytes).is_err());
        assert!(serde_json::from_reader::<_, RawGatewayEvent>(bytes).is_err());
    }
}

#[test]
fn repeated_message_sources_reject_an_ambiguous_interaction() {
    for kind in ["INTERACTION_CREATE", "MESSAGE_UPDATE", "UNKNOWN_EVENT"] {
        for members in [
            r#""message":null,"mess\u0061ge":{"id":"tenant-alpha"}"#,
            r#""message":{"id":"tenant-alpha"},"message":null"#,
            r#""message":{},"message":{}"#,
            r#""message":{"id":"tenant-alpha","i\u0064":"tenant-beta"}"#,
            r#""message":{"id":"resource-gamma","id":"resource-gamma"}"#,
            r#""message":{"\u0069d":null,"id":7423579}"#,
        ] {
            reject_duplicate(kind, members);
        }
    }
}

#[test]
fn message_sources_have_one_exact_path_and_do_not_coerce_ids() {
    for frame in [
        r#"{"op":0,"t":"INTERACTION_CREATE","d":{
            "message_id":"other","message":{"id":"source","detail":{"id":1,"id":2}},
            "nested":{"message":1,"message":2},
            "items":[{"message":{"id":null,"id":"opaque"}}]
        }}"#,
        r#"{"op":0,"d":{"message":null}}"#,
        r#"{"op":0,"d":{"message":{"id":false}}}"#,
        r#"{"op":0,"d":{"message":[{"id":"opaque","id":null}]}}"#,
        r#"{"op":1,"d":[{"message":{"id":1,"id":2}}]}"#,
    ] {
        let expected: Value = serde_json::from_str(frame).unwrap();
        for raw in parse_both(frame) {
            assert_eq!(raw.unwrap().d, expected["d"]);
        }
    }
}

#[test]
fn interaction_button_fields_reject_repeated_choices_on_the_wire() {
    for members in [
        r#""type":null,"t\u0079pe":3"#,
        r#""type":3,"type":null"#,
        r#""type":3,"type":3"#,
        r#""data":null,"d\u0061ta":{"component_type":2}"#,
        r#""data":{"custom_id":"resource-gamma"},"data":null"#,
        r#""data":{},"data":{}"#,
        r#""data":{"component_type":null,"component_\u0074ype":2}"#,
        r#""data":{"component_type":2,"component_type":7423579}"#,
        r#""data":{"component_type":2,"component_type":2}"#,
        r#""data":{"custom_id":null,"custom\u005fid":"tenant-alpha"}"#,
        r#""data":{"custom_id":"tenant-alpha","custom_id":"tenant-beta"}"#,
        r#""data":{"custom_id":"resource-gamma","custom_id":"resource-gamma"}"#,
    ] {
        for event in ["INTERACTION_CREATE", "UNKNOWN_EVENT"] {
            reject_duplicate(event, members);
        }
        let frame = format!(r#"{{"op":0,"d":{{{members}}}}}"#);
        let bytes = frame.as_bytes();
        serde_json::from_slice::<Value>(bytes).unwrap();
        assert!(serde_json::from_slice::<RawGatewayEvent>(bytes).is_err());
        assert!(serde_json::from_reader::<_, RawGatewayEvent>(bytes).is_err());
    }
}

#[test]
fn interaction_button_fields_only_guard_direct_paths_without_coercing_values() {
    for frame in [
        r#"{"op":0,"t":"INTERACTION_CREATE","d":{"type":3,
            "data":{"custom_id":"resource-gamma","component_type":2,"type":1}}}"#,
        r#"{"op":0,"d":{"type":null,"data":false}}"#,
        r#"{"op":0,"d":{"data":{"custom_id":null,"component_type":"2"}}}"#,
        r#"{"op":0,"d":{"data":[{"custom_id":1,"custom_id":2}]}}"#,
        r#"{"op":0,"d":{"custom_id":1,"custom_id":2,
            "extra":{"data":{},"data":false,"type":null,"type":3},
            "data":{"nested":{"component_type":null,"component_type":2},
                    "options":[{"custom_id":1,"custom_id":2}]}}}"#,
        r#"{"op":1,"d":[{"type":2,"type":3}]}"#,
    ] {
        let expected: Value = serde_json::from_str(frame).unwrap();
        for raw in parse_both(frame) {
            assert_eq!(raw.unwrap().d, expected["d"]);
        }
    }
}
