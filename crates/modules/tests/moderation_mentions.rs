//! Synthetic count observations only. No message bodies or recipient IDs.
use std::{
    cmp::Ordering::{Equal, Greater, Less},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tjarvis_modules::moderation::{
    content_check::ContentRule,
    mentions::{
        compare_mentions, MentionAccess, MentionComparison, MentionObservation, MentionRule,
        MentionSnapshot, MentionWindow,
    },
};

const TICK: Duration = Duration::from_micros(1);
const SPAN: Duration = Duration::from_secs(13);
const WINDOW: MentionWindow<'static> = MentionWindow {
    guild_id: "guild-A",
    channel_id: "channel-A",
    actor_user_id: "actor-A",
    rule_id: "rule-A",
    threshold: 7,
    window_seconds: 13,
    as_of: UNIX_EPOCH,
};
const RULE: MentionRule<'static> = MentionRule {
    rule: ContentRule {
        guild_id: "guild-A",
        rule_id: "rule-A",
        enabled: true,
    },
    condition_type: "excessive_mentions",
    threshold: 7,
    window_seconds: 13,
    as_of: UNIX_EPOCH,
};
const ACCESS: MentionAccess<'static> = MentionAccess {
    window: WINDOW,
    module_id: "moderation-and-auto-mod",
    module_enabled: true,
    entitled: true,
    preview_authorized: true,
    read_authorized: true,
    exempt: Some(false),
};
const EMPTY: MentionSnapshot<'static> = MentionSnapshot {
    window: WINDOW,
    authenticated: true,
    current_and_complete: true,
    rows: &[],
};

fn observation(
    id: &'static str,
    created_at: SystemTime,
    count: u64,
) -> MentionObservation<'static> {
    MentionObservation {
        window: WINDOW,
        message_id: id,
        created_at,
        verified_count: Some(count),
        exempt: Some(false),
    }
}

fn review(reads: &[MentionSnapshot<'_>]) -> Option<MentionComparison> {
    compare_mentions(WINDOW, &[RULE], &[ACCESS], |scope| {
        assert!(scope == WINDOW);
        reads
    })
}

fn compare(rows: &[MentionObservation<'_>]) -> Option<MentionComparison> {
    review(&[MentionSnapshot { rows, ..EMPTY }])
}

#[track_caller]
fn blocked(window: MentionWindow<'_>, rules: &[MentionRule<'_>], access: &[MentionAccess<'_>]) {
    assert!(compare_mentions(window, rules, access, |_| {
        panic!("private count lookup before approval")
    })
    .is_none());
}

#[test]
fn both_creation_edges_and_exact_threshold_equality_are_observations_only() {
    let start = UNIX_EPOCH - SPAN;
    let mut rows = [
        observation("a", start, 2),
        observation("A", start + TICK, 3),
        observation("b", UNIX_EPOCH - TICK, 1),
        observation("c", UNIX_EPOCH, 1),
    ];
    let result = compare(&rows).unwrap();
    assert_eq!(
        result,
        MentionComparison {
            messages: 4,
            observed: 7,
            at_start: 2,
            inside: 4,
            at_review: 1,
            observed_vs_threshold: Equal,
            inside_vs_threshold: Less,
        }
    );
    assert_eq!(format!("{result:#?}"), "MentionComparison([redacted])");
    rows.reverse();
    assert_eq!(compare(&rows), Some(result));
    rows[1].verified_count = Some(4);
    let changed = compare(&rows).unwrap();
    assert_eq!(changed.observed_vs_threshold, Greater);
    assert_eq!(changed.inside_vs_threshold, Equal);
}

#[test]
fn zero_counts_require_one_authenticated_current_and_complete_read() {
    assert!(review(&[]).is_none());
    assert!(review(&[EMPTY, EMPTY]).is_none());
    let empty = review(&[EMPTY]).unwrap();
    assert_eq!((empty.messages, empty.observed), (0, 0));
    assert_eq!(empty.observed_vs_threshold, Less);
    let zero = compare(&[observation("zero", UNIX_EPOCH, 0)]).unwrap();
    assert_eq!((zero.messages, zero.observed), (1, 0));
    for invalid in [
        MentionSnapshot {
            authenticated: false,
            ..EMPTY
        },
        MentionSnapshot {
            current_and_complete: false,
            ..EMPTY
        },
    ] {
        assert!(review(&[invalid]).is_none());
        assert!(review(&[EMPTY, invalid]).is_none());
        assert!(review(&[invalid, EMPTY]).is_none());
    }
}

#[test]
fn missing_disabled_exempt_or_conflicting_conditions_never_open_the_snapshot() {
    blocked(WINDOW, &[], &[ACCESS]);
    blocked(WINDOW, &[RULE], &[]);
    blocked(WINDOW, &[RULE, RULE], &[ACCESS]);
    blocked(WINDOW, &[RULE], &[ACCESS, ACCESS]);
    let reject_rule = |change: fn(&mut MentionRule<'static>)| {
        let mut rule = RULE;
        change(&mut rule);
        blocked(WINDOW, &[rule], &[ACCESS]);
        blocked(WINDOW, &[RULE, rule], &[ACCESS]);
        blocked(WINDOW, &[rule, RULE], &[ACCESS]);
    };
    reject_rule(|r| r.rule.enabled = false);
    reject_rule(|r| r.rule.guild_id = "guild-a");
    reject_rule(|r| r.rule.rule_id = "rule-a");
    reject_rule(|r| r.condition_type = "excessive_mentions ");
    reject_rule(|r| r.threshold += 1);
    reject_rule(|r| r.window_seconds += 1);
    reject_rule(|r| r.as_of -= TICK);

    let reject_access = |change: fn(&mut MentionAccess<'static>)| {
        let mut access = ACCESS;
        change(&mut access);
        blocked(WINDOW, &[RULE], &[access]);
        blocked(WINDOW, &[RULE], &[ACCESS, access]);
        blocked(WINDOW, &[RULE], &[access, ACCESS]);
    };
    reject_access(|a| a.module_id = "other");
    reject_access(|a| a.module_enabled = false);
    reject_access(|a| a.entitled = false);
    reject_access(|a| a.preview_authorized = false);
    reject_access(|a| a.read_authorized = false);
    reject_access(|a| a.exempt = Some(true));
    reject_access(|a| a.exempt = None);
}

#[test]
fn agreeing_evidence_cannot_rescue_malformed_scope_or_unrepresentable_windows() {
    let reject = |change: fn(&mut MentionWindow<'static>)| {
        let mut window = WINDOW;
        change(&mut window);
        let rule = MentionRule {
            rule: ContentRule {
                guild_id: window.guild_id,
                rule_id: window.rule_id,
                ..RULE.rule
            },
            threshold: window.threshold,
            window_seconds: window.window_seconds,
            as_of: window.as_of,
            ..RULE
        };
        blocked(window, &[rule], &[MentionAccess { window, ..ACCESS }]);
    };
    reject(|w| w.guild_id = "*");
    reject(|w| w.rule_id = "rule:A");
    reject(|w| w.actor_user_id = "");
    reject(|w| w.actor_user_id = "@everyone");
    reject(|w| w.actor_user_id = "<@123>");
    reject(|w| w.channel_id = "all-*");
    reject(|w| w.channel_id = "channel A");
    reject(|w| w.threshold = 0);
    reject(|w| w.threshold = -1);
    reject(|w| w.window_seconds = 0);
    reject(|w| w.window_seconds = i64::MIN);
    reject(|w| {
        w.as_of -= Duration::from_secs(2);
        w.window_seconds = i64::MAX;
    });
}

#[test]
fn every_approval_snapshot_and_row_must_match_the_actor_and_current_condition() {
    let good = observation("first", UNIX_EPOCH, 3);
    let reject = |change: fn(&mut MentionWindow<'static>)| {
        let mut window = WINDOW;
        change(&mut window);
        blocked(WINDOW, &[RULE], &[MentionAccess { window, ..ACCESS }]);
        assert!(review(&[MentionSnapshot { window, ..EMPTY }]).is_none());
        let foreign = MentionObservation {
            window,
            ..observation("second", UNIX_EPOCH, 4)
        };
        assert!(compare(&[good, foreign]).is_none());
        assert!(compare(&[foreign, good]).is_none());
    };
    reject(|w| w.guild_id = "guild-a");
    reject(|w| w.rule_id = "rule-a");
    reject(|w| w.channel_id = "channel-a");
    reject(|w| w.actor_user_id = "actor-a");
    reject(|w| w.threshold += 1);
    reject(|w| w.window_seconds += 1);
    reject(|w| w.as_of -= TICK);
    reject(|w| w.as_of += TICK);
}

#[test]
fn duplicate_malformed_exempt_or_unverified_messages_withhold_all_totals() {
    let first = observation("first", UNIX_EPOCH - TICK, 3);
    let second = observation("second", UNIX_EPOCH, 4);
    let reject = |bad| {
        assert!(compare(&[first, bad]).is_none());
        assert!(compare(&[bad, first]).is_none());
    };
    reject(first);
    reject(observation("first", UNIX_EPOCH, 8));
    reject(observation("second", UNIX_EPOCH - SPAN - TICK, 1));
    reject(observation("second", UNIX_EPOCH + TICK, 1));
    reject(MentionObservation {
        verified_count: None,
        ..second
    });
    reject(MentionObservation {
        exempt: Some(true),
        ..second
    });
    reject(MentionObservation {
        exempt: None,
        ..second
    });
    for bad_id in ["", "*", "a:b", "a b", "a\n"] {
        reject(observation(bad_id, UNIX_EPOCH, 1));
    }
}

#[test]
fn sums_are_checked_within_and_across_the_boundaries() {
    let max = observation("max", UNIX_EPOCH - TICK, u64::MAX);
    let result = compare(&[max]).unwrap();
    assert_eq!(result.inside, u64::MAX);
    assert_eq!(result.inside_vs_threshold, Greater);
    for at in [UNIX_EPOCH - SPAN, UNIX_EPOCH - TICK, UNIX_EPOCH] {
        let extra = observation("one", at, 1);
        assert!(compare(&[max, extra]).is_none());
        assert!(compare(&[extra, max]).is_none());
    }
}

#[test]
fn a_refresh_moves_the_review_edge_inside_only_with_fresh_evidence() {
    let row = observation("message", UNIX_EPOCH, 7);
    assert_eq!(compare(&[row]).unwrap().at_review, 7);
    let as_of = UNIX_EPOCH + TICK;
    let window = MentionWindow { as_of, ..WINDOW };
    let rule = MentionRule { as_of, ..RULE };
    let access = MentionAccess { window, ..ACCESS };
    blocked(window, &[RULE], &[access]);
    blocked(window, &[rule], &[ACCESS]);
    let refresh = |rows: &[MentionObservation<'_>]| {
        let reads = [MentionSnapshot {
            window,
            rows,
            ..EMPTY
        }];
        compare_mentions(window, &[rule], &[access], |_| &reads)
    };
    assert!(refresh(&[row]).is_none());
    let result = refresh(&[MentionObservation { window, ..row }]).unwrap();
    assert_eq!(result.inside, 7);
    assert_eq!(result.inside_vs_threshold, Equal);
    assert_eq!(result.at_review, 0);
}
