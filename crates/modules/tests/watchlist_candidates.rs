//! Synthetic evidence only. Count lookup calls and iterator polls separately.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::watchlist::{passive_match, MemberUpdate, WatchlistEntry, WatchlistRoleCheck};

#[test]
fn renewed_viewer_authority_cannot_resolve_an_ambiguous_lookup() {
    let first = UNIX_EPOCH;
    let tick = Duration::from_micros(1);
    let retry = first + tick;
    let member = |as_of| MemberUpdate {
        guild_id: "scope",
        user_id: "member",
        current: true,
        as_of,
    };
    let active = |as_of| WatchlistEntry {
        guild_id: "scope",
        user_id: "member",
        status: "active",
        expires_at: Some(retry + tick),
        as_of,
    };
    let original = WatchlistRoleCheck {
        guild_id: "scope",
        viewer_user_id: "viewer",
        authorized: true,
        as_of: first,
    };
    let renewed = WatchlistRoleCheck {
        as_of: retry,
        ..original
    };
    let revoked = WatchlistRoleCheck {
        authorized: false,
        ..renewed
    };

    let mut lookups = 0;
    for (now, role, expected_lookups, expected_polls) in [
        (first, original, 1, 2),
        (retry, original, 1, 0),
        (retry, revoked, 1, 0),
        (retry, renewed, 2, 2),
    ] {
        let valid = active(now);
        let unknown = WatchlistEntry {
            expires_at: None,
            ..valid
        };
        // The retry must still check cardinality when the first expiry is unknown.
        let pair = if now == first {
            [valid, unknown]
        } else {
            [unknown, valid]
        };
        let mut polls = 0_usize;
        let candidates = std::iter::from_fn(|| {
            let row = pair.get(polls).copied().expect("unexpected third poll");
            polls += 1;
            Some(row)
        });
        let result = passive_match(
            "scope",
            "viewer",
            member(now),
            Some(role),
            now,
            |guild, subject| {
                assert!(guild == "scope" && subject == "member");
                lookups += 1;
                candidates
            },
        );
        assert!(result.is_none());
        assert_eq!((lookups, polls), (expected_lookups, expected_polls));
    }

    // A source that independently established uniqueness can still return Option.
    assert!(passive_match(
        "scope",
        "viewer",
        member(retry),
        Some(renewed),
        retry,
        |_, _| Some(active(retry)),
    )
    .is_some());
}
