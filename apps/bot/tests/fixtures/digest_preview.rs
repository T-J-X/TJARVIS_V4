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
    attempt_id: "preview-a",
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
        attempt_id: "retry-a",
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
            attempt_id: match at.purpose {
                Purpose::Preview => "preview-b",
                Purpose::Retry => "retry-b",
            },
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

#[test]
fn replaying_membership_cannot_carry_consent_between_retries_at_the_same_instant() {
    let config = plan(rows("a", 1, "live", &["active"]));
    let join = frame(
        "GUILD_MEMBER_ADD",
        json!({"guild_id":"a","user":{"id":"s-1"}}),
    );
    let first = Evaluation {
        attempt_id: "retry-1",
        purpose: Purpose::Retry,
        as_of: UNIX_EPOCH + Duration::from_secs(1),
        ..PREVIEW
    };
    let next = Evaluation {
        attempt_id: "retry-2",
        ..first
    };
    let one = item("a", "i-1", "c-1", "s-1");
    let two = item("a", "i-2", "c-2", "s-2");
    let old = checks(one, first);
    exercise(&config, MODULE, &join, "a", Subscribed);
    project(first, &[candidate(one, &old), candidate(two, &[])], &[one]);

    // The same routed frame supplies neither an attempt ID nor permission to project.
    exercise(&config, MODULE, &join, "a", Subscribed);
    let current = checks(one, next);
    let independent = checks(two, next);
    let only_second = |rows: &[Evidence<'_>]| {
        project(
            next,
            &[candidate(one, rows), candidate(two, &independent)],
            &[two],
        );
    };
    only_second(&old);
    for (index, prior) in old.into_iter().enumerate() {
        let mut mixed = current;
        mixed[index] = prior;
        only_second(&mixed);
        let mut denied = current;
        denied[index].allowed = false;
        only_second(&denied);
    }

    let mut stale = current;
    stale[0].evaluation.as_of = UNIX_EPOCH;
    only_second(&stale);
    let mut wrong_subject = current;
    wrong_subject[0].highlight.subject = two.subject;
    only_second(&wrong_subject);
    let mut wrong_item = current;
    wrong_item[1].highlight.item = two.item;
    only_second(&wrong_item);
    let mut wrong_source = current;
    wrong_source[1].highlight.source = two.source;
    only_second(&wrong_source);
    let mut wrong_audience = current;
    wrong_audience[2].evaluation.audience_id = "other-audience";
    only_second(&wrong_audience);
    // Mixing stale and current copies of one item leaves that item ambiguous.
    project(
        next,
        &[
            candidate(one, &old),
            candidate(one, &current),
            candidate(two, &independent),
        ],
        &[two],
    );
    project(
        next,
        &[candidate(one, &current), candidate(two, &independent)],
        &[one, two],
    );
}
