//! Offline checks for a proposed ban, private case history and content readiness.
//! The caller supplies trusted scope, canonical IDs and a current platform check.
//! This module cannot authorize a caller, reserve a key, write an audit or ban anyone.

pub mod ban_retry;
pub mod case_links;
pub mod content_check;
pub mod infraction_window;
pub mod mentions;

use std::fmt;

/// The same case ID must be reused on retries.
#[derive(Clone, Copy)]
pub struct BanCase<'a> {
    pub guild_id: &'a str,
    pub target_user_id: &'a str,
    pub case_id: &'a str,
}

impl fmt::Debug for BanCase<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BanCase([redacted])")
    }
}

/// Only a platform decision specific to banning this target can supply Granted.
/// A general moderation capability is insufficient.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BanCapability {
    Missing,
    Denied,
    Granted,
}

/// The platform compares the target's highest role with the bot's highest role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetRole {
    Unknown,
    BelowBot,
    EqualToBot,
    AboveBot,
}

#[derive(Clone, Copy)]
pub struct BanCheck<'a> {
    pub guild_id: &'a str,
    pub target_user_id: &'a str,
    pub ban_capability: BanCapability,
    pub target_role: TargetRole,
}

impl fmt::Debug for BanCheck<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BanCheck([redacted])")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BanBlock {
    InvalidKeySegment,
    MissingCheck,
    ScopeMismatch,
    BanCapabilityRequired,
    HierarchyRequired,
}

#[derive(PartialEq, Eq)]
pub struct BanPreflight {
    idempotency_key: String,
}

impl fmt::Debug for BanPreflight {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BanPreflight([redacted])")
    }
}

impl BanPreflight {
    /// Contains personal identifiers. Keep out of logs and audit metadata.
    pub fn idempotency_key(&self) -> &str {
        &self.idempotency_key
    }

    /// Required event name for the eventual action. No event has been emitted.
    pub fn audit_event_name(&self) -> &'static str {
        "moderation.action_created"
    }
}

/// Prepare the delivery key and audit requirement for an exact guild and target.
/// Duplicate suppression still requires durable coordination by the caller.
pub fn preflight_ban(
    trusted_guild_id: &str,
    case: BanCase<'_>,
    check: Option<BanCheck<'_>>,
) -> Result<BanPreflight, BanBlock> {
    let BanCase {
        guild_id,
        target_user_id,
        case_id,
    } = case;
    if ![guild_id, target_user_id, case_id]
        .into_iter()
        .all(crate::valid_key_segment)
    {
        return Err(BanBlock::InvalidKeySegment);
    }
    let check = check.ok_or(BanBlock::MissingCheck)?;
    if guild_id != trusted_guild_id
        || check.guild_id != trusted_guild_id
        || check.target_user_id != target_user_id
    {
        return Err(BanBlock::ScopeMismatch);
    }
    if check.ban_capability != BanCapability::Granted {
        return Err(BanBlock::BanCapabilityRequired);
    }
    if check.target_role != TargetRole::BelowBot {
        return Err(BanBlock::HierarchyRequired);
    }
    Ok(BanPreflight {
        idempotency_key: format!("moderation:{guild_id}:ban:{target_user_id}:{case_id}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASE: BanCase<'static> = BanCase {
        guild_id: "Guild-A",
        target_user_id: "Target-X",
        case_id: "Case-01",
    };
    const CHECK: BanCheck<'static> = BanCheck {
        guild_id: "Guild-A",
        target_user_id: "Target-X",
        ban_capability: BanCapability::Granted,
        target_role: TargetRole::BelowBot,
    };

    fn matching_check(case: BanCase<'_>) -> Result<BanPreflight, BanBlock> {
        let check = BanCheck {
            guild_id: case.guild_id,
            target_user_id: case.target_user_id,
            ..CHECK
        };
        preflight_ban(case.guild_id, case, Some(check))
    }

    #[test]
    fn retries_preserve_the_exact_ban_key_and_audit_requirement() {
        let plan = preflight_ban("Guild-A", CASE, Some(CHECK)).unwrap();
        assert_eq!(plan.audit_event_name(), "moderation.action_created");
        assert_eq!(
            plan.idempotency_key(),
            "moderation:Guild-A:ban:Target-X:Case-01"
        );
        assert_eq!(matching_check(CASE).unwrap(), plan);
        for other in [
            BanCase {
                guild_id: "guild-a",
                ..CASE
            },
            BanCase {
                target_user_id: "target-x",
                ..CASE
            },
            BanCase {
                case_id: "case-01",
                ..CASE
            },
        ] {
            assert_ne!(matching_check(other).unwrap(), plan);
        }
    }

    #[test]
    fn guild_and_target_must_match_independently() {
        let wrong_guild = BanCheck {
            guild_id: "guild-a",
            ..CHECK
        };
        let wrong_target = BanCheck {
            target_user_id: "target-x",
            ..CHECK
        };
        for (trusted, check) in [
            ("guild-a", CHECK),
            ("Guild-A", wrong_guild),
            ("guild-a", wrong_guild),
            ("Guild-A", wrong_target),
        ] {
            assert_eq!(
                preflight_ban(trusted, CASE, Some(check)),
                Err(BanBlock::ScopeMismatch)
            );
        }
    }

    #[test]
    fn only_an_explicit_ban_grant_and_a_strictly_lower_target_pass() {
        use BanCapability::{Denied, Granted, Missing};
        use TargetRole::{AboveBot, BelowBot, EqualToBot, Unknown};

        assert_eq!(
            preflight_ban("Guild-A", CASE, None),
            Err(BanBlock::MissingCheck)
        );
        for ban_capability in [Missing, Denied, Granted] {
            for target_role in [Unknown, BelowBot, EqualToBot, AboveBot] {
                let check = BanCheck {
                    ban_capability,
                    target_role,
                    ..CHECK
                };
                let result = preflight_ban("Guild-A", CASE, Some(check));
                match (ban_capability, target_role) {
                    (Granted, BelowBot) => assert!(result.is_ok()),
                    (Granted, _) => assert_eq!(result, Err(BanBlock::HierarchyRequired)),
                    _ => assert_eq!(result, Err(BanBlock::BanCapabilityRequired)),
                }
            }
        }
    }

    #[test]
    fn matching_scope_cannot_rescue_a_malformed_key_segment() {
        for bad in [
            "",
            " a",
            "a ",
            "a b",
            "a:b",
            "a\tb",
            "a\u{2003}b",
            "a\0b",
            "a\u{7f}b",
        ] {
            for case in [
                BanCase {
                    guild_id: bad,
                    ..CASE
                },
                BanCase {
                    target_user_id: bad,
                    ..CASE
                },
                BanCase {
                    case_id: bad,
                    ..CASE
                },
            ] {
                assert_eq!(matching_check(case), Err(BanBlock::InvalidKeySegment));
            }
        }
    }

    #[test]
    fn debug_omits_case_check_and_key_identifiers() {
        let plan = matching_check(CASE).unwrap();
        assert_eq!(format!("{CASE:?}"), "BanCase([redacted])");
        assert_eq!(format!("{CHECK:?}"), "BanCheck([redacted])");
        assert_eq!(format!("{plan:#?}"), "BanPreflight([redacted])");
    }
}
