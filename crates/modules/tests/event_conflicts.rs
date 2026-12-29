//! Two synthetic private views, with no scheduler, membership or venue data.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::events::{
    conflicts::{preview_conflicts, Comparison, ScheduleAccess, ScheduleRow},
    recurrence::SeriesDraft,
};

const GUILD: &str = "studio-a";
const VIEWER: &str = "viewer";
const IDS: [&str; 2] = ["first", "second"];
const HOUR: Duration = Duration::from_secs(3600);
const DAY: Duration = Duration::from_secs(86_400);
const TICK: Duration = Duration::from_micros(1);
const ONCE: &str = "FREQ=DAILY;COUNT=1";

fn now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_834_336_800) // Wednesday 16 February 2028, 18:00 UTC
}

fn access(schedule_id: &'static str) -> ScheduleAccess<'static> {
    ScheduleAccess {
        guild_id: GUILD,
        viewer_user_id: VIEWER,
        schedule_id,
        as_of: now(),
        view_authorized: true,
    }
}

fn row(
    schedule_id: &'static str,
    start_at: SystemTime,
    rule: &'static str,
) -> ScheduleRow<'static> {
    ScheduleRow {
        schedule_id,
        as_of: now(),
        draft: SeriesDraft {
            guild_id: GUILD,
            timezone: "UTC",
            start_at,
            end_at: Some(start_at + HOUR),
            recurrence_rule: rule,
        },
    }
}

fn check<'a>(left: &'a [ScheduleRow<'a>], right: &'a [ScheduleRow<'a>]) -> Option<Comparison> {
    // Decisions are bound to the schedule, independently of their order.
    let decisions = [access(IDS[1]), access(IDS[0])];
    preview_conflicts(GUILD, VIEWER, now(), IDS, &decisions, |guild, id| {
        assert!(guild == GUILD);
        if id == IDS[0] {
            left
        } else {
            assert!(id == IDS[1]);
            right
        }
    })
}

#[test]
fn both_current_decisions_are_required_before_either_lookup() {
    let withheld = |guild: &str, viewer: &str, ids: [&str; 2], decisions: &[ScheduleAccess<'_>]| {
        assert!(
            preview_conflicts(guild, viewer, now(), ids, decisions, |_, _| {
                panic!("unexpected private lookup")
            })
            .is_none()
        );
    };
    let [a, b] = IDS.map(access);
    for decisions in [&[][..], &[a], &[a, a], &[a, b, b]] {
        withheld(GUILD, VIEWER, IDS, decisions);
    }
    for invalid in [
        ScheduleAccess {
            view_authorized: false,
            ..b
        },
        ScheduleAccess {
            viewer_user_id: "other",
            ..b
        },
        ScheduleAccess {
            guild_id: "studio-b",
            ..b
        },
        ScheduleAccess {
            schedule_id: "Second",
            ..b
        },
        ScheduleAccess {
            as_of: now() - TICK,
            ..b
        },
        ScheduleAccess {
            as_of: now() + TICK,
            ..b
        },
    ] {
        withheld(GUILD, VIEWER, IDS, &[a, invalid]);
        withheld(GUILD, VIEWER, [IDS[1], IDS[0]], &[invalid, a]);
    }
    withheld(GUILD, VIEWER, [IDS[0]; 2], &[a, a]);
    for invalid in ["", "*", "a*b", "<@user>", "a,b", "a:b", "a b", "a\n"] {
        withheld(
            invalid,
            VIEWER,
            IDS,
            &[a, b].map(|d| ScheduleAccess {
                guild_id: invalid,
                ..d
            }),
        );
        withheld(
            GUILD,
            invalid,
            IDS,
            &[a, b].map(|d| ScheduleAccess {
                viewer_user_id: invalid,
                ..d
            }),
        );
        withheld(GUILD, VIEWER, [IDS[0], invalid], &[a, access(invalid)]);
    }
}

#[test]
fn missing_duplicate_stale_and_rebound_rows_withhold_the_entire_comparison() {
    let [a, b] = IDS.map(|id| row(id, now(), ONCE));
    assert!(check(&[], &[b]).is_none());
    assert!(check(&[a], &[]).is_none());
    assert!(check(&[a, a], &[b]).is_none());
    assert!(check(&[a], &[b, b]).is_none());
    assert!(check(&[b], &[a]).is_none());
    for as_of in [now() - TICK, now() + TICK] {
        let [other_a, other_b] = [a, b].map(|item| ScheduleRow { as_of, ..item });
        assert!(check(&[other_a], &[b]).is_none());
        assert!(check(&[a], &[other_b]).is_none());
        assert!(check(&[other_a], &[other_b]).is_none());
    }
    let [mut foreign_a, mut foreign_b] = [a, b];
    foreign_a.draft.guild_id = "studio-b";
    foreign_b.draft.guild_id = "studio-b";
    assert!(check(&[a], &[foreign_b]).is_none());
    assert!(check(&[foreign_a], &[foreign_b]).is_none());
}

#[test]
fn an_empty_window_never_hides_a_missing_end_or_an_unsupported_draft() {
    let expired = row(IDS[0], now() - DAY * 40, ONCE);
    let b = row(IDS[1], now(), ONCE);
    assert_eq!(check(&[expired], &[b]), Some(Comparison::NoVisiblePair));
    assert!(check(&[expired], &[]).is_none());
    let mut incomplete = expired;
    incomplete.draft.end_at = None;
    assert!(check(&[incomplete], &[b]).is_none());
    for draft in [
        SeriesDraft {
            end_at: None,
            ..b.draft
        },
        SeriesDraft {
            end_at: Some(now()),
            ..b.draft
        },
        SeriesDraft {
            timezone: "Europe/London",
            ..b.draft
        },
        SeriesDraft {
            recurrence_rule: "",
            ..b.draft
        },
        SeriesDraft {
            recurrence_rule: "FREQ=MONTHLY",
            ..b.draft
        },
    ] {
        let invalid = ScheduleRow { draft, ..b };
        assert!(check(&[expired], &[invalid]).is_none());
        assert!(check(&[row(IDS[0], now(), ONCE)], &[invalid]).is_none());
    }
}

#[test]
fn adjacent_overnight_slots_are_disjoint_but_a_single_tick_counts() {
    let midnight = now() + HOUR * 6;
    let first = row(IDS[0], midnight - HOUR, ONCE);
    let at = |start| check(&[first], &[row(IDS[1], start, ONCE)]).unwrap();
    assert_eq!(at(midnight), Comparison::Disjoint);
    assert_eq!(
        at(midnight - TICK),
        Comparison::Overlap {
            start_at: midnight - TICK,
            end_at: midnight,
        }
    );
    assert_eq!(
        at(midnight - HOUR),
        Comparison::Overlap {
            start_at: midnight - HOUR,
            end_at: midnight,
        }
    );
    for result in [at(midnight), at(midnight - TICK), Comparison::NoVisiblePair] {
        assert_eq!(format!("{result:?}"), "Comparison([redacted])");
    }
}

#[test]
fn weekly_lists_keep_the_partial_first_week_and_stop_at_their_original_count() {
    let mut first = row(
        IDS[0],
        now(),
        "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE,FR;COUNT=6",
    );
    // The following Monday is skipped by the first series. They first
    // intersect on Monday 28 February for exactly half an hour.
    let other = row(IDS[1], now() + DAY * 5 + HOUR / 2, "FREQ=WEEKLY;BYDAY=MO");
    let monday = now() + DAY * 12;
    assert_eq!(
        check(&[first], &[other]),
        Some(Comparison::Overlap {
            start_at: monday + HOUR / 2,
            end_at: monday + HOUR,
        })
    );
    first.draft.recurrence_rule = "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE,FR;COUNT=2";
    assert_eq!(check(&[first], &[other]), Some(Comparison::Disjoint));
}

#[test]
fn editing_one_draft_rechecks_the_exact_overlap_with_an_ongoing_series() {
    let ongoing = row(IDS[0], now() - DAY * 400, "FREQ=DAILY;INTERVAL=2");
    let mut edit = row(IDS[1], now() + DAY, ONCE);
    assert_eq!(check(&[ongoing], &[edit]), Some(Comparison::Disjoint));

    let start_at = now() + DAY * 2 + HOUR / 4;
    let end_at = start_at + HOUR / 2;
    edit.draft.start_at = start_at;
    edit.draft.end_at = Some(end_at);
    assert_eq!(
        check(&[ongoing], &[edit]),
        Some(Comparison::Overlap { start_at, end_at })
    );
    // A cancelled draft no longer supplies a current read.
    assert!(check(&[ongoing], &[]).is_none());
}

#[test]
fn only_visible_starts_count_even_if_an_interval_crosses_a_window_edge() {
    let lower = now() - DAY * 30;
    let upper = now() + DAY * 366;
    for (start, visible) in [
        (lower - TICK, false),
        (lower, true),
        (upper - TICK, true),
        (upper, false),
    ] {
        let first = row(IDS[0], start, ONCE);
        let second = row(IDS[1], start.clamp(lower, upper - TICK), ONCE);
        let expected = if visible {
            Comparison::Overlap {
                start_at: start,
                end_at: start + HOUR,
            }
        } else {
            Comparison::NoVisiblePair
        };
        assert_eq!(check(&[first], &[second]), Some(expected));
    }
}
