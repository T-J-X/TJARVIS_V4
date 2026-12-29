//! Read just the selected occurrences after every per-occurrence decision.
use super::{plan, rows};
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_bot::events::preview_compiled_upcoming;
use tjarvis_modules::events::{
    upcoming::{OccurrenceView, UpcomingAccess, UpcomingRow, UpcomingWindow},
    EventInstance,
};

const GUILD: &str = "guild-a";
const CHOICES: [&str; 2] = ["team-b", "team-a"];

#[test]
fn check_every_private_view_before_opening_either_reset_slot() {
    let hour = Duration::from_secs(3600);
    let reset = UNIX_EPOCH + Duration::from_secs(1_798_934_400);
    let window = UpcomingWindow {
        guild_id: GUILD,
        viewer_user_id: "viewer",
        as_of: reset - hour * 2,
        from: reset - hour * 2,
        until: reset + hour * 2,
    };
    let authorized = [UpcomingAccess {
        window,
        events_enabled: true,
        paid_entitled: true,
    }];
    let views = CHOICES.map(|event_instance_id| OccurrenceView {
        window,
        event_instance_id,
        view_authorized: true,
    });
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let current = |id, start_at| UpcomingRow {
        instance: EventInstance {
            guild_id: GUILD,
            id,
            status: "scheduled",
        },
        as_of: window.as_of,
        start_at,
    };
    let by_selection = [
        current(CHOICES[0], reset + hour),
        current(CHOICES[1], reset - hour),
    ];
    let mut calls = 0;
    let preview = preview_compiled_upcoming(
        &active,
        2,
        window,
        &CHOICES,
        &authorized,
        &views,
        |guild, id| {
            assert_eq!(guild, GUILD);
            calls += 1;
            match id {
                "team-a" => &by_selection[1..],
                "team-b" => &by_selection[..1],
                _ => panic!("unexpected occurrence lookup"),
            }
        },
    )
    .unwrap();
    assert_eq!(calls, 2);
    let starts: Vec<_> = preview
        .starts
        .iter()
        .map(|r| (r.selection_index, r.start_at))
        .collect();
    assert_eq!(starts, [(1, reset - hour), (0, reset + hour)]);
    let denied = |plan, version, checks: &[OccurrenceView<'_>]| {
        assert!(preview_compiled_upcoming(
            plan,
            version,
            window,
            &CHOICES,
            &authorized,
            checks,
            |_, _| panic!("private selection was only partly authorized")
        )
        .is_none());
    };
    let mut restricted = views;
    restricted[1].view_authorized = false;
    denied(&active, 2, &restricted);
    denied(&active, 2, &views[..1]);
    denied(&active, 3, &views);
    let foreign = plan(rows("guild-b", 1, "live", &["active"]));
    denied(&foreign, 2, &views);
    let mut input = rows(GUILD, 2, "live", &["active"]);
    input
        .entitlements
        .retain(|grant| grant.module_id != "events");
    let revoked = plan(input);
    assert!(!revoked.enabled_modules.is_empty());
    denied(&revoked, 3, &views);
}
