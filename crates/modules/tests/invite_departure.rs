//! Synthetic, independently confirmed membership and departure facts.
//! An invite usage candidate cannot identify the joining member.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::invites::{
    match_invite,
    retention::{
        departure_before_retention, Departure, Membership, RecordedRetention, RetentionTarget,
    },
    InviteSnapshot, InviteUsage, MemberJoin,
};

fn at(tick: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_micros(tick)
}

// Isolated fixtures deliberately reuse opaque keys to expose incomplete comparisons.
fn target(guild_id: &'static str, joined_at: SystemTime) -> RetentionTarget<'static> {
    RetentionTarget {
        membership: Membership {
            guild_id,
            joined_user_id: "member",
            joined_at,
        },
        attribution_id: "record",
    }
}

#[test]
fn the_same_departure_time_is_early_in_only_one_guild() {
    let now = at(100);
    let left_at = at(60);
    let east = target("east", at(10));
    let west = target("west", at(10));
    let observations = |target: RetentionTarget<'static>, deadline| {
        let record = RecordedRetention {
            target,
            as_of: now,
            retention_until: Some(deadline),
        };
        let departure = Departure {
            membership: target.membership,
            as_of: now,
            left_at,
        };
        (record, departure)
    };
    let (at_limit, east_exit) = observations(east, at(60));
    let (before_limit, west_exit) = observations(west, at(61));
    let read = |guild: &str, target, record, exit| {
        departure_before_retention(guild, target, now, &[record], &[exit])
    };
    assert_eq!(read("east", east, at_limit, east_exit), Some(false));
    assert_eq!(read("west", west, before_limit, west_exit), Some(true));
    assert_eq!(read("east", east, before_limit, east_exit), None);
    assert_eq!(read("west", west, before_limit, east_exit), None);
    assert_eq!(read("east", west, before_limit, west_exit), None);
}

#[test]
fn matching_the_same_invite_twice_does_not_merge_two_memberships() {
    const INITIAL: InviteUsage<'static> = InviteUsage {
        guild_id: "east",
        invite_code: "fixture",
        inviter_user_id: Some("source"),
        uses: 4,
    };
    const FIRST: InviteUsage<'static> = InviteUsage { uses: 5, ..INITIAL };
    const SECOND: InviteUsage<'static> = InviteUsage { uses: 6, ..INITIAL };
    let snapshot = |tick, rows| InviteSnapshot {
        guild_id: "east",
        as_of: at(tick),
        current_and_complete: true,
        rows,
    };
    let join = |tick| MemberJoin {
        guild_id: "east",
        joined_at: at(tick),
        only_join_confirmed: true,
    };
    let shared = snapshot(25, &[FIRST]);
    let first = join(10);
    let rejoin = join(30);
    let earlier = match_invite("east", first, Some(snapshot(5, &[INITIAL])), Some(shared)).unwrap();
    let later = match_invite("east", rejoin, Some(shared), Some(snapshot(35, &[SECOND]))).unwrap();
    assert!(earlier == later);

    // Both histories are observed now. Only the independent join instants
    // distinguish the two bindings, even if the supplied keys coincide.
    let now = at(100);
    let original = target("east", first.joined_at);
    let returning = target("east", rejoin.joined_at);
    let old = RecordedRetention {
        target: original,
        as_of: now,
        retention_until: Some(at(50)),
    };
    let new = RecordedRetention {
        target: returning,
        as_of: now,
        retention_until: Some(at(40)),
    };
    let left = Departure {
        membership: original.membership,
        as_of: now,
        left_at: at(20),
    };
    let left_again = Departure {
        membership: returning.membership,
        as_of: now,
        left_at: at(45),
    };
    let check =
        |target, record, exit| departure_before_retention("east", target, now, &[record], &[exit]);
    assert_eq!(check(original, old, left), Some(true));
    assert_eq!(check(returning, new, left_again), Some(false));
    // Both mixed reads fit the chronology. The old deadline would even
    // reverse the timing result for the returning member.
    assert_eq!(check(returning, old, left_again), None);
    assert_eq!(check(original, old, left_again), None);
}
