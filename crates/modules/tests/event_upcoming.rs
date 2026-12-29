use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::events::{
    upcoming::{
        preview_upcoming, OccurrenceView, UpcomingAccess, UpcomingPreview, UpcomingRow,
        UpcomingWindow,
    },
    EventInstance,
};

const A: &str = "instance-a";
const B: &str = "instance-b";
const SELECTED: [&str; 2] = [B, A];
const HOUR: Duration = Duration::from_secs(3600);
const TICK: Duration = Duration::from_micros(1);
type Window = UpcomingWindow<'static>;
type Row = UpcomingRow<'static>;

fn reset() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_798_934_400) // 3 Jan 2027 at 00:00 UTC
}

fn window() -> Window {
    UpcomingWindow {
        guild_id: "guild-a",
        viewer_user_id: "viewer",
        as_of: reset() - HOUR * 3,
        from: reset() - HOUR * 2,
        until: reset() + HOUR * 2,
    }
}

fn access(window: Window) -> UpcomingAccess<'static> {
    UpcomingAccess {
        window,
        events_enabled: true,
        paid_entitled: true,
    }
}

fn views(window: Window) -> [OccurrenceView<'static>; 2] {
    [A, B].map(|event_instance_id| OccurrenceView {
        window,
        event_instance_id,
        view_authorized: true,
    })
}

fn row(window: Window, id: &'static str, start_at: SystemTime) -> Row {
    UpcomingRow {
        instance: EventInstance {
            guild_id: window.guild_id,
            id,
            status: "scheduled",
        },
        as_of: window.as_of,
        start_at,
    }
}

fn check(w: Window, a: &[Row], b: &[Row]) -> Option<UpcomingPreview> {
    preview_upcoming(w, &SELECTED, &[access(w)], &views(w), |guild, id| {
        assert_eq!(guild, w.guild_id);
        match id {
            A => a,
            B => b,
            _ => panic!("unselected instance"),
        }
    })
}

fn starts(w: Window, a: Row, b: Row) -> Vec<(usize, SystemTime)> {
    let preview = check(w, &[a], &[b]).unwrap();
    assert_eq!(format!("{preview:?}"), "UpcomingPreview([redacted])");
    preview
        .starts
        .iter()
        .map(|s| (s.selection_index, s.start_at))
        .collect()
}

fn denied(w: Window, ids: &[&str], access: &[UpcomingAccess<'_>], views: &[OccurrenceView<'_>]) {
    assert!(preview_upcoming(w, ids, access, views, |_, _| panic!("private lookup")).is_none());
}

#[test]
fn reset_slots_sort_chronologically_and_only_the_edited_slot_moves_or_disappears() {
    let mut w = window();
    let first = UNIX_EPOCH + Duration::from_secs(1_798_930_800);
    let second = UNIX_EPOCH + Duration::from_secs(1_798_938_000);
    let moved = UNIX_EPOCH + Duration::from_secs(1_798_939_800);
    let mut a = row(w, A, first);
    let mut b = row(w, B, second);
    assert_eq!(starts(w, a, b), [(1, first), (0, second)]);
    w.as_of += TICK;
    a.as_of = w.as_of;
    assert!(check(w, &[a], &[b]).is_none());
    b = row(w, B, moved);
    assert_eq!(starts(w, a, b), [(1, first), (0, moved)]);
    w.as_of += TICK;
    a.as_of = w.as_of;
    b.as_of = w.as_of;
    b.instance.status = "cancelled";
    assert_eq!(starts(w, a, b), [(1, first)]);
}

#[test]
fn includes_lower_excludes_upper_and_preserves_distinct_simultaneous_starts() {
    let mut w = window();
    w.from = w.as_of;
    let mut a = row(w, A, w.from);
    let mut b = row(w, B, w.until);
    assert_eq!(starts(w, a, b), [(1, w.from)]);
    a.start_at -= TICK;
    assert!(starts(w, a, b).is_empty());
    b.start_at -= TICK;
    a.start_at = b.start_at;
    assert_eq!(starts(w, a, b), [(0, b.start_at), (1, a.start_at)]);
    for status in ["draft", "live", "cancelled", "completed"] {
        a.instance.status = status;
        assert_eq!(starts(w, a, b), [(0, b.start_at)]);
    }
}

#[test]
fn the_planner_clips_the_utc_anniversary_even_in_a_wider_requested_interval() {
    let day = HOUR * 24;
    for (seconds, days) in [(951_825_600, 365), (1_803_902_400, 366)] {
        let now = UNIX_EPOCH + Duration::from_secs(seconds);
        let cutoff = now + day * days;
        let w = UpcomingWindow {
            as_of: now,
            from: now,
            until: cutoff + day,
            ..window()
        };
        let a = row(w, A, cutoff - TICK);
        let b = row(w, B, cutoff);
        assert_eq!(starts(w, a, b), [(1, cutoff - TICK)]);
    }
}

#[test]
fn validates_the_entire_selection_and_all_current_decisions_before_any_lookup() {
    let w = window();
    let paid = access(w);
    let [a, b] = views(w);
    let refuse = |grants: &[UpcomingAccess<'_>], views: &[OccurrenceView<'_>]| {
        denied(w, &SELECTED, grants, views);
    };
    refuse(&[], &[a, b]);
    refuse(&[paid, paid], &[a, b]);
    let mut disabled = paid;
    disabled.events_enabled = false;
    let mut revoked = paid;
    revoked.paid_entitled = false;
    refuse(&[disabled], &[a, b]);
    refuse(&[revoked], &[a, b]);
    refuse(&[paid], &[b]);
    refuse(&[paid], &[b, b]);
    refuse(&[paid], &[a, b, b]);
    let mut hidden = a;
    hidden.view_authorized = false;
    let mut unrelated = a;
    unrelated.event_instance_id = "other";
    refuse(&[paid], &[b, hidden]);
    refuse(&[paid], &[b, unrelated]);
    denied(w, &[], &[paid], &[]);
    denied(w, &[A, A], &[paid], &[a, a]);
    let mut wildcard = a;
    wildcard.event_instance_id = "*";
    denied(w, &["*"], &[paid], &[wildcard]);
    let mismatch = |change: fn(&mut Window)| {
        let mut other = w;
        change(&mut other);
        refuse(&[access(other)], &[a, b]);
        refuse(&[paid], &[b, views(other)[0]]);
    };
    mismatch(|s| s.guild_id = "guild-b");
    mismatch(|s| s.viewer_user_id = "another");
    mismatch(|s| s.as_of += TICK);
    mismatch(|s| s.from += TICK);
    mismatch(|s| s.until += TICK);
}

#[test]
fn malformed_scope_and_past_or_empty_windows_never_read_details() {
    let invalid = |change: fn(&mut Window)| {
        let mut w = window();
        change(&mut w);
        denied(w, &SELECTED, &[access(w)], &views(w));
    };
    invalid(|w| w.guild_id = "guild-*");
    invalid(|w| w.viewer_user_id = "<@viewer>");
    invalid(|w| w.from = w.as_of - TICK);
    invalid(|w| w.until = w.from);
    invalid(|w| w.until = w.from - TICK);
    invalid(|w| {
        w.as_of = UNIX_EPOCH + Duration::from_secs(253_402_300_800);
        w.from = w.as_of;
        w.until = w.from + HOUR;
    });
}

#[test]
fn late_inconsistent_rows_withhold_the_complete_preview_across_tenants() {
    let w = window();
    let foreign = UpcomingWindow {
        guild_id: "guild-b",
        ..w
    };
    let a = row(w, A, reset() - HOUR);
    let b = row(w, B, reset() + HOUR);
    let foreign_a = row(foreign, A, a.start_at);
    let foreign_b = row(foreign, B, b.start_at);
    assert!(check(foreign, &[foreign_a], &[foreign_b]).is_some());
    assert!(check(w, &[foreign_a], &[b]).is_none());
    assert!(check(w, &[], &[b]).is_none());
    assert!(check(w, &[a, a], &[b]).is_none());
    assert!(check(w, &[b], &[b]).is_none());
    let mut invalid = a;
    invalid.instance.status = "unknown";
    assert!(check(w, &[invalid], &[b]).is_none());
    invalid.instance.status = "cancelled";
    invalid.as_of -= TICK;
    assert!(check(w, &[invalid], &[b]).is_none());
}

#[test]
fn never_discovers_or_requests_an_unselected_occurrence() {
    let w = window();
    let rows = [row(w, A, reset())];
    let mut calls = 0;
    let result = preview_upcoming(w, &[A], &[access(w)], &views(w)[..1], |guild, id| {
        assert_eq!((guild, id), (w.guild_id, A));
        calls += 1;
        &rows
    })
    .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(result.starts.len(), 1);
    assert_eq!(result.starts[0].selection_index, 0);
}
