//! A shared snapshot ends one interval and starts the next. No member IDs or credit.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::invites::{match_invite, InviteSnapshot, InviteUsage, MemberJoin};

#[test]
fn adjacent_reads_select_only_the_delta_bracketing_the_join() {
    const A: InviteUsage<'static> = InviteUsage {
        guild_id: "fixture",
        invite_code: "first",
        inviter_user_id: Some("source-a"),
        uses: 2,
    };
    const B: InviteUsage<'static> = InviteUsage {
        invite_code: "second",
        inviter_user_id: Some("source-b"),
        uses: 8,
        ..A
    };
    const NEXT_A: InviteUsage<'static> = InviteUsage { uses: 3, ..A };
    const NEXT_B: InviteUsage<'static> = InviteUsage { uses: 9, ..B };
    let instant = |tick| UNIX_EPOCH + Duration::from_micros(tick);
    let snapshot = |tick, rows| InviteSnapshot {
        guild_id: A.guild_id,
        as_of: instant(tick),
        current_and_complete: true,
        rows,
    };
    let first = snapshot(100, &[A, B]);
    let shared = snapshot(103, &[B, NEXT_A]);
    let last = snapshot(111, &[NEXT_A, NEXT_B]);

    // The join times come from independent evidence, never a computed midpoint.
    for (tick, left, right) in [
        (101, Some(A), None),
        (103, None, None),
        (109, None, Some(B)),
    ] {
        let join = MemberJoin {
            guild_id: A.guild_id,
            joined_at: instant(tick),
            only_join_confirmed: true,
        };
        for (before, after, expected) in [(first, shared, left), (shared, last, right)] {
            let candidate = match_invite(A.guild_id, join, Some(before), Some(after));
            match (candidate, expected) {
                (None, None) => {}
                (Some(found), Some(row)) => {
                    assert!(found.guild_id() == row.guild_id);
                    assert!(found.invite_code() == row.invite_code);
                    assert!(Some(found.inviter_user_id()) == row.inviter_user_id);
                }
                _ => panic!("wrong invite interval at synthetic tick {tick}"),
            }
        }
    }
}
