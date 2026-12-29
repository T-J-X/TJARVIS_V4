//! Offline invite checks. Comparing usage snapshots needs no joining member ID.

pub mod retention;

use std::collections::BTreeMap;
use std::fmt;
use std::time::SystemTime;

/// The caller confirms this was the only member join between the two reads.
/// Leave false if concurrent joins or gaps in event coverage are possible.
#[derive(Clone, Copy)]
pub struct MemberJoin<'a> {
    pub guild_id: &'a str,
    /// Trusted join instant, independent of the snapshot reads.
    pub joined_at: SystemTime,
    pub only_join_confirmed: bool,
}

/// Borrowed fields from one invite snapshot row. Keep codes and user IDs private.
#[derive(Clone, Copy)]
pub struct InviteUsage<'a> {
    pub guild_id: &'a str,
    pub invite_code: &'a str,
    pub inviter_user_id: Option<&'a str>,
    pub uses: i32,
}

#[derive(Clone, Copy)]
pub struct InviteSnapshot<'a> {
    pub guild_id: &'a str,
    /// Original observation time of the complete guild read, never the
    /// cache retrieval time. Leave current_and_complete false for mixed reads.
    pub as_of: SystemTime,
    /// Confirm freshness and completeness at the corresponding read.
    pub current_and_complete: bool,
    pub rows: &'a [InviteUsage<'a>],
}

/// Evidence of a single usage increment. This claims no attribution confidence
/// and cannot establish eligibility for credit or a reward.
#[derive(PartialEq, Eq)]
pub struct InviteCandidate<'a> {
    guild_id: &'a str,
    invite_code: &'a str,
    inviter_user_id: &'a str,
}

impl InviteCandidate<'_> {
    pub fn guild_id(&self) -> &str {
        self.guild_id
    }

    pub fn invite_code(&self) -> &str {
        self.invite_code
    }

    pub fn inviter_user_id(&self) -> &str {
        self.inviter_user_id
    }
}

impl fmt::Debug for InviteCandidate<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InviteCandidate([redacted])")
    }
}

fn concrete(value: &str) -> bool {
    value != "*" && crate::valid_key_segment(value)
}

impl<'a> InviteUsage<'a> {
    fn checked_inviter(self, guild: &str) -> Option<&'a str> {
        let inviter = self.inviter_user_id?;
        (self.guild_id == guild
            && self.uses >= 0
            && concrete(self.invite_code)
            && concrete(inviter))
        .then_some(inviter)
    }
}

/// Compare exact codes and inviter identities. Any ambiguity, including a
/// new or vanished invite, leaves the join unmatched. Order is immaterial.
///
/// The caller independently checks access, capabilities and member intent,
/// authenticates the join, and supplies complete reads bracketing that join.
/// Supply all three instants on a common timeline. Ties cannot establish
/// order. Never infer an inviter from a missing snapshot or a previous match.
pub fn match_invite<'a>(
    trusted_guild_id: &str,
    join: MemberJoin<'_>,
    before: Option<InviteSnapshot<'_>>,
    after: Option<InviteSnapshot<'a>>,
) -> Option<InviteCandidate<'a>> {
    let before = before?;
    let after = after?;
    if !concrete(trusted_guild_id)
        || join.guild_id != trusted_guild_id
        || !join.only_join_confirmed
        || before.guild_id != trusted_guild_id
        || after.guild_id != trusted_guild_id
        || !before.current_and_complete
        || !after.current_and_complete
        || before.as_of >= join.joined_at
        || after.as_of <= join.joined_at
        || before.rows.len() != after.rows.len()
    {
        return None;
    }

    let mut prior = BTreeMap::new();
    for row in before.rows {
        let inviter = row.checked_inviter(trusted_guild_id)?;
        if prior.insert(row.invite_code, (inviter, row.uses)).is_some() {
            return None;
        }
    }

    let mut candidate = None;
    for row in after.rows {
        let inviter = row.checked_inviter(trusted_guild_id)?;
        // With equal row counts, consuming each original code exactly once
        // excludes duplicates, additions and deletions in the second read.
        let (original_inviter, uses) = prior.remove(row.invite_code)?;
        if inviter != original_inviter {
            return None;
        }
        match row.uses.checked_sub(uses)? {
            0 => {}
            1 if candidate.is_none() => {
                candidate = Some(InviteCandidate {
                    guild_id: row.guild_id,
                    invite_code: row.invite_code,
                    inviter_user_id: inviter,
                });
            }
            _ => return None,
        }
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const GUILD: &str = "guild-a";
    const TICK: Duration = Duration::from_micros(1);

    fn confirmed_join() -> MemberJoin<'static> {
        MemberJoin {
            guild_id: GUILD,
            joined_at: UNIX_EPOCH + TICK,
            only_join_confirmed: true,
        }
    }

    const A: InviteUsage<'static> = InviteUsage {
        guild_id: GUILD,
        invite_code: "Sample",
        inviter_user_id: Some("inviter-a"),
        uses: 0,
    };
    const B: InviteUsage<'static> = InviteUsage {
        invite_code: "sample",
        inviter_user_id: Some("inviter-b"),
        uses: 5,
        ..A
    };
    const USED: InviteUsage<'static> = InviteUsage { uses: 1, ..A };

    fn snapshot<'a>(rows: &'a [InviteUsage<'a>]) -> InviteSnapshot<'a> {
        InviteSnapshot {
            guild_id: GUILD,
            as_of: UNIX_EPOCH,
            current_and_complete: true,
            rows,
        }
    }

    fn later_snapshot<'a>(rows: &'a [InviteUsage<'a>]) -> InviteSnapshot<'a> {
        InviteSnapshot {
            as_of: UNIX_EPOCH + TICK + TICK,
            ..snapshot(rows)
        }
    }

    fn compare<'a>(
        before: &[InviteUsage<'_>],
        after: &'a [InviteUsage<'a>],
    ) -> Option<InviteCandidate<'a>> {
        match_invite(
            GUILD,
            confirmed_join(),
            Some(snapshot(before)),
            Some(later_snapshot(after)),
        )
    }

    #[test]
    fn compares_exact_codes_in_any_order_and_redacts_the_result() {
        let candidate = compare(&[A, B], &[B, USED]).unwrap();
        assert_eq!(candidate.guild_id(), GUILD);
        assert_eq!(candidate.invite_code(), A.invite_code);
        assert_eq!(candidate.inviter_user_id(), "inviter-a");
        assert_eq!(format!("{candidate:?}"), "InviteCandidate([redacted])");
        assert_eq!(compare(&[B, A], &[USED, B]), Some(candidate));
    }

    #[test]
    fn requires_a_single_confirmed_join_and_two_complete_guild_reads() {
        let before = snapshot(&[A]);
        let after = later_snapshot(&[USED]);
        let confirmed = confirmed_join();
        for join in [
            MemberJoin {
                only_join_confirmed: false,
                ..confirmed
            },
            MemberJoin {
                guild_id: "guild-b",
                ..confirmed
            },
        ] {
            assert!(match_invite(GUILD, join, Some(before), Some(after)).is_none());
        }
        assert!(match_invite("guild-b", confirmed, Some(before), Some(after)).is_none());
        for (guild_id, current_and_complete) in [("guild-b", true), (GUILD, false)] {
            let bad_before = InviteSnapshot {
                guild_id,
                current_and_complete,
                ..before
            };
            let bad_after = InviteSnapshot {
                guild_id,
                current_and_complete,
                ..after
            };
            assert!(match_invite(GUILD, confirmed, Some(bad_before), Some(after)).is_none());
            assert!(match_invite(GUILD, confirmed, Some(before), Some(bad_after)).is_none());
        }
        assert!(match_invite(GUILD, confirmed, None, Some(after)).is_none());
        assert!(match_invite(GUILD, confirmed, Some(before), None).is_none());
    }

    #[test]
    fn complete_reads_must_strictly_bracket_this_join() {
        let join = confirmed_join();
        let before = snapshot(&[A]);
        let after = later_snapshot(&[USED]);
        let check = |first, last| {
            match_invite(
                GUILD,
                join,
                Some(InviteSnapshot {
                    as_of: first,
                    ..before
                }),
                Some(InviteSnapshot {
                    as_of: last,
                    ..after
                }),
            )
        };
        assert!(check(before.as_of, after.as_of).is_some());
        for (first, last) in [
            (join.joined_at, after.as_of),
            (before.as_of, join.joined_at),
            (after.as_of, before.as_of),
            (after.as_of, after.as_of + TICK),
        ] {
            assert!(check(first, last).is_none());
        }
    }

    #[test]
    fn rejects_missing_replaced_and_duplicate_codes_even_with_one_apparent_match() {
        assert!(compare(&[], &[]).is_none());
        assert!(compare(&[A, B], &[USED]).is_none());
        assert!(compare(&[A], &[USED, B]).is_none());
        let new = InviteUsage {
            invite_code: "new",
            ..B
        };
        assert!(compare(&[A, B], &[USED, new]).is_none());
        let changed = InviteUsage {
            inviter_user_id: A.inviter_user_id,
            ..B
        };
        for duplicate in [B, InviteUsage { uses: 6, ..B }, changed] {
            let original = [A, B, new];
            let updated = [USED, B, new];
            assert!(compare(&[A, B, duplicate], &updated).is_none());
            assert!(compare(&original, &[USED, B, duplicate]).is_none());
            assert!(compare(&[A, B, duplicate], &[USED, B, duplicate]).is_none());
        }
    }

    #[test]
    fn invalid_or_changed_rows_cannot_hide_behind_another_match() {
        for invalid in [
            InviteUsage {
                guild_id: "guild-b",
                ..B
            },
            InviteUsage {
                inviter_user_id: None,
                ..B
            },
            InviteUsage { uses: -1, ..B },
        ] {
            assert!(compare(&[A, invalid], &[USED, invalid]).is_none());
        }
        let changed = InviteUsage {
            inviter_user_id: A.inviter_user_id,
            ..B
        };
        assert!(compare(&[A, B], &[USED, changed]).is_none());
        for inviter_user_id in [None, B.inviter_user_id] {
            let wrong = InviteUsage {
                inviter_user_id,
                ..USED
            };
            assert!(compare(&[A], &[wrong]).is_none());
        }
    }

    #[test]
    fn a_consistently_malformed_key_still_blocks_the_match() {
        for key in ["", "*", "pad ", "a:b", "a\nb"] {
            let bad_code = InviteUsage {
                invite_code: key,
                ..B
            };
            let bad_inviter = InviteUsage {
                inviter_user_id: Some(key),
                ..B
            };
            for invalid in [bad_code, bad_inviter] {
                assert!(compare(&[A, invalid], &[USED, invalid]).is_none());
            }
            let join = MemberJoin {
                guild_id: key,
                ..confirmed_join()
            };
            let original = [InviteUsage { guild_id: key, ..A }];
            let updated = [InviteUsage {
                guild_id: key,
                ..USED
            }];
            let before = InviteSnapshot {
                guild_id: key,
                ..snapshot(&original)
            };
            let after = InviteSnapshot {
                guild_id: key,
                ..later_snapshot(&updated)
            };
            assert!(match_invite(key, join, Some(before), Some(after)).is_none());
        }
    }

    #[test]
    fn rejects_multiple_deltas_resets_and_invalid_counts_without_wrapping() {
        for uses in [4, 6, 7, i32::MIN] {
            assert!(compare(&[A, B], &[USED, InviteUsage { uses, ..B }]).is_none());
        }
        for (old, new, matched) in [
            (0, 0, false),
            (0, 2, false),
            (-1, 0, false),
            (i32::MAX, i32::MIN, false),
            (i32::MAX - 1, i32::MAX, true),
        ] {
            let before = [InviteUsage { uses: old, ..A }];
            let after = [InviteUsage { uses: new, ..A }];
            assert_eq!(compare(&before, &after).is_some(), matched);
        }
    }
}
