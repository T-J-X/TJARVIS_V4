//! Public preview contract with synthetic current series and attached instances.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::events::{
    conflicts::ScheduleRow,
    occurrence_edit::{
        preview_occurrence_edit, EditAccess, EditAction, EditPreview, Editor, OccurrenceEdit,
        ScheduledOccurrence,
    },
    recurrence::{preview_series, Occurrence, SeriesDraft},
    EventInstance,
};
use EditAction::{Cancel, Move};

const GUILD: &str = "guild";
const EDITOR: &str = "organizer";
const HOUR: Duration = Duration::from_secs(3600);
const DAY: Duration = Duration::from_secs(86_400);
const TICK: Duration = Duration::from_micros(1);

fn now() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_798_934_400) // 3 January 2027, 00:00 UTC
}

fn slot(start_at: SystemTime) -> Occurrence {
    Occurrence {
        start_at,
        end_at: Some(start_at + HOUR),
    }
}

fn team(
    series_id: &'static str,
    id: &'static str,
    first: SystemTime,
) -> ScheduledOccurrence<'static> {
    ScheduledOccurrence {
        series: ScheduleRow {
            schedule_id: series_id,
            as_of: now(),
            draft: SeriesDraft {
                guild_id: GUILD,
                timezone: "UTC",
                start_at: first,
                end_at: Some(first + HOUR),
                recurrence_rule: "FREQ=WEEKLY;COUNT=3",
            },
        },
        series_status: "active",
        instance: EventInstance {
            guild_id: GUILD,
            id,
            status: "scheduled",
        },
        instance_series_id: Some(series_id),
        instance_timezone: "UTC",
        instance_as_of: now(),
        slot: slot(first + DAY * 7),
    }
}

fn approval(row: ScheduledOccurrence<'static>, action: EditAction) -> EditAccess<'static> {
    EditAccess {
        editor_user_id: EDITOR,
        as_of: now(),
        series: row.series.draft,
        edit: OccurrenceEdit {
            series_id: row.series.schedule_id,
            event_instance_id: row.instance.id,
            original: row.slot,
            action,
        },
        events_enabled: true,
        entitled: true,
        can_view_series: true,
        action_authorized: true,
    }
}

fn editor() -> Editor<'static> {
    Editor {
        guild_id: GUILD,
        user_id: EDITOR,
        as_of: now(),
    }
}

fn check(access: EditAccess<'_>, rows: &[ScheduledOccurrence<'_>]) -> Option<EditPreview> {
    let edit = access.edit;
    preview_occurrence_edit(editor(), edit, &[access], |guild, series, id| {
        assert_eq!(
            (guild, series, id),
            (GUILD, edit.series_id, edit.event_instance_id)
        );
        rows
    })
}

fn apply(row: ScheduledOccurrence<'static>, action: EditAction) -> Option<EditPreview> {
    check(approval(row, action), &[row])
}

// Each case starts from the same valid observation and changes only one fact.
fn variants<T: Copy, const N: usize>(base: T, changes: [fn(&mut T); N]) -> [T; N] {
    changes.map(|change| {
        let mut other = base;
        change(&mut other);
        other
    })
}

#[test]
fn only_the_selected_teams_slot_changes_even_when_moved_past_the_next_start() {
    let a = team("team-a", "a-2", now() - HOUR);
    let b = team("team-b", "b-2", now() + HOUR);
    let expand =
        |row: ScheduledOccurrence<'_>| preview_series(GUILD, row.series.draft, now()).unwrap();
    let before_a = expand(a);
    let before_b = expand(b);
    let next = Occurrence {
        start_at: now() + DAY * 15,
        end_at: Some(now() + DAY * 15 + HOUR * 3),
    };
    let moved = apply(b, Move(next)).unwrap();
    assert_eq!(moved.original_index, 1);
    assert_eq!(moved.slots, [before_b[0], next, before_b[2]]);
    assert_eq!(format!("{moved:?}"), "EditPreview([redacted])");
    let cancelled = apply(b, Cancel).unwrap();
    assert_eq!(cancelled.original_index, 1);
    assert_eq!(cancelled.slots, [before_b[0], before_b[2]]);
    assert_eq!(expand(a), before_a);
    assert_eq!(expand(b), before_b);
    assert!(check(approval(b, Cancel), &[a]).is_none());
}

#[test]
fn an_approval_cannot_follow_an_id_to_another_slot_series_or_action() {
    let b = team("team-b", "b-2", now() + HOUR);
    let grant = approval(b, Move(slot(now() + DAY)));
    let edit = grant.edit;
    let denied = |request, access: &[EditAccess<'_>]| {
        assert!(
            preview_occurrence_edit(editor(), request, access, |_, _, _| {
                panic!("lookup before approval")
            })
            .is_none()
        );
    };
    denied(edit, &[]);
    denied(edit, &[grant, grant]);
    for decision in variants(
        grant,
        [
            |d| d.editor_user_id = "other",
            |d| d.as_of -= TICK,
            |d| d.as_of += TICK,
            |d| d.events_enabled = false,
            |d| d.entitled = false,
            |d| d.can_view_series = false,
            |d| d.action_authorized = false,
            |d| d.series.guild_id = "other",
        ],
    ) {
        denied(edit, &[decision]);
        denied(edit, &[grant, decision]);
        denied(edit, &[decision, grant]);
    }
    for request in variants(
        edit,
        [
            |e| e.series_id = "team-a",
            |e| e.event_instance_id = "b-1",
            |e| e.original = slot(now() + HOUR),
            |e| e.original.end_at = None,
            |e| e.action = Cancel,
            |e| e.action = Move(slot(now() + DAY + TICK)),
            |e| {
                e.action = Move(Occurrence {
                    start_at: now() + DAY,
                    end_at: None,
                })
            },
        ],
    ) {
        denied(request, &[grant]);
    }
    for id in ["", "*", "a:b", "<@member>", "a b"] {
        let invalid = OccurrenceEdit {
            event_instance_id: id,
            ..edit
        };
        denied(
            invalid,
            &[EditAccess {
                edit: invalid,
                ..grant
            }],
        );
    }
}

#[test]
fn both_observations_must_still_identify_one_current_attached_slot() {
    let row = team("team", "second", now());
    let decision = approval(row, Cancel);
    assert!(check(decision, &[]).is_none());
    assert!(check(decision, &[row, row]).is_none());
    let changed_rule = SeriesDraft {
        recurrence_rule: "FREQ=WEEKLY;COUNT=4",
        ..row.series.draft
    };
    for other in variants(
        row,
        [
            |r| r.series.as_of += TICK,
            |r| r.instance_as_of -= TICK,
            |r| r.series.schedule_id = "other",
            |r| r.series.draft.guild_id = "other",
            |r| r.series_status = "unknown",
            |r| r.instance.guild_id = "other",
            |r| r.instance.id = "sibling",
            |r| r.instance.status = "cancelled",
            |r| r.instance_series_id = None,
            |r| r.instance_series_id = Some("other"),
            |r| r.instance_timezone = "Europe/London",
            |r| r.slot.end_at = None,
        ],
    ) {
        assert!(check(decision, &[other]).is_none());
    }
    // Even when the selected date still exists, approval was for a different input.
    let mut fresh = row;
    fresh.series.draft = changed_rule;
    assert!(check(decision, &[fresh]).is_none());
    assert_eq!(apply(fresh, Cancel).unwrap().slots.len(), 3);
    fresh.series.draft.timezone = "Europe/London";
    assert!(apply(fresh, Cancel).is_none());
    fresh.series.draft = SeriesDraft {
        recurrence_rule: "FREQ=MONTHLY",
        ..changed_rule
    };
    assert!(apply(fresh, Cancel).is_none());
}

#[test]
fn exact_original_and_replacement_times_are_required() {
    let row = team("team", "second", now());
    let mut missing_end = row;
    missing_end.slot.end_at = None;
    assert!(apply(missing_end, Cancel).is_none());
    let longer = Occurrence {
        end_at: Some(row.slot.start_at + HOUR * 2),
        ..row.slot
    };
    assert_eq!(apply(row, Move(longer)).unwrap().slots[1], longer);
    let start_at = now() + DAY;
    for end_at in [None, Some(start_at), Some(start_at - TICK)] {
        assert!(apply(row, Move(Occurrence { start_at, end_at })).is_none());
    }
    let sibling = now() + DAY * 14;
    let duplicate = Occurrence {
        start_at: sibling,
        end_at: Some(sibling + TICK),
    };
    assert!(apply(row, Move(duplicate)).is_none());
    // Same-start ambiguity is distinct from a possible overlap.
    assert!(apply(row, Move(slot(sibling - TICK))).is_some());
    let mut open = row;
    open.series.draft.end_at = None;
    open.slot.end_at = None;
    let next = Occurrence {
        start_at,
        end_at: None,
    };
    assert_eq!(apply(open, Move(next)).unwrap().slots[1], next);
}

#[test]
fn elapsed_count_and_rolling_window_apply_to_exact_original_and_new_starts() {
    let lower = now() - DAY * 30;
    let upper = now() + DAY * 365;
    let mut row = team("old", "third", lower - DAY * 2);
    row.series.draft.recurrence_rule = "FREQ=DAILY;COUNT=4";
    row.slot = slot(lower);
    let result = apply(row, Cancel).unwrap();
    assert_eq!(result.original_index, 0);
    assert_eq!(result.slots, [slot(lower + DAY)]);
    for outside in [lower - DAY, lower + DAY * 2] {
        let absent = ScheduledOccurrence {
            slot: slot(outside),
            ..row
        };
        assert!(apply(absent, Cancel).is_none());
    }
    for outside in [lower - TICK, upper] {
        assert!(apply(row, Move(slot(outside))).is_none());
    }
    let last = slot(upper - TICK);
    assert_eq!(
        apply(row, Move(last)).unwrap().slots,
        [last, slot(lower + DAY)]
    );
    row.series.draft.recurrence_rule = "FREQ=DAILY;COUNT=3";
    assert!(apply(row, Cancel).unwrap().slots.is_empty());
    row.series.draft.recurrence_rule = "FREQ=DAILY;COUNT=2";
    assert!(apply(row, Cancel).is_none());
}
