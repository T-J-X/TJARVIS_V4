//! Synthetic frames only. Count deferred lookups separately from JSON decoding.
use serde_json::json;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_bot::moderation::{
    literal::{preview_literal, LiteralAccess, LiteralPreview, LiteralRule},
    ContentEvidence,
};
use tjarvis_discord::gateway::{event::RawGatewayEvent, NormalizedGatewayEvent};
use tjarvis_modules::moderation::content_check::{ContentContext, ContentRule};

const CONTEXT: ContentContext<'static> = ContentContext {
    trusted_guild_id: "guild-A",
    trusted_rule_id: "rule-A",
    module_enabled: true,
    message_content_intent: Some(true),
};
const FILTER: LiteralRule<'static> = LiteralRule {
    rule: ContentRule {
        guild_id: "guild-A",
        rule_id: "rule-A",
        enabled: true,
    },
    as_of: UNIX_EPOCH,
    literal: "Blue kite",
};
const ACCESS: LiteralAccess<'static> = LiteralAccess {
    guild_id: "guild-A",
    module_id: "moderation-and-auto-mod",
    rule_id: "rule-A",
    literal: "Blue kite",
    channel_id: "channel-A",
    message_id: "message-A",
    as_of: UNIX_EPOCH,
    entitled: true,
    preview_authorized: true,
    exempt: Some(false),
};
const READ: ContentEvidence<'static> = ContentEvidence {
    guild_id: "guild-A",
    rule_id: "rule-A",
    channel_id: "channel-A",
    message_id: "message-A",
    as_of: UNIX_EPOCH,
    read_authorized: true,
    content_complete: true,
};

fn frame(wire: &str, text: &str) -> NormalizedGatewayEvent {
    let raw = json!({
        "op": 0,
        "t": wire,
        "d": {
            "id": "message-A", "guild_id": "guild-A", "channel_id": "channel-A",
            "content": text, "referenced_message": {"content": "Blue kite"},
            "entitled": true, "preview_authorized": true, "exempt": false
        }
    });
    let event = RawGatewayEvent::from_json_str(&raw.to_string()).unwrap();
    NormalizedGatewayEvent::from_raw(event).unwrap()
}

#[track_caller]
fn blocked(
    context: ContentContext<'_>,
    event: &NormalizedGatewayEvent,
    now: SystemTime,
    rules: &[LiteralRule<'_>],
    access: &[LiteralAccess<'_>],
    evidence: &[ContentEvidence<'_>],
) {
    let result = preview_literal(context, event, now, rules, access, evidence, || {
        panic!("unexpected content lookup")
    });
    assert_eq!(result, LiteralPreview::Denied);
}

#[track_caller]
fn inspect(
    event: &NormalizedGatewayEvent,
    now: SystemTime,
    rule: LiteralRule<'_>,
    access: LiteralAccess<'_>,
    read: ContentEvidence<'_>,
) -> LiteralPreview {
    let mut reads = 0;
    let result = preview_literal(CONTEXT, event, now, &[rule], &[access], &[read], || {
        reads += 1;
    });
    assert_eq!(reads, 1);
    result
}

#[test]
fn only_the_direct_body_is_compared_literally_and_results_contain_no_text() {
    use LiteralPreview::{Matched, NoMatch};
    for (literal, text, expected) in [
        ("Blue kite", "A Blue kite flies", Matched),
        ("Blue kite", "A blue kite flies", NoMatch),
        ("Blue kite", "Blue  kite", NoMatch),
        (" Blue kite ", "Blue kite", NoMatch),
        ("Blue [kite].", "Blue k!", NoMatch),
        ("Blue [kite].", "A Blue [kite].", Matched),
        ("Café", "Cafe\u{301}", NoMatch),
    ] {
        let rule = LiteralRule { literal, ..FILTER };
        let access = LiteralAccess { literal, ..ACCESS };
        let result = inspect(
            &frame("MESSAGE_CREATE", text),
            UNIX_EPOCH,
            rule,
            access,
            READ,
        );
        assert_eq!(result, expected);
        assert!(matches!(
            format!("{result:?}").as_str(),
            "Matched" | "NoMatch"
        ));
    }
}

#[test]
fn unavailable_or_empty_text_is_never_a_checked_negative() {
    let mut event = frame("MESSAGE_CREATE", "");
    for value in [json!(""), json!(null), json!(42)] {
        event.payload["content"] = value;
        assert_eq!(
            inspect(&event, UNIX_EPOCH, FILTER, ACCESS, READ),
            LiteralPreview::Denied
        );
    }
    event.payload.as_object_mut().unwrap().remove("content");
    assert_eq!(
        inspect(&event, UNIX_EPOCH, FILTER, ACCESS, READ),
        LiteralPreview::Denied
    );
}

#[test]
fn spoofed_frame_claims_never_replace_current_unambiguous_access_or_exemption_checks() {
    let event = frame("MESSAGE_CREATE", FILTER.literal);
    let deny = |access: &[LiteralAccess<'_>]| {
        blocked(CONTEXT, &event, UNIX_EPOCH, &[FILTER], access, &[READ]);
    };
    deny(&[]);
    deny(&[ACCESS, ACCESS]);
    for invalid in [
        LiteralAccess {
            entitled: false,
            ..ACCESS
        },
        LiteralAccess {
            preview_authorized: false,
            ..ACCESS
        },
        LiteralAccess {
            exempt: None,
            ..ACCESS
        },
        LiteralAccess {
            exempt: Some(true),
            ..ACCESS
        },
        LiteralAccess {
            guild_id: "guild-a",
            ..ACCESS
        },
        LiteralAccess {
            module_id: "other",
            ..ACCESS
        },
        LiteralAccess {
            rule_id: "rule-a",
            ..ACCESS
        },
        LiteralAccess {
            literal: "blue kite",
            ..ACCESS
        },
        LiteralAccess {
            channel_id: "channel-a",
            ..ACCESS
        },
        LiteralAccess {
            message_id: "message-a",
            ..ACCESS
        },
    ] {
        deny(&[invalid]);
        deny(&[invalid, ACCESS]);
        deny(&[ACCESS, invalid]);
    }
}

#[test]
fn the_current_enabled_rule_and_all_content_checks_precede_direct_access() {
    let event = frame("MESSAGE_CREATE", FILTER.literal);
    let deny = |context, rules: &[LiteralRule<'_>], evidence: &[ContentEvidence<'_>]| {
        blocked(context, &event, UNIX_EPOCH, rules, &[ACCESS], evidence);
    };
    deny(CONTEXT, &[], &[READ]);
    deny(CONTEXT, &[FILTER, FILTER], &[READ]);
    for rule in [
        ContentRule {
            enabled: false,
            ..FILTER.rule
        },
        ContentRule {
            guild_id: "guild-a",
            ..FILTER.rule
        },
        ContentRule {
            rule_id: "rule-a",
            ..FILTER.rule
        },
    ] {
        deny(CONTEXT, &[LiteralRule { rule, ..FILTER }], &[READ]);
    }
    for literal in ["", " \t"] {
        blocked(
            CONTEXT,
            &event,
            UNIX_EPOCH,
            &[LiteralRule { literal, ..FILTER }],
            &[LiteralAccess { literal, ..ACCESS }],
            &[READ],
        );
    }
    deny(
        ContentContext {
            module_enabled: false,
            ..CONTEXT
        },
        &[FILTER],
        &[READ],
    );
    for message_content_intent in [None, Some(false)] {
        deny(
            ContentContext {
                message_content_intent,
                ..CONTEXT
            },
            &[FILTER],
            &[READ],
        );
    }
    deny(CONTEXT, &[FILTER], &[]);
    deny(CONTEXT, &[FILTER], &[READ, READ]);
    for check in [
        ContentEvidence {
            read_authorized: false,
            ..READ
        },
        ContentEvidence {
            content_complete: false,
            ..READ
        },
    ] {
        deny(CONTEXT, &[FILTER], &[check]);
        deny(CONTEXT, &[FILTER], &[READ, check]);
    }
}

#[test]
fn only_the_original_create_wire_with_matching_direct_identifiers_is_eligible() {
    let deny = |event: &NormalizedGatewayEvent| {
        blocked(CONTEXT, event, UNIX_EPOCH, &[FILTER], &[ACCESS], &[READ]);
    };
    for wire in ["MESSAGE_UPDATE", "GUILD_MEMBER_UPDATE", "message_create"] {
        deny(&frame(wire, FILTER.literal));
    }
    let mut event = frame("MESSAGE_CREATE", FILTER.literal);
    for key in ["id", "guild_id", "channel_id"] {
        let mut other = event.clone();
        other.payload[key] = json!("foreign");
        deny(&other);
    }
    event.source_op = 1;
    deny(&event);
}

#[test]
fn refreshing_one_source_cannot_reuse_old_decisions_or_a_changed_condition() {
    let event = frame("MESSAGE_CREATE", FILTER.literal);
    let as_of = UNIX_EPOCH + Duration::from_secs(1);
    let filter = LiteralRule { as_of, ..FILTER };
    let access = LiteralAccess { as_of, ..ACCESS };
    let read = ContentEvidence { as_of, ..READ };
    let changed = LiteralRule {
        literal: "Red kite",
        ..filter
    };
    for (candidate, decision, evidence) in [
        (FILTER, access, read),
        (filter, ACCESS, read),
        (filter, access, READ),
        (changed, access, read),
    ] {
        blocked(
            CONTEXT,
            &event,
            as_of,
            &[candidate],
            &[decision],
            &[evidence],
        );
    }
    assert_eq!(
        inspect(&event, as_of, filter, access, read),
        LiteralPreview::Matched
    );
    let refreshed = LiteralAccess {
        literal: changed.literal,
        ..access
    };
    assert_eq!(
        inspect(&event, as_of, changed, refreshed, read),
        LiteralPreview::NoMatch
    );
}
