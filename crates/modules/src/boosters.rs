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
}
