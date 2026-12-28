//! Preserve repeated names in the raw plan until the typed decoder sees them.
use super::{
    dispatch_compiled, json, Cell, CompiledRuntimeConfig, DispatchContext, DispatchResult, Inputs,
    NormalizedGatewayEvent, PlanOnly, RawGatewayEvent, Recorder, RuntimeConfigCompilerService,
    TRANSLATIONS,
};

const GUILD: &str = "guild-a";

fn worker_json() -> String {
    let inputs = Inputs {
        version: 1,
        grants_for_a: &["active"],
    };
    RuntimeConfigCompilerService::new(inputs, PlanOnly)
        .plan(GUILD)
        .unwrap()
        .compiled_config
}

fn deliver(text: &str, handler: &Recorder) -> serde_json::Result<DispatchResult> {
    let config: CompiledRuntimeConfig = serde_json::from_str(text)?;
    let frame = json!({"op":0,"t":"MESSAGE_CREATE","s":7,"d":{"guild_id":GUILD}});
    let raw = RawGatewayEvent::from_json_str(&frame.to_string()).unwrap();
    let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
    let context = DispatchContext {
        guild_id: Some(GUILD.into()),
        event_sequence: event.sequence,
        shard_id: event.source_shard,
        capabilities: vec![],
    };
    Ok(dispatch_compiled(&config, handler, &event, &context))
}

#[test]
fn distinct_keys_and_matching_flags_in_separate_maps_remain_valid() {
    let text = worker_json();
    // Each enabled module repeats its own keys in the aggregate map.
    for id in ["utilities", TRANSLATIONS] {
        let handler = Recorder(id, Cell::new(0));
        assert!(matches!(
            deliver(&text, &handler),
            Ok(DispatchResult::Dispatched)
        ));
        assert_eq!(handler.1.get(), 1);
    }
}

#[test]
fn repeated_decoded_names_in_any_compiled_map_stop_before_dispatch() {
    let text = worker_json();
    for (key, end_marker, denied, map_count) in [
        ("MESSAGE_CREATE", "]", "[]", 1),
        ("utilities.route:MESSAGE_CREATE", "true", "false", 2),
    ] {
        let field = format!(r#""{key}":"#);
        // One receiver map and two separately scoped flag maps, in either field order.
        let occurrences: Vec<_> = text.match_indices(&field).collect();
        assert_eq!(occurrences.len(), map_count);
        for (start, _) in occurrences {
            let end = start + text[start..].find(end_marker).unwrap() + end_marker.len();
            let allowed = &text[start..end];
            let blocked = format!("{field}{denied}");
            for name in [key.to_owned(), key.replacen('M', r#"\u004d"#, 1)] {
                let repeated = allowed.replacen(key, &name, 1);
                for pair in [
                    format!("{blocked},{repeated}"),
                    format!("{repeated},{blocked}"),
                    format!("{allowed},{repeated}"),
                ] {
                    let mut raw = text.clone();
                    raw.replace_range(start..end, &pair);
                    let handler = Recorder("utilities", Cell::new(0));
                    let error = deliver(&raw, &handler).unwrap_err();
                    // A broken JSON edit must not masquerade as a rejected duplicate.
                    assert!(error.is_data(), "map at {start}: {error}");
                    assert_eq!(handler.1.get(), 0);
                    assert!(!error.to_string().contains(key));
                }
            }
        }
    }
}
