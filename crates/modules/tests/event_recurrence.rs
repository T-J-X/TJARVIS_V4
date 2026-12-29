//! The calendar preview never creates or updates an occurrence.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::events::recurrence::{preview_series, SeriesDraft};

const DAY: Duration = Duration::from_secs(86_400);
const GUILD: &str = "guild-a";

fn draft(start_at: SystemTime, recurrence_rule: &str) -> SeriesDraft<'_> {
    SeriesDraft {
        guild_id: GUILD,
        timezone: "UTC",
        start_at,
        end_at: None,
        recurrence_rule,
    }
}

#[test]
fn interval_and_count_are_measured_from_the_anchor_before_filtering() {
    let now = UNIX_EPOCH + Duration::from_secs(1_836_734_400); // Mar 15, 2028 12:00 UTC
    let first = UNIX_EPOCH + Duration::from_secs(1_833_364_860); // Feb 5, 12:01
    let slots = preview_series(GUILD, draft(first, "FREQ=DAILY;INTERVAL=3;COUNT=5"), now).unwrap();
    assert_eq!(slots.len(), 2);
    assert_eq!(slots[0].start_at, first + DAY * 9);
    assert_eq!(slots[1].start_at, first + DAY * 12);
    assert!(slots.iter().all(|row| row.end_at.is_none()));
    assert!(
        preview_series(GUILD, draft(first, "FREQ=DAILY;INTERVAL=3;COUNT=3"), now)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn weekly_shifts_both_ends_by_the_same_duration() {
    let start = UNIX_EPOCH + Duration::from_secs(1_835_460_000); // Feb 29, 2028 18:00
    let end = start + DAY + Duration::from_micros(1234);
    let series = SeriesDraft {
        end_at: Some(end),
        ..draft(start, "RRULE:FREQ=WEEKLY;INTERVAL=2;COUNT=4")
    };
    let slots = preview_series(GUILD, series, start).unwrap();
    assert_eq!(slots.len(), 4);
    for (slot, shift) in slots.iter().zip([0, 14, 28, 42]) {
        assert_eq!(slot.start_at, start + DAY * shift);
        assert_eq!(slot.end_at, Some(end + DAY * shift));
    }
}

#[test]
fn daily_window_has_an_inclusive_lower_and_exclusive_upper_instant() {
    let now = UNIX_EPOCH + Duration::from_secs(1_803_902_400); // Mar 1, 2027
    let lower = now - DAY * 30;
    let upper = now + DAY * 366;
    let tick = Duration::from_micros(1);
    let rule = "FREQ=DAILY;COUNT=1";
    for (start, visible) in [
        (lower - tick, false),
        (lower, true),
        (upper - tick, true),
        (upper, false),
    ] {
        let slots = preview_series(GUILD, draft(start, rule), now).unwrap();
        assert_eq!(slots.len(), usize::from(visible));
    }
    let ancient = UNIX_EPOCH - Duration::from_secs(2_208_988_800); // Jan 1, 1900
    for repeated in ["FREQ=DAILY", "FREQ=DAILY;COUNT=2147483647"] {
        let slots = preview_series(GUILD, draft(ancient, repeated), now).unwrap();
        assert_eq!(slots.len(), 396);
        assert_eq!(slots[0].start_at, lower + DAY / 2);
        assert_eq!(slots.last().unwrap().start_at, upper - DAY / 2);
    }
}

#[test]
fn zones_scope_and_invalid_ends_cannot_fall_back_to_a_daily_preview() {
    let start = UNIX_EPOCH;
    let base = draft(start, "FREQ=DAILY");
    assert!(preview_series("guild-b", base, start).is_none());
    for guild in ["", "*", "a:b", "guild a"] {
        assert!(preview_series(
            guild,
            SeriesDraft {
                guild_id: guild,
                ..base
            },
            start
        )
        .is_none());
    }
    for timezone in ["", "Utc", "UTC ", "Europe/London", "America/New_York"] {
        assert!(preview_series(GUILD, SeriesDraft { timezone, ..base }, start).is_none());
    }
    for end in [start, start - DAY] {
        assert!(preview_series(
            GUILD,
            SeriesDraft {
                end_at: Some(end),
                ..base
            },
            start
        )
        .is_none());
    }
    let last = UNIX_EPOCH + Duration::from_secs(253_402_300_799);
    assert!(preview_series(
        GUILD,
        SeriesDraft {
            end_at: Some(last),
            ..base
        },
        start
    )
    .is_none());
    assert!(preview_series(GUILD, draft(last + DAY, "FREQ=DAILY"), start).is_none());
    assert!(preview_series(GUILD, base, last + DAY).is_none());
}

#[test]
fn malformed_unsupported_or_conflicting_parts_reject_the_whole_draft() {
    for rule in [
        "",
        "INTERVAL=3",
        "FREQ=MONTHLY",
        "FREQ=WEEKLY;FREQ=DAILY",
        "FREQ=DAILY;",
        "FREQ=DAILY;COUNT=3;count=1",
        "FREQ=DAILY;INTERVAL=1;INTERVAL=2",
        "FREQ=DAILY;COUNT=+2",
        "FREQ=DAILY;COUNT=0",
        "FREQ=DAILY;COUNT=-7",
        "FREQ=DAILY;INTERVAL=0",
        "FREQ=DAILY;COUNT=2147483648",
        "FREQ=DAILY;INTERVAL=2147483648",
        "FREQ=DAILY;COUNT=18446744073709551615",
        "FREQ=DAILY;UNTIL=20290101T180000Z",
        "FREQ=DAILY;BYDAY=TH",
        "FREQ=WEEKLY;BYDAY=MO",
        "FREQ=WEEKLY;BYDAY=TH,TH",
        "FREQ=WEEKLY;BYDAY=TH;BYDAY=TH",
        "FREQ=WEEKLY;BYDAY=-1TH",
        "FREQ=WEEKLY;BYDAY=TH,",
        "FREQ=WEEKLY;BYDAY=TH,XX",
        "FREQ=WEEKLY;WKST=SU",
        "FREQ=DAILY;COUNT=1\n",
        "RRULE:RRULE:FREQ=DAILY",
        "FREQ=DAILY;COUNT=１",
        "FREQ=DAILY;COUNT=1;UNTIL=20280101T123000Z",
    ] {
        assert!(
            preview_series(GUILD, draft(UNIX_EPOCH, rule), UNIX_EPOCH).is_none(),
            "{rule}"
        );
    }
}

#[test]
fn all_weekday_sets_preserve_phase_after_the_window_truncates_a_series() {
    let names = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];
    let monday = UNIX_EPOCH + DAY * 4; // Jan 5, 1970
    let now = monday + DAY * 86;
    for mask in 1..128 {
        let weekdays: Vec<u32> = (0..7).filter(|day| mask & (1 << day) != 0).collect();
        let by_day = weekdays
            .iter()
            .rev()
            .map(|day| names[*day as usize])
            .collect::<Vec<_>>()
            .join(",");
        let count = weekdays.len() * 6;
        let rule = format!("FREQ=WEEKLY;INTERVAL=3;COUNT={count};BYDAY={by_day}");
        for &first in &weekdays {
            // Build the short series week by week. One extra week covers
            // selected weekdays earlier than the anchor in the first week.
            let mut expected = Vec::new();
            for week in 0..=6 {
                for &day in &weekdays {
                    if week != 0 || day >= first {
                        expected.push(monday + DAY * (week * 21 + day));
                    }
                }
            }
            expected.truncate(count);
            expected.retain(|date| *date >= now - DAY * 30);
            let series = draft(monday + DAY * first, &rule);
            let rows = preview_series(GUILD, series, now).unwrap();
            let starts: Vec<_> = rows.iter().map(|row| row.start_at).collect();
            assert_eq!(starts, expected, "{rule} starting on {first}");
        }
    }
}
