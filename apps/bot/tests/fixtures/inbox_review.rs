//! Synthetic route checks and a separate review using supplied reviewer evidence.
//! No message, command or module grant can supply reviewer authority.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    exercise, frame, json, plan, rows, scoped, CompiledRuntimeConfig, Excluded, InvalidScope,
    Subscribed, Unsupported,
};
use tjarvis_modules::inbox::{review_report, ReportMetadata, ReportTarget, ReviewEligibility};

const MODULE: &str = "confession-and-anonymous-inbox";
const REVIEWER: &str = "fixture-reviewer";
const A: ReportTarget<'static> = ReportTarget {
    guild_id: "a",
    submission_id: "submission",
    report_id: "report",
};
const B: ReportTarget<'static> = ReportTarget { guild_id: "b", ..A };

fn now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1)
}

fn decision(target: ReportTarget<'static>, authorized: bool) -> ReviewEligibility<'static> {
    ReviewEligibility {
        target,
        reviewer_user_id: REVIEWER,
        report_review_authorized: authorized,
        as_of: now(),
    }
}

#[derive(PartialEq, Eq)]
enum Observation {
    NoLookup,
    NoMatch,
    Matched,
}
use Observation::*;

// The selected plan supplies only the trusted guild. The private source is
// synthetic and the caller has already checked module availability.
#[track_caller]
fn check(
    active: &CompiledRuntimeConfig,
    reviewer: &str,
    target: ReportTarget<'static>,
    eligibility: &[ReviewEligibility<'_>],
    reports: &[ReportMetadata<'static>],
    expected: Observation,
) {
    assert!(active.enabled_modules.iter().any(|id| id == MODULE));
    let mut queried = false;
    let result = review_report(
        &active.guild_id,
        reviewer,
        target,
        eligibility,
        now(),
        |key| {
            assert!(key == target);
            queried = true;
            reports
        },
    );
    assert!(queried == (expected != NoLookup));
    assert!(result.is_some() == (expected == Matched));
    if let Some(hit) = result {
        assert!(hit.matches(target));
        assert!(!hit.matches(if target == A { B } else { A }));
    }
}

#[test]
fn message_routing_and_view_access_cannot_open_private_reports() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    for wire in ["MESSAGE_CREATE", "MESSAGE_UPDATE"] {
        let event = scoped(wire, "a");
        exercise(&active, MODULE, &event, "a", Subscribed);
        exercise(&locked, MODULE, &event, "a", Excluded);
    }
    for command in ["confess", "inbox"] {
        let interaction = frame(
            "INTERACTION_CREATE",
            json!({"guild_id":"a","id":"action","data":{"name":command}}),
        );
        exercise(&active, MODULE, &interaction, "a", Excluded);
    }
    for (wire, expected) in [
        ("MESSAGE_DELETE", Excluded),
        ("MESSAGE_REACTION_ADD", Excluded),
        ("MESSAGE_DELETE_BULK", Unsupported),
    ] {
        exercise(&active, MODULE, &scoped(wire, "a"), "a", expected);
    }
    let guildless = frame("MESSAGE_CREATE", json!({"id":"resource"}));
    exercise(&active, MODULE, &guildless, "a", InvalidScope);

    let report = ReportMetadata {
        target: A,
        as_of: now(),
    };
    let view_only = decision(A, false);
    check(&active, REVIEWER, A, &[], &[report], NoLookup);
    check(&active, REVIEWER, A, &[view_only], &[report], NoLookup);
}

#[test]
fn private_review_rechecks_the_same_reviewer_and_target_on_every_attempt() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let granted = decision(A, true);
    let revoked = decision(A, false);
    let stale = ReviewEligibility {
        as_of: UNIX_EPOCH,
        ..granted
    };
    let report = ReportMetadata {
        target: A,
        as_of: now(),
    };
    check(&a, REVIEWER, A, &[granted], &[report], Matched);
    for eligibility in [
        &[revoked][..],
        &[stale],
        &[granted, revoked],
        &[granted, granted],
    ] {
        check(&a, REVIEWER, A, eligibility, &[report], NoLookup);
    }
    check(&a, "other", A, &[granted], &[report], NoLookup);
    check(&b, REVIEWER, A, &[granted], &[report], NoLookup);
    check(&b, REVIEWER, B, &[granted], &[report], NoLookup);

    // Even identical opaque references in B require a fresh local decision and row.
    let local = decision(B, true);
    let current = ReportMetadata {
        target: B,
        as_of: now(),
    };
    let outdated = ReportMetadata {
        as_of: UNIX_EPOCH,
        ..current
    };
    for rows in [
        &[][..],
        &[outdated],
        &[report],
        &[current, report],
        &[current, current],
    ] {
        check(&b, REVIEWER, B, &[local], rows, NoMatch);
    }
    check(&b, REVIEWER, B, &[local], &[current], Matched);
}
