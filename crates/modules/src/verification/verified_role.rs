//! Private, offline check of a passed attempt and the configured verified role.
//! The verification workflow separates completing the gate from checking role
//! hierarchy. Neither the attempt nor the join-rate diagnostic proves both.

use std::time::SystemTime;

/// Select the authenticated subject and attempt independently of both checks.
/// Resolve the verified role from current settings, never from client input.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct VerifiedRoleTarget<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub attempt_id: &'a str,
    pub verified_role_id: &'a str,
}

/// Trusted evaluation of the attempt for this target. Omit challenge data,
/// failure reasons and risk scores. The attempt row alone has no role binding.
#[derive(Clone, Copy)]
pub struct AttemptCheck<'a> {
    pub target: VerifiedRoleTarget<'a>,
    pub as_of: SystemTime,
    /// Exact verification_attempts.status value from the high-risk schema.
    pub status: &'a str,
    /// The platform confirms the attempt remains valid for this membership
    /// and current gate. Leave false if expiry or supersession is unresolved.
    pub current_for_member: bool,
}

/// Fresh platform evidence for the same guild, member, attempt and role.
#[derive(Clone, Copy)]
pub struct RoleCheck<'a> {
    pub target: VerifiedRoleTarget<'a>,
    pub as_of: SystemTime,
    /// Live, enabled and entitled for this target under the current settings.
    pub module_authorized: bool,
    pub current_member: bool,
    /// The bot has the platform-resolved discord.roles.manage capability.
    pub can_manage_role: bool,
    /// The synced role is a unique, assignable target, excluding managed roles.
    pub role_assignable: bool,
    pub target_position: Option<u32>,
    /// Position of the bot's highest role in this guild.
    pub bot_position: Option<u32>,
}

/// The caller verifies access before retrieving private metadata. Supply
/// every matching decision from each trusted source at the same evaluation
/// instant, or an empty slice for incomplete evidence. The instant describes
/// the current checks, independent of when the attempt was completed.
///
/// Keep the result private. It grants no authority, consumes no attempt and
/// performs no delivery. Recheck both sources on every retry. Any later write
/// still requires duplicate protection, rate limits and an audit.
#[must_use]
pub fn check_verified_role(
    trusted_guild_id: &str,
    target: VerifiedRoleTarget<'_>,
    now: SystemTime,
    attempts: &[AttemptCheck<'_>],
    roles: &[RoleCheck<'_>],
) -> bool {
    let ([attempt], [role]) = (attempts, roles) else {
        return false;
    };
    target.guild_id == trusted_guild_id
        // Discord uses the guild ID for its default role.
        && target.verified_role_id != trusted_guild_id
        && [
            trusted_guild_id,
            target.user_id,
            target.attempt_id,
            target.verified_role_id,
        ]
        .into_iter()
        .all(|id| id != "*" && crate::valid_key_segment(id))
        && role.target == target
        && role.as_of == now
        && role.module_authorized
        && role.current_member
        && role.can_manage_role
        && role.role_assignable
        && matches!(
            (role.target_position, role.bot_position),
            (Some(verified), Some(bot)) if verified < bot
        )
        && attempt.target == target
        && attempt.as_of == now
        && attempt.current_for_member
        && attempt.status == "passed"
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const TARGET: VerifiedRoleTarget<'static> = VerifiedRoleTarget {
        guild_id: "guild-A",
        user_id: "member-B",
        attempt_id: "attempt-C",
        verified_role_id: "role-D",
    };
    const ATTEMPT: AttemptCheck<'static> = AttemptCheck {
        target: TARGET,
        as_of: UNIX_EPOCH,
        status: "passed",
        current_for_member: true,
    };
    const ROLE: RoleCheck<'static> = RoleCheck {
        target: TARGET,
        as_of: UNIX_EPOCH,
        module_authorized: true,
        current_member: true,
        can_manage_role: true,
        role_assignable: true,
        target_position: Some(4),
        bot_position: Some(5),
    };

    fn check(attempts: &[AttemptCheck<'_>], roles: &[RoleCheck<'_>]) -> bool {
        check_verified_role(TARGET.guild_id, TARGET, UNIX_EPOCH, attempts, roles)
    }

    fn with_matching_evidence(guild: &str, target: VerifiedRoleTarget<'_>) -> bool {
        let attempt = AttemptCheck { target, ..ATTEMPT };
        let role = RoleCheck { target, ..ROLE };
        check_verified_role(guild, target, UNIX_EPOCH, &[attempt], &[role])
    }

    #[test]
    fn only_a_current_pass_matches_the_configured_role() {
        assert!(check(&[ATTEMPT], &[ROLE]));
        for status in [
            "pending",
            "failed",
            "expired",
            "quarantined",
            "Passed",
            "passed ",
            "",
            "unknown",
        ] {
            let attempt = AttemptCheck { status, ..ATTEMPT };
            assert!(!check(&[attempt], &[ROLE]));
        }
        let invalidated = AttemptCheck {
            current_for_member: false,
            ..ATTEMPT
        };
        assert!(!check(&[invalidated], &[ROLE]));
    }

    #[test]
    fn missing_duplicate_or_conflicting_decisions_block_in_either_order() {
        let failed = AttemptCheck {
            status: "failed",
            ..ATTEMPT
        };
        let denied = RoleCheck {
            can_manage_role: false,
            ..ROLE
        };
        assert!(!check(&[], &[ROLE]));
        assert!(!check(&[ATTEMPT], &[]));
        for pair in [[ATTEMPT, ATTEMPT], [ATTEMPT, failed], [failed, ATTEMPT]] {
            assert!(!check(&pair, &[ROLE]));
        }
        for pair in [[ROLE, ROLE], [ROLE, denied], [denied, ROLE]] {
            assert!(!check(&[ATTEMPT], &pair));
        }
    }

    #[test]
    fn a_matching_pair_cannot_override_the_selected_guild_or_target() {
        assert!(!with_matching_evidence("guild-a", TARGET));
        for target in [
            VerifiedRoleTarget {
                guild_id: "guild-a",
                ..TARGET
            },
            VerifiedRoleTarget {
                user_id: "member-b",
                ..TARGET
            },
            VerifiedRoleTarget {
                attempt_id: "attempt-c",
                ..TARGET
            },
            VerifiedRoleTarget {
                verified_role_id: "role-d",
                ..TARGET
            },
        ] {
            let attempt = AttemptCheck { target, ..ATTEMPT };
            let role = RoleCheck { target, ..ROLE };
            assert!(!check(&[attempt], &[ROLE]));
            assert!(!check(&[ATTEMPT], &[role]));
            assert!(!check(&[attempt], &[role]));
        }
    }

    #[test]
    fn invalid_references_and_the_default_role_fail_even_when_sources_agree() {
        for bad in ["", "*", " a", "a ", "a:b", "a\nb", "a\0b", "a\u{a0}b"] {
            for target in [
                VerifiedRoleTarget {
                    guild_id: bad,
                    ..TARGET
                },
                VerifiedRoleTarget {
                    user_id: bad,
                    ..TARGET
                },
                VerifiedRoleTarget {
                    attempt_id: bad,
                    ..TARGET
                },
                VerifiedRoleTarget {
                    verified_role_id: bad,
                    ..TARGET
                },
            ] {
                assert!(!with_matching_evidence(target.guild_id, target));
            }
        }
        let default_role = VerifiedRoleTarget {
            verified_role_id: TARGET.guild_id,
            ..TARGET
        };
        assert!(!with_matching_evidence(TARGET.guild_id, default_role));
    }

    #[test]
    fn retry_requires_fresh_decisions_from_both_sources() {
        let later = UNIX_EPOCH + Duration::from_micros(1);
        let updated_attempt = AttemptCheck {
            as_of: later,
            ..ATTEMPT
        };
        let updated_role = RoleCheck {
            as_of: later,
            ..ROLE
        };
        assert!(!check(&[updated_attempt], &[ROLE]));
        assert!(!check(&[ATTEMPT], &[updated_role]));
        let retry = |attempt, role| {
            check_verified_role(TARGET.guild_id, TARGET, later, &[attempt], &[role])
        };
        assert!(!retry(ATTEMPT, ROLE));
        assert!(!retry(updated_attempt, ROLE));
        assert!(!retry(ATTEMPT, updated_role));
        assert!(retry(updated_attempt, updated_role));
        let moved = RoleCheck {
            target_position: updated_role.bot_position,
            ..updated_role
        };
        assert!(!retry(updated_attempt, moved));
    }

    #[test]
    fn access_membership_and_bot_capability_are_independent() {
        for role in [
            RoleCheck {
                module_authorized: false,
                ..ROLE
            },
            RoleCheck {
                current_member: false,
                ..ROLE
            },
            RoleCheck {
                can_manage_role: false,
                ..ROLE
            },
            RoleCheck {
                role_assignable: false,
                ..ROLE
            },
        ] {
            assert!(!check(&[ATTEMPT], &[role]));
        }
    }

    #[test]
    fn both_positions_must_be_known_and_the_role_strictly_below_the_bot() {
        for (target_position, bot_position, expected) in [
            (Some(4), Some(5), true),
            (Some(5), Some(5), false),
            (Some(6), Some(5), false),
            (Some(4), None, false),
            (None, Some(5), false),
            (None, None, false),
        ] {
            let role = RoleCheck {
                target_position,
                bot_position,
                ..ROLE
            };
            assert_eq!(check(&[ATTEMPT], &[role]), expected);
        }
    }
}
