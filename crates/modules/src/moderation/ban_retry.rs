//! Private, offline comparison of an original ban with its recorded case.
//! No case lookup, reservation, audit emission or delivery occurs here.

use super::{case_links::CaseIdentity, preflight_ban, BanCase, BanCheck};

/// Minimal projection from an independently authorized read. Omit reasons,
/// staff identities and content. The stored key contains personal identifiers.
#[derive(Clone, Copy)]
pub struct RecordedCase<'a> {
    pub identity: CaseIdentity<'a>,
    pub action: &'a str,
    pub idempotency_key: &'a str,
    /// False if the caller cannot confirm a complete, current read.
    pub current_and_complete: bool,
}

/// Supply the original identity independently of the read and obtain a fresh
/// platform check on each retry. A match confirms consistency only. Neither
/// result authorizes a new attempt or proves that delivery occurred.
#[must_use]
pub fn matches_recorded_ban(
    trusted_guild_id: &str,
    original: CaseIdentity<'_>,
    check: Option<BanCheck<'_>>,
    records: &[RecordedCase<'_>],
) -> bool {
    let [record] = records else {
        return false;
    };
    // The key omits the guild's signed BIGINT case number. Compare it exactly.
    if !record.current_and_complete
        || record.identity.case_number != original.case_number
        || record.identity.guild_id != original.guild_id
        || record.identity.target_user_id != original.target_user_id
        || record.identity.case_id != original.case_id
        || record.action != "ban"
    {
        return false;
    }

    let case = BanCase {
        guild_id: original.guild_id,
        target_user_id: original.target_user_id,
        case_id: original.case_id,
    };
    preflight_ban(trusted_guild_id, case, check)
        .is_ok_and(|plan| record.idempotency_key == plan.idempotency_key())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moderation::{BanCapability, TargetRole};

    const ORIGINAL: CaseIdentity<'static> = CaseIdentity {
        guild_id: "guild-A",
        target_user_id: "target-X",
        case_id: "case-A",
        case_number: 17,
    };
    const CHECK: BanCheck<'static> = BanCheck {
        guild_id: "guild-A",
        target_user_id: "target-X",
        ban_capability: BanCapability::Granted,
        target_role: TargetRole::BelowBot,
    };
    const RECORD: RecordedCase<'static> = RecordedCase {
        identity: ORIGINAL,
        action: "ban",
        idempotency_key: "moderation:guild-A:ban:target-X:case-A",
        current_and_complete: true,
    };

    fn matches(records: &[RecordedCase<'_>]) -> bool {
        matches_recorded_ban("guild-A", ORIGINAL, Some(CHECK), records)
    }

    #[test]
    fn exactly_one_current_complete_record_is_required() {
        let stale = RecordedCase {
            current_and_complete: false,
            ..RECORD
        };
        assert!(matches(&[RECORD]));
        assert!(!matches(&[]));
        assert!(!matches(&[stale]));
        assert!(!matches(&[RECORD, RECORD]));
        assert!(!matches(&[RECORD, stale]));
        assert!(!matches(&[stale, RECORD]));
    }

    #[test]
    fn an_exact_key_cannot_mask_a_different_case_or_action() {
        for identity in [
            CaseIdentity {
                guild_id: "guild-a",
                ..ORIGINAL
            },
            CaseIdentity {
                target_user_id: "target-x",
                ..ORIGINAL
            },
            CaseIdentity {
                case_id: "case-a",
                ..ORIGINAL
            },
            CaseIdentity {
                case_number: 18,
                ..ORIGINAL
            },
        ] {
            assert!(!matches(&[RecordedCase { identity, ..RECORD }]));
        }
        for action in ["", "Ban", "ban ", "tempban", "warn"] {
            assert!(!matches(&[RecordedCase { action, ..RECORD }]));
        }
        for idempotency_key in [
            "",
            "moderation:guild-A:ban:target-X:case-A ",
            "moderation:guild-A:ban:target-X:case-a",
            "moderation:guild-A:tempban:target-X:case-A",
        ] {
            assert!(!matches(&[RecordedCase {
                idempotency_key,
                ..RECORD
            }]));
        }
    }

    #[test]
    fn signed_case_numbers_must_match_exactly_even_at_the_limits() {
        let numbers = [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX];
        for expected in numbers {
            let original = CaseIdentity {
                case_number: expected,
                ..ORIGINAL
            };
            for observed in numbers {
                let identity = CaseIdentity {
                    case_number: observed,
                    ..ORIGINAL
                };
                let row = RecordedCase { identity, ..RECORD };
                assert_eq!(
                    matches_recorded_ban("guild-A", original, Some(CHECK), &[row]),
                    expected == observed
                );
            }
        }
    }

    #[test]
    fn agreement_cannot_validate_a_malformed_case_id() {
        let identity = CaseIdentity {
            case_id: "*",
            ..ORIGINAL
        };
        let row = RecordedCase {
            identity,
            idempotency_key: "moderation:guild-A:ban:target-X:*",
            ..RECORD
        };
        assert!(!matches_recorded_ban(
            "guild-A",
            identity,
            Some(CHECK),
            &[row]
        ));
    }

    #[test]
    fn a_matching_record_cannot_replace_independent_scope_and_a_fresh_check() {
        assert!(!matches_recorded_ban(
            "guild-a",
            ORIGINAL,
            Some(CHECK),
            &[RECORD]
        ));
        for check in [
            None,
            Some(BanCheck {
                guild_id: "guild-a",
                ..CHECK
            }),
            Some(BanCheck {
                target_user_id: "target-x",
                ..CHECK
            }),
            Some(BanCheck {
                ban_capability: BanCapability::Denied,
                ..CHECK
            }),
            Some(BanCheck {
                target_role: TargetRole::EqualToBot,
                ..CHECK
            }),
        ] {
            assert!(!matches_recorded_ban("guild-A", ORIGINAL, check, &[RECORD]));
        }
    }
}
