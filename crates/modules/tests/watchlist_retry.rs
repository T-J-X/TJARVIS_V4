//! Synthetic labels only. Count lookup attempts without creating any records.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::watchlist::{passive_match, MemberUpdate, WatchlistRoleCheck};

#[test]
fn matching_member_and_viewer_checks_cannot_supply_the_retry_time() {
    let first = UNIX_EPOCH + Duration::from_secs(12);
    let retry = first + Duration::from_micros(1);
    // A previously valid pair still agrees internally after the clock advances.
    for (now, member_at, viewer_at, expected_calls) in [
        (first, first, first, 1),
        (retry, first, first, 0),
        (retry, first, retry, 0),
        (retry, retry, first, 0),
        (retry, retry, retry, 1),
    ] {
        let member = MemberUpdate {
            guild_id: "scope",
            user_id: "member",
            current: true,
            as_of: member_at,
        };
        let viewer = WatchlistRoleCheck {
            guild_id: "scope",
            viewer_user_id: "viewer",
            authorized: true,
            as_of: viewer_at,
        };
        let mut calls = 0;
        let result = passive_match("scope", "viewer", member, Some(viewer), now, |_, _| {
            calls += 1;
            None
        });
        assert_eq!(calls, expected_calls);
        assert!(result.is_none());
    }
}
