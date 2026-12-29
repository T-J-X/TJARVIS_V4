//! Synthetic MESSAGE_CREATE routing for a private count comparison.
//! The independent source counts include this exact frame and one earlier row.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, DispatchContext, DispatchResult,
    Dispatcher, Event,
};
use std::{
    cmp::Ordering,
    time::{Duration, UNIX_EPOCH},
};
use tjarvis_bot::moderation::{preview_mention_window, ContentEvidence};
use tjarvis_modules::moderation::{
    content_check::{ContentContext, ContentRule},
    mentions::{MentionAccess, MentionObservation, MentionRule, MentionSnapshot, MentionWindow},
};

const MODULE: &str = "moderation-and-auto-mod";
const WINDOW: MentionWindow<'static> = MentionWindow {
    guild_id: "guild-a",
    channel_id: "room",
    actor_user_id: "sender",
    rule_id: "review",
    threshold: 5,
    window_seconds: 9,
    as_of: UNIX_EPOCH,
};
const CONTENT: ContentContext<'static> = ContentContext {
    trusted_guild_id: WINDOW.guild_id,
    trusted_rule_id: WINDOW.rule_id,
    module_enabled: true,
    message_content_intent: Some(true),
};
const READ: ContentEvidence<'static> = ContentEvidence {
    guild_id: WINDOW.guild_id,
    rule_id: WINDOW.rule_id,
    channel_id: WINDOW.channel_id,
    message_id: "trigger",
    as_of: UNIX_EPOCH,
    read_authorized: true,
    content_complete: true,
};
const RULE: MentionRule<'static> = MentionRule {
    rule: ContentRule {
        guild_id: WINDOW.guild_id,
        rule_id: WINDOW.rule_id,
        enabled: true,
    },
    condition_type: "excessive_mentions",
    threshold: WINDOW.threshold,
    window_seconds: WINDOW.window_seconds,
    as_of: UNIX_EPOCH,
};
const APPROVAL: MentionAccess<'static> = MentionAccess {
    window: WINDOW,
    module_id: MODULE,
    module_enabled: true,
    entitled: true,
    preview_authorized: true,
    read_authorized: true,
    exempt: Some(false),
};

fn create() -> Event {
    frame(
        "MESSAGE_CREATE",
        json!({
            "id": "trigger", "channel_id": "room", "guild_id": "guild-a",
            "author": {"id": "sender"}, "referenced_message": {"author": {"id": "sender"}},
            "entitled": true, "read_authorized": true, "exempt": false,
            "threshold": 1, "verified_count": 5000
        }),
    )
}

#[test]
fn the_worker_route_and_message_scope_precede_the_private_read() {
    struct Probe {
        access: MentionAccess<'static>,
        reads: Cell<u32>,
        matches: Cell<bool>,
    }

    impl Dispatcher for Probe {
        fn module_id(&self) -> &'static str {
            MODULE
        }
        fn required_capabilities(&self) -> &[Capability] {
            &[]
        }
        fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
            let trigger = MentionObservation {
                window: WINDOW,
                message_id: "trigger",
                created_at: UNIX_EPOCH,
                verified_count: Some(2),
                exempt: Some(false),
            };
            let rows = [
                trigger,
                MentionObservation {
                    message_id: "earlier",
                    created_at: UNIX_EPOCH - Duration::from_secs(2),
                    verified_count: Some(3),
                    ..trigger
                },
            ];
            let snapshot = [MentionSnapshot {
                window: WINDOW,
                authenticated: true,
                current_and_complete: true,
                rows: &rows,
            }];
            let result = preview_mention_window(
                ContentContext {
                    trusted_guild_id: context.guild_id.as_deref().unwrap(),
                    ..CONTENT
                },
                event,
                WINDOW,
                &[RULE],
                &[self.access],
                &[READ],
                |query| {
                    assert!(query == WINDOW);
                    self.reads.set(self.reads.get() + 1);
                    &snapshot
                },
            );
            if let Some(counts) = result {
                assert_eq!(
                    (counts.observed, counts.inside, counts.at_review),
                    (5, 3, 2)
                );
                assert_eq!(counts.observed_vs_threshold, Ordering::Equal);
                self.matches.set(true);
            }
            DispatchResult::Ignored
        }
    }

    let event = create();
    let context = DispatchContext {
        guild_id: Some(WINDOW.guild_id.into()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let mut inputs = rows(WINDOW.guild_id, 5, "live", &["active"]);
    let config = plan(inputs.clone());
    let check = |config, access, allowed| {
        let probe = Probe {
            access,
            reads: Cell::new(0),
            matches: Cell::new(false),
        };
        assert!(matches!(
            dispatch_compiled(config, &probe, &event, &context),
            DispatchResult::Ignored
        ));
        assert_eq!(probe.matches.get(), allowed);
        assert_eq!(probe.reads.get(), u32::from(allowed));
    };
    check(&config, APPROVAL, true);
    for revoked in [
        MentionAccess {
            exempt: None,
            ..APPROVAL
        },
        MentionAccess {
            exempt: Some(true),
            ..APPROVAL
        },
        MentionAccess {
            entitled: false,
            ..APPROVAL
        },
        MentionAccess {
            preview_authorized: false,
            ..APPROVAL
        },
    ] {
        check(&config, revoked, false);
    }
    inputs.current_runtime_config_version = Some(6);
    inputs
        .entitlements
        .retain(|grant| grant.module_id != MODULE);
    let revoked = plan(inputs);
    assert!(revoked.version > config.version && !revoked.event_routes["MESSAGE_CREATE"].is_empty());
    check(&revoked, APPROVAL, false);
}

#[test]
fn mismatched_fields_cannot_redirect_the_lookup_or_replace_the_trigger() {
    fn blocked(event: &Event, context: ContentContext<'_>, evidence: &[ContentEvidence<'_>]) {
        assert!(preview_mention_window(
            context,
            event,
            WINDOW,
            &[RULE],
            &[APPROVAL],
            evidence,
            |_| panic!("unexpected lookup")
        )
        .is_none());
    }
    for bad in ["a,b", "x*", "<@123>", "@everyone"] {
        let mut event = create();
        event.payload["id"] = json!(bad);
        blocked(
            &event,
            CONTENT,
            &[ContentEvidence {
                message_id: bad,
                ..READ
            }],
        );
    }
    for field in ["channel_id", "guild_id", "id", "author"] {
        let mut event = create();
        event.payload[field] = json!("different");
        blocked(&event, CONTENT, &[READ]);
    }
    let mut event = create();
    event.payload["author"]["id"] = json!("other");
    blocked(&event, CONTENT, &[READ]);
    let mut event = create();
    event.event_type = super::Kind::from_raw(Some("MESSAGE_UPDATE"));
    blocked(&event, CONTENT, &[READ]);
    let event = create();
    blocked(&event, CONTENT, &[]);
    blocked(&event, CONTENT, &[READ, READ]);
    blocked(
        &event,
        CONTENT,
        &[ContentEvidence {
            content_complete: false,
            ..READ
        }],
    );
    blocked(
        &event,
        CONTENT,
        &[ContentEvidence {
            read_authorized: false,
            ..READ
        }],
    );
    blocked(
        &event,
        CONTENT,
        &[ContentEvidence {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..READ
        }],
    );
    blocked(
        &event,
        ContentContext {
            module_enabled: false,
            ..CONTENT
        },
        &[READ],
    );
    for intent in [None, Some(false)] {
        blocked(
            &event,
            ContentContext {
                message_content_intent: intent,
                ..CONTENT
            },
            &[READ],
        );
    }
    let missing = [MentionSnapshot {
        window: WINDOW,
        authenticated: true,
        current_and_complete: true,
        rows: &[],
    }];
    assert!(preview_mention_window(
        CONTENT,
        &event,
        WINDOW,
        &[RULE],
        &[APPROVAL],
        &[READ],
        |_| &missing
    )
    .is_none());
}
