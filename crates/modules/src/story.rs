//! Offline participation in voting on one validated chapter contribution.
//! No story text, moderation notes, voter list or individual choices leave
//! the check. It does not score votes, advance a chapter or publish anything.

use std::collections::HashSet;
use std::time::SystemTime;

/// The caller pins the exact chapter and contribution independently of the
/// reactions. The opaque revision reference must change on edits.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Contribution<'a> {
    pub guild_id: &'a str,
    pub story_id: &'a str,
    pub chapter_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    pub revision_id: &'a str,
}

/// Minimal projection of an admitted MESSAGE_REACTION_ADD. Resolve the
/// revision and reaction reference unambiguously before supplying this row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Reaction<'a> {
    pub contribution: Contribution<'a>,
    pub participant_id: &'a str,
    pub reaction_ref: &'a str,
}

/// Independent evidence for this participant and exact reaction. The caller
/// resolves eligibility and accepted choices without trusting event claims.
#[derive(Clone, Copy)]
pub struct ReactionCheck<'a> {
    pub reaction: Reaction<'a>,
    pub as_of: SystemTime,
    pub participant_eligible: bool,
    pub reaction_accepted: bool,
}

#[derive(Clone, Copy)]
pub struct ReactionAdd<'a> {
    pub observed: Reaction<'a>,
    pub checks: &'a [ReactionCheck<'a>],
}

/// Current evidence for one caller-bounded batch. Moderation-only drafts
/// cannot establish visibility for voting. Confirm GUILD_MESSAGE_REACTIONS
/// separately from uninterrupted coverage for the batch.
#[derive(Clone, Copy)]
pub struct VotingSnapshot<'a> {
    pub contribution: Contribution<'a>,
    pub as_of: SystemTime,
    pub validated: bool,
    pub visible_for_voting: bool,
    pub voting_open: bool,
    pub reactions_intent: bool,
    pub complete: bool,
    pub additions: &'a [ReactionAdd<'a>],
}

fn concrete(id: &str) -> bool {
    !id.contains('*') && crate::valid_key_segment(id)
}

/// After platform access and routing checks, supply all current matches.
/// On uncertainty mark the relevant check false or supply an empty set
/// of checks. Never omit unresolved additions. Refresh all sources on retry.
/// A single unresolved row invalidates the batch, even on replay. The count
/// describes distinct participants in these additions only. Overlapping
/// batches cannot be added together and removals are outside this check.
pub fn count_participants(
    trusted_guild_id: &str,
    target: Contribution<'_>,
    as_of: SystemTime,
    snapshots: &[VotingSnapshot<'_>],
) -> Option<usize> {
    let [snapshot] = snapshots else {
        return None;
    };
    if trusted_guild_id != target.guild_id
        || ![
            target.guild_id,
            target.story_id,
            target.chapter_id,
            target.channel_id,
            target.message_id,
            target.revision_id,
        ]
        .into_iter()
        .all(concrete)
        || snapshot.contribution != target
        || snapshot.as_of != as_of
        || !snapshot.validated
        || !snapshot.visible_for_voting
        || !snapshot.voting_open
        || !snapshot.reactions_intent
        || !snapshot.complete
    {
        return None;
    }

    let mut participants = HashSet::new();
    for addition in snapshot.additions {
        let [check] = addition.checks else {
            return None;
        };
        let observed = addition.observed;
        if observed.contribution != target
            || !concrete(observed.participant_id)
            || !concrete(observed.reaction_ref)
            || check.reaction != observed
            || check.as_of != as_of
            || !check.participant_eligible
            || !check.reaction_accepted
        {
            return None;
        }
        participants.insert(observed.participant_id);
    }
    Some(participants.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const TARGET: Contribution<'static> = Contribution {
        guild_id: "guild-A",
        story_id: "story",
        chapter_id: "chapter",
        channel_id: "channel",
        message_id: "message",
        revision_id: "revision-1",
    };
    const FIRST: Reaction<'static> = Reaction {
        contribution: TARGET,
        participant_id: "member-A",
        reaction_ref: "choice-1",
    };
    const CHECK: ReactionCheck<'static> = ReactionCheck {
        reaction: FIRST,
        as_of: UNIX_EPOCH,
        participant_eligible: true,
        reaction_accepted: true,
    };
    const VALID: ReactionAdd<'static> = ReactionAdd {
        observed: FIRST,
        checks: &[CHECK],
    };
    const EMPTY: VotingSnapshot<'static> = VotingSnapshot {
        contribution: TARGET,
        as_of: UNIX_EPOCH,
        validated: true,
        visible_for_voting: true,
        voting_open: true,
        reactions_intent: true,
        complete: true,
        additions: &[],
    };

    fn count(rows: &[ReactionAdd<'_>]) -> Option<usize> {
        let snapshot = VotingSnapshot {
            additions: rows,
            ..EMPTY
        };
        count_participants(TARGET.guild_id, TARGET, UNIX_EPOCH, &[snapshot])
    }

    fn changed_targets(value: &str) -> [Contribution<'_>; 6] {
        [
            Contribution {
                guild_id: value,
                ..TARGET
            },
            Contribution {
                story_id: value,
                ..TARGET
            },
            Contribution {
                chapter_id: value,
                ..TARGET
            },
            Contribution {
                channel_id: value,
                ..TARGET
            },
            Contribution {
                message_id: value,
                ..TARGET
            },
            Contribution {
                revision_id: value,
                ..TARGET
            },
        ]
    }

    #[test]
    fn replays_and_multiple_choices_do_not_create_more_participants() {
        let alternative = Reaction {
            reaction_ref: "choice-2",
            ..FIRST
        };
        let other = Reaction {
            participant_id: "member-a",
            ..FIRST
        };
        let checks = [alternative, other].map(|reaction| [ReactionCheck { reaction, ..CHECK }]);
        let second = ReactionAdd {
            observed: alternative,
            checks: &checks[0],
        };
        let third = ReactionAdd {
            observed: other,
            checks: &checks[1],
        };
        assert_eq!(count(&[VALID, VALID, second]), Some(1));
        assert_eq!(count(&[third, second, third, VALID]), Some(2));
    }

    #[test]
    fn zero_needs_one_complete_visible_and_validated_open_contribution() {
        let evaluate = |rows: &[VotingSnapshot<'_>]| {
            count_participants(TARGET.guild_id, TARGET, UNIX_EPOCH, rows)
        };
        assert_eq!(evaluate(&[EMPTY]), Some(0));
        assert_eq!(evaluate(&[]), None);
        assert_eq!(evaluate(&[EMPTY, EMPTY]), None);
        for invalid in [
            VotingSnapshot {
                validated: false,
                ..EMPTY
            },
            VotingSnapshot {
                visible_for_voting: false,
                ..EMPTY
            },
            VotingSnapshot {
                voting_open: false,
                ..EMPTY
            },
            VotingSnapshot {
                reactions_intent: false,
                ..EMPTY
            },
            VotingSnapshot {
                complete: false,
                ..EMPTY
            },
        ] {
            assert_eq!(evaluate(&[invalid]), None);
            assert_eq!(
                evaluate(&[VotingSnapshot {
                    additions: &[VALID],
                    ..invalid
                }]),
                None
            );
            assert_eq!(evaluate(&[invalid, EMPTY]), None);
            assert_eq!(evaluate(&[EMPTY, invalid]), None);
        }
    }

    #[test]
    fn votes_cannot_follow_a_changed_chapter_message_or_revision() {
        assert_eq!(
            count_participants("guild-a", TARGET, UNIX_EPOCH, &[EMPTY]),
            None
        );
        for contribution in changed_targets("other") {
            let snapshot = VotingSnapshot {
                contribution,
                ..EMPTY
            };
            assert_eq!(
                count_participants(TARGET.guild_id, TARGET, UNIX_EPOCH, &[snapshot]),
                None
            );
            let observed = Reaction {
                contribution,
                ..FIRST
            };
            let checks = [ReactionCheck {
                reaction: observed,
                ..CHECK
            }];
            assert_eq!(
                count(&[ReactionAdd {
                    observed,
                    checks: &checks
                }]),
                None
            );
            assert_eq!(
                count(&[ReactionAdd {
                    checks: &checks,
                    ..VALID
                }]),
                None
            );
        }
    }

    #[test]
    fn a_replay_cannot_hide_missing_conflicting_or_foreign_checks() {
        for invalid in [
            ReactionCheck {
                participant_eligible: false,
                ..CHECK
            },
            ReactionCheck {
                reaction_accepted: false,
                ..CHECK
            },
            ReactionCheck {
                reaction: Reaction {
                    participant_id: "other",
                    ..FIRST
                },
                ..CHECK
            },
            ReactionCheck {
                reaction: Reaction {
                    reaction_ref: "other",
                    ..FIRST
                },
                ..CHECK
            },
        ] {
            for checks in [
                &[][..],
                &[CHECK, CHECK],
                &[invalid],
                &[CHECK, invalid],
                &[invalid, CHECK],
            ] {
                let replay = ReactionAdd { checks, ..VALID };
                assert_eq!(count(&[VALID, replay]), None);
                assert_eq!(count(&[replay, VALID]), None);
            }
        }
    }

    #[test]
    fn retry_rechecks_both_sources_at_the_trusted_instant() {
        let tick = Duration::from_secs(1);
        for as_of in [UNIX_EPOCH - tick, UNIX_EPOCH + tick] {
            let stale = VotingSnapshot { as_of, ..EMPTY };
            assert_eq!(
                count_participants(TARGET.guild_id, TARGET, UNIX_EPOCH, &[stale]),
                None
            );
            let checks = [ReactionCheck { as_of, ..CHECK }];
            let row = ReactionAdd {
                checks: &checks,
                ..VALID
            };
            assert_eq!(count(&[row]), None);
            let current = VotingSnapshot {
                additions: &[row],
                ..stale
            };
            assert_eq!(
                count_participants(TARGET.guild_id, TARGET, as_of, &[current]),
                Some(1)
            );
        }
    }

    #[test]
    fn matching_malformed_identifiers_still_fail_closed() {
        for bad in ["", "*", "a*b", "a:b", " a", "a b", "a\0b", "a\u{a0}b"] {
            for contribution in changed_targets(bad) {
                let snapshot = VotingSnapshot {
                    contribution,
                    ..EMPTY
                };
                assert_eq!(
                    count_participants(
                        contribution.guild_id,
                        contribution,
                        UNIX_EPOCH,
                        &[snapshot]
                    ),
                    None
                );
            }
            for observed in [
                Reaction {
                    participant_id: bad,
                    ..FIRST
                },
                Reaction {
                    reaction_ref: bad,
                    ..FIRST
                },
            ] {
                let checks = [ReactionCheck {
                    reaction: observed,
                    ..CHECK
                }];
                assert_eq!(
                    count(&[ReactionAdd {
                        observed,
                        checks: &checks
                    }]),
                    None
                );
            }
        }
    }
}
