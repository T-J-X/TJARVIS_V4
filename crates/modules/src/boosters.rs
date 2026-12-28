//! Offline boost transitions for a single guild member.

/// Only direct, unambiguous member observations can be verified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoostEvidence {
    VerifiedActive,
    VerifiedInactive,
    /// Includes missing history and an omitted boost field.
    Unknown,
    Stale,
    Conflicting,
    /// Guild totals, badges and role changes cannot establish member state.
    Indirect,
}

#[derive(Clone, Copy)]
pub struct MemberObservation<'a> {
    pub guild_id: &'a str,
    pub member_id: &'a str,
    pub evidence: BoostEvidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoostTransition {
    Started,
    Ended,
}

/// The caller supplies an independent guild and member scope and the current
/// `GUILD_MEMBERS` intent. Verify freshness and ordering before marking either
/// observation verified. Treat contradictory snapshots of the same update as
/// `BoostEvidence::Conflicting`, even if each is individually well formed.
///
/// Replaying the same pair yields the same evidence. This does not deduplicate
/// delivery or authorize a role change. Removal also requires separate proof
/// that this module granted the perk to this member in this guild.
pub fn classify_transition(
    guild_id: &str,
    member_id: &str,
    has_member_intent: bool,
    prior: MemberObservation<'_>,
    current: MemberObservation<'_>,
) -> Option<BoostTransition> {
    use BoostEvidence::{VerifiedActive, VerifiedInactive};

    if !has_member_intent
        || ![guild_id, member_id]
            .into_iter()
            .all(|id| id != "*" && crate::valid_key_segment(id))
        || [prior, current]
            .into_iter()
            .any(|obs| obs.guild_id != guild_id || obs.member_id != member_id)
    {
        return None;
    }

    match (prior.evidence, current.evidence) {
        (VerifiedInactive, VerifiedActive) => Some(BoostTransition::Started),
        (VerifiedActive, VerifiedInactive) => Some(BoostTransition::Ended),
        _ => None,
    }
}

/// Select the guild, member and configured role independently of both checks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PerkTarget<'a> {
    pub guild_id: &'a str,
    pub member_id: &'a str,
    pub role_id: &'a str,
}

#[derive(Clone, Copy)]
pub struct PerkRoleCheck<'a> {
    pub target: PerkTarget<'a>,
    /// Fresh sync and capability evidence for this membership and role.
    pub current: bool,
    /// Platform-resolved discord.roles.manage for this bot.
    pub can_manage_role: bool,
    /// Excludes managed roles.
    pub role_assignable: bool,
    pub target_position: Option<u32>,
    /// Position of the bot's highest role in this guild.
    pub bot_position: Option<u32>,
}

#[derive(Clone, Copy)]
pub struct PerkGrant<'a> {
    pub target: PerkTarget<'a>,
    /// The exact assignment remains in force. A prior grant cannot prove
    /// ownership after the role was removed and manually reassigned.
    pub current: bool,
    /// Verified grant source. Use None for a manual or unknown source.
    pub module_id: Option<&'a str>,
}

/// Offline role safety check after access validation. Supply complete,
/// independently verified evidence for the selected target at the same
/// evaluation instant, including any manual grants. Pass an empty slice
/// when a source is incomplete.
///
/// A positive result grants no authority, claims no delivery and changes
/// no role. Recheck on every retry, including after permission drift.
#[must_use]
pub fn check_perk_removal(
    target: PerkTarget<'_>,
    has_member_intent: bool,
    prior: MemberObservation<'_>,
    current: MemberObservation<'_>,
    roles: &[PerkRoleCheck<'_>],
    grants: &[PerkGrant<'_>],
) -> bool {
    let ([role], [grant]) = (roles, grants) else {
        return false;
    };
    let transition = classify_transition(
        target.guild_id,
        target.member_id,
        has_member_intent,
        prior,
        current,
    );
    transition == Some(BoostTransition::Ended)
        && crate::valid_key_segment(target.role_id)
        && target.role_id != target.guild_id // The default role has the guild's ID.
        && role.target == target
        && role.current
        && role.can_manage_role
        && role.role_assignable
        && matches!(
            (role.target_position, role.bot_position),
            (Some(position), Some(bot)) if position < bot
        )
        && grant.target == target
        && grant.current
        && grant.module_id == Some("booster-perks")
}

#[cfg(test)]
mod tests {
    use super::{BoostEvidence::*, BoostTransition::*, *};

    const INACTIVE: MemberObservation<'static> = MemberObservation {
        guild_id: "guild-a",
        member_id: "member-a",
        evidence: VerifiedInactive,
    };
    const ACTIVE: MemberObservation<'static> = MemberObservation {
        evidence: VerifiedActive,
        ..INACTIVE
    };

    #[test]
    fn only_changes_with_current_member_intent_qualify() {
        for (prior, current, expected) in [
            (INACTIVE, ACTIVE, Some(Started)),
            (ACTIVE, INACTIVE, Some(Ended)),
            (ACTIVE, ACTIVE, None),
            (INACTIVE, INACTIVE, None),
        ] {
            let classify =
                |intent| classify_transition("guild-a", "member-a", intent, prior, current);
            assert_eq!(classify(true), expected);
            assert_eq!(classify(false), None);
        }
    }

    #[test]
    fn neither_observation_can_rely_on_uncertain_or_indirect_evidence() {
        for evidence in [Unknown, Stale, Conflicting, Indirect] {
            let uncertain = MemberObservation {
                evidence,
                ..INACTIVE
            };
            for other in [ACTIVE, INACTIVE] {
                for (prior, current) in [(uncertain, other), (other, uncertain)] {
                    assert_eq!(
                        classify_transition("guild-a", "member-a", true, prior, current),
                        None
                    );
                }
            }
        }
    }

    #[test]
    fn both_observations_must_match_the_independent_scope() {
        for (guild_id, member_id) in [("guild-b", "member-a"), ("guild-a", "member-b")] {
            let foreign_prior = MemberObservation {
                guild_id,
                member_id,
                ..INACTIVE
            };
            let foreign_current = MemberObservation {
                guild_id,
                member_id,
                ..ACTIVE
            };
            for (prior, current) in [
                (foreign_prior, ACTIVE),
                (INACTIVE, foreign_current),
                (foreign_prior, foreign_current),
            ] {
                assert_eq!(
                    classify_transition("guild-a", "member-a", true, prior, current),
                    None
                );
            }
        }
    }

    #[test]
    fn matching_malformed_identifiers_still_fail_closed() {
        for bad in ["", "*", "id ", "a:b", "a\0b", "a\u{a0}b"] {
            for (guild_id, member_id) in [(bad, "member-a"), ("guild-a", bad)] {
                let prior = MemberObservation {
                    guild_id,
                    member_id,
                    ..ACTIVE
                };
                let current = MemberObservation {
                    guild_id,
                    member_id,
                    ..INACTIVE
                };
                assert_eq!(
                    classify_transition(guild_id, member_id, true, prior, current),
                    None
                );
            }
        }
    }

    const TARGET: PerkTarget<'static> = PerkTarget {
        guild_id: ACTIVE.guild_id,
        member_id: ACTIVE.member_id,
        role_id: "perk",
    };
    const ROLE: PerkRoleCheck<'static> = PerkRoleCheck {
        target: TARGET,
        current: true,
        can_manage_role: true,
        role_assignable: true,
        target_position: Some(4),
        bot_position: Some(5),
    };
    const GRANT: PerkGrant<'static> = PerkGrant {
        target: TARGET,
        current: true,
        module_id: Some("booster-perks"),
    };

    fn at_end(roles: &[PerkRoleCheck<'_>], grants: &[PerkGrant<'_>]) -> bool {
        check_perk_removal(TARGET, true, ACTIVE, INACTIVE, roles, grants)
    }

    #[test]
    fn removal_requires_an_end_and_current_unambiguous_ownership() {
        assert!(at_end(&[ROLE], &[GRANT]));
        let check = |intent, prior, current| {
            check_perk_removal(TARGET, intent, prior, current, &[ROLE], &[GRANT])
        };
        assert!(!check(false, ACTIVE, INACTIVE));
        assert!(!check(true, INACTIVE, ACTIVE));
        assert!(!check(true, INACTIVE, INACTIVE));
        let mut unknown = INACTIVE;
        unknown.evidence = Unknown;
        assert!(!check(true, ACTIVE, unknown));
        let mut other_member = ACTIVE;
        other_member.member_id = "member-b";
        assert!(!check(true, other_member, INACTIVE));

        let mut manual = GRANT;
        manual.module_id = None;
        let mut old = GRANT;
        old.current = false;
        let mut other = GRANT;
        other.module_id = Some("other-module");
        assert!(!at_end(&[ROLE], &[]));
        for grant in [manual, old, other] {
            assert!(!at_end(&[ROLE], &[grant]));
        }
        for pair in [
            [GRANT, GRANT],
            [old, manual],
            [GRANT, manual],
            [manual, GRANT],
        ] {
            assert!(!at_end(&[ROLE], &pair));
        }
    }

    #[test]
    fn ownership_cannot_override_changed_permissions_or_hierarchy() {
        assert!(!at_end(&[], &[GRANT]));
        assert!(!at_end(&[ROLE, ROLE], &[GRANT]));
        let mut stale = ROLE;
        stale.current = false;
        let mut denied = ROLE;
        denied.can_manage_role = false;
        let mut managed = ROLE;
        managed.role_assignable = false;
        for role in [stale, denied, managed] {
            assert!(!at_end(&[role], &[GRANT]));
        }
        for (target_position, bot_position) in [
            (None, Some(5)),
            (Some(4), None),
            (Some(5), Some(5)),
            (Some(6), Some(5)),
        ] {
            let role = PerkRoleCheck {
                target_position,
                bot_position,
                ..ROLE
            };
            assert!(!at_end(&[role], &[GRANT]));
        }
    }

    #[test]
    fn role_and_grant_must_each_match_the_selected_member_and_perk() {
        let mut guild = TARGET;
        guild.guild_id = "guild-b";
        let mut member = TARGET;
        member.member_id = "member-b";
        let mut perk = TARGET;
        perk.role_id = "other";
        for target in [guild, member, perk] {
            let role = PerkRoleCheck { target, ..ROLE };
            let grant = PerkGrant { target, ..GRANT };
            assert!(!at_end(&[role], &[GRANT]));
            assert!(!at_end(&[ROLE], &[grant]));
            assert!(!at_end(&[role], &[grant]));
        }
        for role_id in [TARGET.guild_id, "", "*", "role ", "a:b"] {
            let target = PerkTarget { role_id, ..TARGET };
            let roles = [PerkRoleCheck { target, ..ROLE }];
            let grants = [PerkGrant { target, ..GRANT }];
            assert!(!check_perk_removal(
                target, true, ACTIVE, INACTIVE, &roles, &grants
            ));
        }
    }
}
