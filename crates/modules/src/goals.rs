//! Offline member count changes and progress bar previews for one guild goal.
//! No member identifiers, stored counters, reward claims or deliveries.

/// The trusted, current read immediately before the change. Membership may
/// exceed the positive target.
#[derive(Clone, Copy)]
pub struct GoalProgress<'a> {
    pub guild_id: &'a str,
    pub goal_id: &'a str,
    pub current: u64,
    pub target: u64,
}

impl GoalProgress<'_> {
    fn matches_goal(&self, guild_id: &str, goal_id: &str) -> bool {
        crate::valid_key_segment(guild_id)
            && crate::valid_key_segment(goal_id)
            && self.guild_id == guild_id
            && self.goal_id == goal_id
            && self.target > 0
    }
}

/// Preview a member goal after the caller checks current view access. Supply
/// a fresh aggregate for this exact goal or None if the count is uncertain.
/// Only complete segments fill. The text retains the actual count even above
/// target. A full bar alone cannot establish a crossing or authorize a send.
pub fn preview_progress_bar(
    trusted_guild_id: &str,
    trusted_goal_id: &str,
    snapshot: Option<GoalProgress<'_>>,
    segments: u8,
) -> Option<String> {
    let progress = snapshot?;
    if segments == 0 || !progress.matches_goal(trusted_guild_id, trusted_goal_id) {
        return None;
    }

    let GoalProgress {
        current, target, ..
    } = progress;
    // Widen before multiplying. A float can round target - 1 up to target.
    let filled = u128::from(current.min(target)) * u128::from(segments) / u128::from(target);
    let bar: String = (0..segments)
        .map(|i| if u128::from(i) < filled { '█' } else { '░' })
        .collect();
    Some(format!("{bar} {current}/{target}"))
}

#[derive(Clone, Copy)]
pub enum ChangeEvidence {
    /// One independently verified change since this exact progress read.
    VerifiedFresh,
    /// Includes replay of an earlier change, even after a later reversal.
    Duplicate,
    /// Includes stale, conflicting, missing or unordered observations.
    Unknown,
}

/// Both observations must concern the same member. Omitted membership is
/// unknown. A gateway event name or sequence alone cannot establish a change.
#[derive(Clone, Copy)]
pub struct MembershipChange<'a> {
    pub guild_id: &'a str,
    pub goal_id: &'a str,
    pub was_member: Option<bool>,
    pub is_member: Option<bool>,
    pub evidence: ChangeEvidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crossing {
    Up,
    Down,
    SameSide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgressObservation {
    pub current: u64,
    pub crossing: Crossing,
}

/// The caller checks access, routing and member intent, binds the change to
/// the selected goal and verifies freshness independently on each attempt.
/// Pass no prior for a stale, ambiguous or unavailable count.
///
/// A pure calculation cannot consume a change. Repeating the same inputs
/// repeats the observation. Persistence, atomic replay protection, delivery
/// and eligibility for rewards on rejoining remain separate decisions.
pub fn observe_membership(
    trusted_guild_id: &str,
    trusted_goal_id: &str,
    prior: Option<GoalProgress<'_>>,
    change: MembershipChange<'_>,
) -> Option<ProgressObservation> {
    let prior = prior?;
    if !prior.matches_goal(trusted_guild_id, trusted_goal_id)
        || change.guild_id != trusted_guild_id
        || change.goal_id != trusted_goal_id
        || !matches!(change.evidence, ChangeEvidence::VerifiedFresh)
    {
        return None;
    }

    let current = match (change.was_member?, change.is_member?) {
        (false, true) => prior.current.checked_add(1)?,
        (true, false) => prior.current.checked_sub(1)?,
        _ => return None,
    };
    let crossing = match (prior.current >= prior.target, current >= prior.target) {
        (false, true) => Crossing::Up,
        (true, false) => Crossing::Down,
        _ => Crossing::SameSide,
    };
    Some(ProgressObservation { current, crossing })
}

#[cfg(test)]
mod tests {
    use super::{Crossing::*, *};

    const PRIOR: GoalProgress<'static> = GoalProgress {
        guild_id: "guild-a",
        goal_id: "members",
        current: 99,
        target: 100,
    };
    const JOIN: MembershipChange<'static> = MembershipChange {
        guild_id: PRIOR.guild_id,
        goal_id: PRIOR.goal_id,
        was_member: Some(false),
        is_member: Some(true),
        evidence: ChangeEvidence::VerifiedFresh,
    };
    const LEAVE: MembershipChange<'static> = MembershipChange {
        was_member: Some(true),
        is_member: Some(false),
        ..JOIN
    };

    fn observe(
        prior: GoalProgress<'_>,
        change: MembershipChange<'_>,
    ) -> Option<ProgressObservation> {
        observe_membership(PRIOR.guild_id, PRIOR.goal_id, Some(prior), change)
    }

    #[test]
    fn progress_bar_shows_complete_segments_and_the_actual_count() {
        for (current, expected) in [
            (0, "░░░░ 0/100"),
            (24, "░░░░ 24/100"),
            (25, "█░░░ 25/100"),
            (99, "███░ 99/100"),
            (100, "████ 100/100"),
            (101, "████ 101/100"),
        ] {
            let snapshot = GoalProgress { current, ..PRIOR };
            let preview = preview_progress_bar(PRIOR.guild_id, PRIOR.goal_id, Some(snapshot), 4);
            assert_eq!(preview.as_deref(), Some(expected));
        }
    }

    #[test]
    fn progress_bar_stays_one_segment_short_at_the_largest_target_minus_one() {
        let snapshot = GoalProgress {
            current: u64::MAX - 1,
            target: u64::MAX,
            ..PRIOR
        };
        let preview = preview_progress_bar(PRIOR.guild_id, PRIOR.goal_id, Some(snapshot), u8::MAX);
        let expected = format!(
            "{}░ {}/{}",
            "█".repeat(254),
            snapshot.current,
            snapshot.target
        );
        assert_eq!(preview, Some(expected));
    }

    #[test]
    fn progress_bar_requires_a_known_count_and_an_exact_valid_goal() {
        let preview =
            |snapshot, width| preview_progress_bar(PRIOR.guild_id, PRIOR.goal_id, snapshot, width);
        assert_eq!(preview(None, 4), None);
        assert_eq!(preview(Some(PRIOR), 0), None);
        assert_eq!(preview(Some(GoalProgress { target: 0, ..PRIOR }), 4), None);
        for (guild_id, goal_id) in [("guild-b", PRIOR.goal_id), (PRIOR.guild_id, "Members")] {
            let foreign = GoalProgress {
                guild_id,
                goal_id,
                ..PRIOR
            };
            assert_eq!(preview(Some(foreign), 4), None);
        }
    }

    #[test]
    fn crossing_requires_reaching_the_target_or_falling_below_it() {
        for (before, change, current, crossing) in [
            (98, JOIN, 99, SameSide),
            (99, JOIN, 100, Up),
            (100, JOIN, 101, SameSide),
            (101, LEAVE, 100, SameSide),
            (100, LEAVE, 99, Down),
            (99, LEAVE, 98, SameSide),
        ] {
            let prior = GoalProgress {
                current: before,
                ..PRIOR
            };
            assert_eq!(
                observe(prior, change),
                Some(ProgressObservation { current, crossing })
            );
        }
    }

    #[test]
    fn no_delta_for_unknown_or_unchanged_membership() {
        for (was_member, is_member) in [
            (None, None),
            (None, Some(true)),
            (None, Some(false)),
            (Some(true), None),
            (Some(false), None),
            (Some(true), Some(true)),
            (Some(false), Some(false)),
        ] {
            let change = MembershipChange {
                was_member,
                is_member,
                ..JOIN
            };
            assert_eq!(observe(PRIOR, change), None);
        }
        assert_eq!(
            observe_membership(PRIOR.guild_id, PRIOR.goal_id, None, JOIN),
            None
        );
    }

    #[test]
    fn replay_or_uncertainty_blocks_even_a_plausible_crossing() {
        for evidence in [ChangeEvidence::Duplicate, ChangeEvidence::Unknown] {
            for (current, event) in [(99, JOIN), (100, LEAVE)] {
                let prior = GoalProgress { current, ..PRIOR };
                let change = MembershipChange { evidence, ..event };
                assert_eq!(observe(prior, change), None);
            }
        }
    }

    #[test]
    fn neither_input_can_redirect_the_trusted_guild_or_goal() {
        for (guild_id, goal_id) in [("guild-b", "members"), ("guild-a", "Members")] {
            let foreign_prior = GoalProgress {
                guild_id,
                goal_id,
                ..PRIOR
            };
            let foreign_change = MembershipChange {
                guild_id,
                goal_id,
                ..JOIN
            };
            assert_eq!(observe(foreign_prior, JOIN), None);
            assert_eq!(observe(PRIOR, foreign_change), None);
            assert_eq!(observe(foreign_prior, foreign_change), None);
            assert_eq!(
                observe_membership(guild_id, goal_id, Some(foreign_prior), foreign_change),
                Some(ProgressObservation {
                    current: 100,
                    crossing: Up,
                })
            );
        }
    }

    #[test]
    fn invalid_scope_is_rejected_even_when_all_inputs_agree() {
        for bad in ["", "*", " leading", "x:y", "a\0b", "a\u{a0}b"] {
            for (guild_id, goal_id) in [(bad, PRIOR.goal_id), (PRIOR.guild_id, bad)] {
                let prior = GoalProgress {
                    guild_id,
                    goal_id,
                    ..PRIOR
                };
                let change = MembershipChange {
                    guild_id,
                    goal_id,
                    ..JOIN
                };
                assert_eq!(
                    observe_membership(guild_id, goal_id, Some(prior), change),
                    None
                );
                assert_eq!(
                    preview_progress_bar(guild_id, goal_id, Some(prior), 4),
                    None
                );
            }
        }
    }

    #[test]
    fn checked_limits_never_wrap_or_clamp() {
        let low = GoalProgress {
            current: 0,
            target: 1,
            ..PRIOR
        };
        let high = GoalProgress {
            current: u64::MAX,
            target: u64::MAX,
            ..PRIOR
        };
        assert_eq!(observe(low, LEAVE), None);
        assert_eq!(observe(high, JOIN), None);
        assert_eq!(observe(GoalProgress { target: 0, ..PRIOR }, JOIN), None);
        assert_eq!(
            observe(low, JOIN),
            Some(ProgressObservation {
                current: 1,
                crossing: Up,
            })
        );
        assert_eq!(
            observe(high, LEAVE),
            Some(ProgressObservation {
                current: u64::MAX - 1,
                crossing: Down,
            })
        );
    }
}
