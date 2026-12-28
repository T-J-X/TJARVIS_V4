//! Synthetic route checks and a separate private aggregate preview. The
//! caller independently confirms access to each poll. No command handling,
//! vote ingestion, voter identities or Discord output.
use std::time::{Duration, UNIX_EPOCH};

use super::{
    exercise, frame, json, plan, rows, Cell, CompiledRuntimeConfig, Event, Excluded, InvalidScope,
    RawGatewayEvent, Subscribed, Unsupported,
};
use tjarvis_modules::utilities::{
    preview_poll, AnswerCount, Lead, PollAnswers, PollPreview, PollSnapshot, PollSummary,
};

const MODULE: &str = "utilities";

fn help(sequence: u64) -> Event {
    let raw = json!({
        "op":0, "t":"INTERACTION_CREATE", "s":sequence,
        "d":{"guild_id":"a","id":"same-interaction","data":{"name":"help"}}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

#[test]
fn replayed_help_and_poll_votes_cannot_use_the_message_subscription() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let first = help(17);
    let retry = help(18);
    assert_ne!(first.dedupe_key, retry.dedupe_key);
    assert!(a.event_routes["INTERACTION_CREATE"]
        .iter()
        .any(|id| id == MODULE));
    exercise(&a, MODULE, &first, "a", Excluded);
    exercise(&a, MODULE, &retry, "a", Excluded);
    exercise(&b, MODULE, &retry, "b", InvalidScope);

    let post = json!({"guild_id":"a","channel_id":"board","id":"poll"});
    exercise(
        &a,
        MODULE,
        &frame("MESSAGE_CREATE", post.clone()),
        "a",
        Subscribed,
    );
    for wire in ["MESSAGE_UPDATE", "MESSAGE_DELETE", "MESSAGE_REACTION_ADD"] {
        exercise(&a, MODULE, &frame(wire, post.clone()), "a", Excluded);
    }
    for wire in ["MESSAGE_POLL_VOTE_ADD", "MESSAGE_POLL_VOTE_REMOVE"] {
        assert!(a.event_routes[wire].iter().any(|id| id == MODULE));
        let event = frame(
            wire,
            json!({"guild_id":"a","channel_id":"board","message_id":"poll","answer_id":"x"}),
        );
        exercise(&a, MODULE, &event, "a", Unsupported);
    }
}

// This test-only caller checks the worker plan and a separately supplied
// visibility decision. The aggregate helper itself has no authority.
fn request<'a>(
    config: &CompiledRuntimeConfig,
    trusted: PollSnapshot<'_>,
    visibility: Option<(PollSnapshot<'_>, bool)>,
    poll: PollAnswers<'a>,
    counts: &[AnswerCount<'_>],
    calls: &Cell<usize>,
) -> Option<PollPreview<'a>> {
    let enabled = config
        .compiled_modules
        .iter()
        .any(|m| m.module_id == MODULE && m.enabled && !m.locked_by_entitlement);
    if config.guild_id != trusted.guild_id || !enabled || visibility != Some((trusted, true)) {
        return None;
    }
    calls.set(calls.get() + 1);
    preview_poll(trusted, poll, counts)
}

#[track_caller]
fn check_summary(summary: PollSummary, total: u64, expected: [(u64, &str, Option<Lead>); 2]) {
    assert_eq!(summary.total_selections, total);
    assert_eq!(summary.answers.len(), expected.len());
    for (answer, (count, share, lead)) in summary.answers.iter().zip(expected) {
        assert_eq!(answer.selections, count);
        assert_eq!(answer.share.unwrap().to_string(), share);
        assert_eq!(answer.lead, lead);
    }
}

#[test]
fn changing_guild_or_refreshing_answer_order_never_relabels_old_selections() {
    let a = PollSnapshot {
        guild_id: "a",
        channel_id: "board",
        message_id: "poll",
        as_of: UNIX_EPOCH,
    };
    let b = PollSnapshot { guild_id: "b", ..a };
    let poll = PollAnswers {
        snapshot: a,
        answer_ids: &["x", "y"],
    };
    let other = PollAnswers {
        snapshot: b,
        ..poll
    };
    let counts = [
        AnswerCount {
            snapshot: a,
            answer_id: "y",
            selections: 4,
        },
        AnswerCount {
            snapshot: a,
            answer_id: "x",
            selections: 0,
        },
    ];
    let foreign = counts.map(|row| AnswerCount { snapshot: b, ..row });
    let active = plan(rows("a", 1, "live", &["active"]));
    let calls = Cell::new(0);
    let original = request(&active, a, Some((a, true)), poll, &counts, &calls).unwrap();
    assert_eq!(calls.replace(0), 1);
    check_summary(
        original.summary_for(poll).unwrap(),
        4,
        [(0, "0.00%", None), (4, "100.00%", Some(Lead::Sole))],
    );
    assert_eq!(original.totals_for(poll).unwrap().selections, [0, 4]);
    assert!(original.totals_for(other).is_none());
    assert!(original.summary_for(other).is_none());
    assert!(preview_poll(a, other, &foreign).is_none());
    assert!(preview_poll(b, other, &[foreign[0], counts[1]]).is_none());
    assert!(preview_poll(b, other, &foreign).is_some());

    // Reordering alone invalidates the positional view. A later complete
    // read can replace it only with independently refreshed counts.
    let reordered = PollAnswers {
        answer_ids: &["y", "x"],
        ..poll
    };
    assert!(original.totals_for(reordered).is_none());
    assert!(original.summary_for(reordered).is_none());
    let now = PollSnapshot {
        as_of: UNIX_EPOCH + Duration::from_secs(1),
        ..a
    };
    let current = PollAnswers {
        snapshot: now,
        ..reordered
    };
    assert!(original
        .summary_for(PollAnswers {
            snapshot: now,
            ..poll
        })
        .is_none());
    let mut fresh = counts.map(|row| AnswerCount {
        snapshot: now,
        ..row
    });
    fresh[1].selections = 5;
    assert!(preview_poll(now, current, &[counts[0], fresh[1]]).is_none());
    let refresh = |config: &CompiledRuntimeConfig, visibility: Option<(PollSnapshot<'_>, bool)>| {
        request(config, now, visibility, current, &fresh, &calls)
    };
    let other_guild = PollSnapshot {
        guild_id: "b",
        ..now
    };
    for access in [
        None,
        Some((now, false)),
        Some((a, true)),
        Some((other_guild, true)),
    ] {
        assert!(refresh(&active, access).is_none());
    }
    for config in [
        plan(rows("a", 2, "live", &[])),
        plan(rows("b", 1, "live", &["active"])),
    ] {
        assert!(refresh(&config, Some((now, true))).is_none());
    }
    assert_eq!(calls.get(), 0);
    let updated = refresh(&active, Some((now, true))).unwrap();
    assert_eq!(calls.get(), 1);
    let totals = updated.totals_for(current).unwrap();
    assert_eq!(totals.selections, [4, 5]);
    assert_eq!(totals.total_selections, 9);
    assert_eq!(totals.leader_indices, [1]);
    check_summary(
        updated.summary_for(current).unwrap(),
        9,
        [(4, "≈44.44%", None), (5, "≈55.56%", Some(Lead::Sole))],
    );
    assert!(updated
        .summary_for(PollAnswers {
            snapshot: other_guild,
            ..current
        })
        .is_none());
    assert!(updated.totals_for(reordered).is_none());
    assert!(updated.summary_for(reordered).is_none());
}
