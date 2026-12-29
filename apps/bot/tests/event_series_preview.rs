//! Calendar expectations shared with the browser editor. No jobs or writes.
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::events::recurrence::{preview_series, SeriesDraft};

fn instant(seconds: i64) -> SystemTime {
    let offset = Duration::from_secs(seconds.unsigned_abs());
    if seconds < 0 {
        UNIX_EPOCH - offset
    } else {
        UNIX_EPOCH + offset
    }
}

#[test]
fn event_studio_dates_and_ends_agree_with_the_bounded_utc_series() {
    let fixtures: Vec<Value> = serde_json::from_str(include_str!(
        "../../dashboard/tests/fixtures/workshop-series.json"
    ))
    .unwrap();
    assert_eq!(fixtures.len(), 15);
    assert_eq!(
        fixtures
            .iter()
            .filter(|case| case["count"].is_null())
            .count(),
        3
    );
    for case in fixtures {
        let first = instant(case["first"].as_i64().unwrap());
        let end_at = case["duration"]
            .as_u64()
            .map(|minutes| first + Duration::from_secs(minutes * 60));
        let draft = SeriesDraft {
            guild_id: "studio",
            timezone: "UTC",
            start_at: first,
            end_at,
            recurrence_rule: case["rule"].as_str().unwrap(),
        };
        assert_eq!(
            draft.recurrence_rule.contains("COUNT="),
            !case["count"].is_null()
        );
        // The editor simulates the preview clock at the first event.
        let slots = preview_series("studio", draft, first).unwrap();
        let days = case["days"].as_array().unwrap();
        assert_eq!(slots.len(), days.len(), "{}", draft.recurrence_rule);
        for (slot, day) in slots.iter().zip(days) {
            let shift = Duration::from_secs(day.as_u64().unwrap() * 86_400);
            assert_eq!(slot.start_at, first + shift);
            assert_eq!(slot.end_at, end_at.map(|end| end + shift));
        }
    }
}
