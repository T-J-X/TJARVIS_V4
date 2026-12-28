//! Synthetic routing and private projection are independent. The projector
//! accepts opaque metadata only. No names, body, link or delivery is needed.
use std::time::{Duration, UNIX_EPOCH};

use super::{
    exercise, frame, json, plan, rows, scoped, Excluded, InvalidScope, Subscribed, Unsupported,
};
use tjarvis_modules::spotlight::{
    eligible_indices, Candidate, Check, Evaluation, Evidence, Highlight, Purpose, ScopedId,
};

const MODULE: &str = "member-spotlight-and-server-digest";
const PREVIEW: Evaluation<'static> = Evaluation {
    guild_id: "a",
    audience_id: "audience",
    purpose: Purpose::Preview,
    as_of: UNIX_EPOCH,
};

fn item(
    guild_id: &'static str,
    id: &'static str,
    source: &'static str,
    subject: &'static str,
) -> Highlight<'static> {
    Highlight {
        item: ScopedId { guild_id, id },
        source: ScopedId {
            guild_id,
            id: source,
        },
        subject: ScopedId {
            guild_id,
            id: subject,
        },
    }
}

fn checks(
    highlight: Highlight<'static>,
    evaluation: Evaluation<'static>,
) -> [Evidence<'static>; 3] {
    [
        Check::SubjectConsent,
        Check::SourceVisibility,
        Check::AudienceVisibility,
    ]
    .map(|check| Evidence {
        highlight,
        evaluation,
        check,
        allowed: true,
    })
}

fn candidate<'a>(highlight: Highlight<'a>, evidence: &'a [Evidence<'a>]) -> Candidate<'a> {
    Candidate {
        highlight,
        evidence,
    }
}

#[track_caller]
fn project(at: Evaluation<'_>, batch: &[Candidate<'_>], allowed: &[Highlight<'_>]) {
    let mut expected = allowed.iter();
    let mut projector = |highlight: Highlight<'_>| {
        assert!(expected.next().copied() == Some(highlight));
    };
    for index in eligible_indices(at, batch) {
        projector(batch[index].highlight);
    }
    assert!(expected.next().is_none());
}

#[test]
fn membership_routes_supply_no_consent_and_scheduled_events_do_not_trigger_a_digest() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows("a", 2, "disabled", &["active"]));
    let foreign = plan(rows("b", 1, "live", &["active"]));
    let highlight = item("a", "local", "source", "subject");
    let visibility = checks(highlight, PREVIEW);
    for wire in ["GUILD_MEMBER_ADD", "GUILD_MEMBER_REMOVE"] {
        let event = frame(wire, json!({"guild_id":"a","user":{"id":"subject"}}));
        exercise(&active, MODULE, &event, "a", Subscribed);
        exercise(&locked, MODULE, &event, "a", Excluded);
        exercise(&disabled, MODULE, &event, "a", Excluded);
        exercise(&foreign, MODULE, &event, "b", InvalidScope);
    }
    // Neither event fills a missing consent decision.
    project(PREVIEW, &[candidate(highlight, &visibility[1..])], &[]);
    for wire in [
        "GUILD_MEMBER_UPDATE",
        "MESSAGE_CREATE",
        "MESSAGE_REACTION_ADD",
        "INTERACTION_CREATE",
        "GUILD_SCHEDULED_EVENT_CREATE",
        "GUILD_SCHEDULED_EVENT_UPDATE",
    ] {
        exercise(&active, MODULE, &scoped(wire, "a"), "a", Excluded);
    }
    exercise(
        &active,
        MODULE,
        &scoped("TIMER_TICK", "a"),
        "a",
        Unsupported,
    );
}

#[test]
fn retry_rechecks_subject_source_and_audience_before_projection() {
    let retry = Evaluation {
        purpose: Purpose::Retry,
        as_of: UNIX_EPOCH + Duration::from_secs(1),
        ..PREVIEW
    };
    let retained = item("a", "one", "open", "first");
    let revoked = item("a", "two", "open", "second");
    let opted_out = item("a", "three", "open", "third");
    let hidden = item("a", "four", "restricted", "fourth");
    let mixed = item("a", "five", "open", "fifth");
    let foreign = item("b", "one", "open", "first");
    let withdrawn = item("a", "six", "open", "sixth");
    let restricted = item("a", "seven", "open", "seventh");
    let swapped = Highlight {
        item: ScopedId {
            guild_id: "b",
            id: "eight",
        },
        ..retained
    };
    // Each required decision changes independently on retry.
    for (at, still_allowed) in [(PREVIEW, true), (retry, false)] {
        let other = Evaluation {
            guild_id: "b",
            ..at
        };
        let current = checks(retained, at);
        let mut audience = checks(revoked, at);
        audience[2].allowed = still_allowed;
        let mut updated = checks(withdrawn, at);
        updated[0].allowed = still_allowed;
        let mut consent = checks(opted_out, at);
        consent[0].allowed = false;
        let mut visibility = checks(hidden, at);
        visibility[1].allowed = false;
        let mut mismatched = checks(mixed, at);
        mismatched[0].highlight.subject = retained.subject;
        let remote = checks(foreign, other);
        let mut unavailable = checks(restricted, at);
        unavailable[1].allowed = still_allowed;
        let wrong_item = checks(swapped, at);
        project(at, &[candidate(swapped, &wrong_item)], &[]);
        let batch = [
            candidate(opted_out, &consent),
            candidate(revoked, &audience),
            candidate(hidden, &visibility),
            candidate(mixed, &mismatched),
            candidate(foreign, &remote),
            candidate(retained, &current),
            candidate(withdrawn, &updated),
            candidate(restricted, &unavailable),
        ];
        if at.purpose == Purpose::Preview {
            project(at, &batch, &[revoked, retained, withdrawn, restricted]);
            project(retry, &batch, &[]);
        } else {
            project(at, &batch, &[retained]);
        }
        project(other, &batch, &[foreign]);
    }
}
