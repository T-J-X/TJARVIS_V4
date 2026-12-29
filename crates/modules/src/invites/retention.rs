//! Private timing comparison for an independently recorded invite attribution.
//! A usage candidate alone cannot establish the attribution or membership.

use std::time::SystemTime;

/// Identify one continuous membership. A rejoin starts a different interval.
/// Withhold evidence if the original join cannot be resolved unambiguously.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Membership<'a> {
    pub guild_id: &'a str,
    pub joined_user_id: &'a str,
    pub joined_at: SystemTime,
}

/// Pin the original attribution and membership independently of the reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RetentionTarget<'a> {
    pub membership: Membership<'a>,
    pub attribution_id: &'a str,
}

/// Current projection of the stored deadline. The caller must independently
/// bind the record to its actual join. Row creation time cannot prove this.
#[derive(Clone, Copy)]
pub struct RecordedRetention<'a> {
    pub target: RetentionTarget<'a>,
    pub as_of: SystemTime,
    pub retention_until: Option<SystemTime>,
}

/// Independently confirmed departure for this exact membership. Preserve the
/// original departure time even if the observation is refreshed much later.
#[derive(Clone, Copy)]
pub struct Departure<'a> {
    pub membership: Membership<'a>,
    pub as_of: SystemTime,
    pub left_at: SystemTime,
}

/// Compare a confirmed departure with the recorded retention deadline.
/// The caller verifies authority before any private read. Supply complete
/// results for this target at the trusted evaluation instant on every retry.
/// Preserve duplicates and pass an empty slice for any uncertain binding,
/// incomplete history or incomparable clocks.
///
/// A departure exactly at the deadline returns Some(false) because the
/// comparison is strict. None means no comparison was possible. Neither
/// result establishes retention, fraud, verification, credit or reversal.
pub fn departure_before_retention(
    trusted_guild_id: &str,
    target: RetentionTarget<'_>,
    now: SystemTime,
    records: &[RecordedRetention<'_>],
    departures: &[Departure<'_>],
) -> Option<bool> {
    let ([record], [departure]) = (records, departures) else {
        return None;
    };
    let membership = target.membership;
    let deadline = record.retention_until?;
    if membership.guild_id != trusted_guild_id
        || ![
            trusted_guild_id,
            membership.joined_user_id,
            target.attribution_id,
        ]
        .into_iter()
        .all(super::concrete)
        || record.target != target
        || departure.membership != membership
        || record.as_of != now
        || departure.as_of != now
        || deadline <= membership.joined_at
        || departure.left_at <= membership.joined_at
        || departure.left_at > now
    {
        return None;
    }

    Some(departure.left_at < deadline)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const GUILD: &str = "guild-a";

    fn at(tick: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_micros(tick)
    }

    fn example() -> (
        RetentionTarget<'static>,
        RecordedRetention<'static>,
        Departure<'static>,
    ) {
        let membership = Membership {
            guild_id: GUILD,
            joined_user_id: "member-a",
            joined_at: at(10),
        };
        let target = RetentionTarget {
            membership,
            attribution_id: "record-a",
        };
        let record = RecordedRetention {
            target,
            as_of: at(30),
            retention_until: Some(at(20)),
        };
        let departure = Departure {
            membership,
            as_of: at(30),
            left_at: at(19),
        };
        (target, record, departure)
    }

    #[test]
    fn compares_the_actual_departure_even_when_processing_is_delayed() {
        let (target, record, mut departure) = example();
        for (tick, expected) in [(19, true), (20, false), (21, false), (30, false)] {
            departure.left_at = at(tick);
            let result = departure_before_retention(GUILD, target, at(30), &[record], &[departure]);
            assert_eq!(result, Some(expected));
        }
    }

    #[test]
    fn refreshing_evidence_preserves_the_original_departure_and_deadline() {
        let (target, mut record, mut departure) = example();
        let check = |now, r, d| departure_before_retention(GUILD, target, now, &[r], &[d]);
        assert_eq!(check(at(30), record, departure), Some(true));
        assert_eq!(check(at(31), record, departure), None);
        record.as_of = at(31);
        assert_eq!(check(at(31), record, departure), None);
        assert_eq!(check(at(30), record, departure), None);
        departure.as_of = at(31);
        assert_eq!(check(at(31), record, departure), Some(true));
        // An observed departure may also precede a still-future deadline.
        record.as_of = at(19);
        departure.as_of = at(19);
        assert_eq!(check(at(19), record, departure), Some(true));
    }

    #[test]
    fn rejects_absent_or_ambiguous_reads_and_missing_deadlines() {
        let (target, r, d) = example();
        let check = |records: &[RecordedRetention<'_>], departures: &[Departure<'_>]| {
            departure_before_retention(GUILD, target, at(30), records, departures)
        };
        assert_eq!(check(&[], &[d]), None);
        assert_eq!(check(&[r], &[]), None);
        assert_eq!(check(&[r, r], &[d]), None);
        assert_eq!(check(&[r], &[d, d]), None);
        let other = Departure {
            left_at: at(22),
            ..d
        };
        assert_eq!(check(&[r], &[other, d]), None);
        assert_eq!(check(&[r], &[d, other]), None);
        for retention_until in [None, Some(at(9)), Some(at(10))] {
            let invalid = RecordedRetention {
                retention_until,
                ..r
            };
            assert_eq!(check(&[invalid], &[d]), None);
        }
        for left_at in [at(9), at(10), at(31)] {
            assert_eq!(check(&[r], &[Departure { left_at, ..d }]), None);
        }
    }

    #[test]
    fn another_guild_member_join_or_attribution_cannot_supply_evidence() {
        let (target, record, departure) = example();
        let check =
            |guild: &str, r, d| departure_before_retention(guild, target, at(30), &[r], &[d]);
        assert_eq!(check("guild-b", record, departure), None);
        let replaced = RetentionTarget {
            attribution_id: "record-b",
            ..target
        };
        let wrong_record = RecordedRetention {
            target: replaced,
            ..record
        };
        assert_eq!(check(GUILD, wrong_record, departure), None);
        let original = target.membership;
        for membership in [
            Membership {
                guild_id: "guild-b",
                ..original
            },
            Membership {
                joined_user_id: "member-b",
                ..original
            },
            Membership {
                joined_at: at(11),
                ..original
            },
        ] {
            let other_record = RecordedRetention {
                target: RetentionTarget {
                    membership,
                    ..target
                },
                ..record
            };
            let other_departure = Departure {
                membership,
                ..departure
            };
            assert_eq!(check(GUILD, other_record, departure), None);
            assert_eq!(check(GUILD, record, other_departure), None);
            assert_eq!(check(GUILD, other_record, other_departure), None);
        }
    }

    #[test]
    fn invalid_identifiers_cannot_match_even_when_all_reads_agree() {
        let (target, record, departure) = example();
        for invalid in ["", "*", "pad ", "a:b", "a\nb"] {
            let original = target.membership;
            for (membership, attribution_id) in [
                (
                    Membership {
                        guild_id: invalid,
                        ..original
                    },
                    target.attribution_id,
                ),
                (
                    Membership {
                        joined_user_id: invalid,
                        ..original
                    },
                    target.attribution_id,
                ),
                (original, invalid),
            ] {
                let invalid_target = RetentionTarget {
                    membership,
                    attribution_id,
                };
                let r = RecordedRetention {
                    target: invalid_target,
                    ..record
                };
                let d = Departure {
                    membership,
                    ..departure
                };
                let check = departure_before_retention(
                    membership.guild_id,
                    invalid_target,
                    at(30),
                    &[r],
                    &[d],
                );
                assert_eq!(check, None);
            }
        }
    }
}
