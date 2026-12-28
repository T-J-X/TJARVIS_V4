//! Offline participation in voting on a contribution or across one chapter.
//! No story text, moderation notes, voter list or individual choices leave
//! the check. It does not score votes, advance a chapter or publish anything.

use std::collections::{HashMap, HashSet};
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
    let mut participants = HashSet::new();
    include_participants(trusted_guild_id, target, as_of, snapshot, &mut participants)?;
    Some(participants.len())
}

/// One chapter in one channel at the trusted evaluation instant.
#[derive(Clone, Copy)]
pub struct ChapterScope<'a> {
    pub guild_id: &'a str,
    pub story_id: &'a str,
    pub chapter_id: &'a str,
    pub channel_id: &'a str,
    pub as_of: SystemTime,
}

/// Count each participant once across the chapter's open contributions.
/// The caller first checks private preview access and pins the complete set
/// of current contributions independently of the reaction batches. Pass
/// None on uncertainty. Use one bounded observation window for all posts.
/// An empty roster cannot establish voting visibility or coverage.
///
/// Recheck the full set on retry. Every post needs its own current evidence,
/// including posts with no additions. The count grants no authority to
/// publish, score votes or advance the chapter.
pub fn preview_chapter_participation(
    trusted: ChapterScope<'_>,
    contributions: Option<&[Contribution<'_>]>,
    snapshots: &[VotingSnapshot<'_>],
) -> Option<usize> {
    let contributions = contributions?;
    if contributions.is_empty() || contributions.len() != snapshots.len() {
        return None;
    }

    // Two revisions of the same message cannot both represent the current post.
    let mut expected = HashMap::new();
    for &target in contributions {
        if target.guild_id != trusted.guild_id
            || target.story_id != trusted.story_id
            || target.chapter_id != trusted.chapter_id
            || target.channel_id != trusted.channel_id
            || expected.insert(target.message_id, target).is_some()
        {
            return None;
        }
    }

    let mut participants = HashSet::new();
    for snapshot in snapshots {
        // Equal lengths and one removal per post require an exact match.
        let target = expected.remove(snapshot.contribution.message_id)?;
        include_participants(
            trusted.guild_id,
            target,
            trusted.as_of,
            snapshot,
            &mut participants,
        )?;
    }
    Some(participants.len())
}

fn include_participants<'a>(
    trusted_guild_id: &str,
    target: Contribution<'_>,
    as_of: SystemTime,
    snapshot: &VotingSnapshot<'a>,
    participants: &mut HashSet<&'a str>,
) -> Option<()> {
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
    Some(())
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

    const CHAPTER: ChapterScope<'static> = ChapterScope {
        guild_id: TARGET.guild_id,
        story_id: TARGET.story_id,
        chapter_id: TARGET.chapter_id,
        channel_id: TARGET.channel_id,
        as_of: UNIX_EPOCH,
    };
    const SECOND: Contribution<'static> = Contribution {
        message_id: "message-2",
        ..TARGET
    };
    const SECOND_EMPTY: VotingSnapshot<'static> = VotingSnapshot {
        contribution: SECOND,
        ..EMPTY
    };
    const ONE: VotingSnapshot<'static> = VotingSnapshot {
        additions: &[VALID],
        ..EMPTY
    };

    fn chapter(rows: &[VotingSnapshot<'_>]) -> Option<usize> {
        preview_chapter_participation(CHAPTER, Some(&[TARGET, SECOND]), rows)
    }

    #[test]
    fn chapter_counts_the_union_of_participants_in_any_post_order() {
        let returning = Reaction {
            contribution: SECOND,
            ..FIRST
        };
        let new = Reaction {
            participant_id: "member-B",
            ..returning
        };
        let checks = [returning, new].map(|reaction| [ReactionCheck { reaction, ..CHECK }]);
        let a = ReactionAdd {
            observed: returning,
            checks: &checks[0],
        };
        let b = ReactionAdd {
            observed: new,
            checks: &checks[1],
        };
        let second = VotingSnapshot {
            additions: &[a, b, a],
            ..SECOND_EMPTY
        };
        assert_eq!(chapter(&[EMPTY, SECOND_EMPTY]), Some(0));
        assert_eq!(chapter(&[ONE, SECOND_EMPTY]), Some(1));
        assert_eq!(chapter(&[ONE, second]), Some(2));
        assert_eq!(chapter(&[second, ONE]), Some(2));
        assert_eq!(
            preview_chapter_participation(CHAPTER, Some(&[SECOND, TARGET]), &[ONE, second]),
            Some(2)
        );
    }

    #[test]
    fn chapter_requires_exact_coverage_with_one_revision_per_message() {
        assert_eq!(preview_chapter_participation(CHAPTER, None, &[ONE]), None);
        assert_eq!(preview_chapter_participation(CHAPTER, Some(&[]), &[]), None);
        assert_eq!(chapter(&[ONE]), None);
        assert_eq!(chapter(&[ONE, ONE]), None);
        assert_eq!(chapter(&[ONE, SECOND_EMPTY, EMPTY]), None);
        let edited = Contribution {
            revision_id: "revision-2",
            ..TARGET
        };
        let unknown = Contribution {
            message_id: "different",
            ..TARGET
        };
        for contribution in [TARGET, edited] {
            let copy = VotingSnapshot {
                contribution,
                ..EMPTY
            };
            assert_eq!(
                preview_chapter_participation(CHAPTER, Some(&[TARGET, contribution]), &[ONE, copy]),
                None
            );
        }
        for contribution in [edited, unknown] {
            let other = VotingSnapshot {
                contribution,
                ..EMPTY
            };
            assert_eq!(chapter(&[other, SECOND_EMPTY]), None);
        }
    }

    #[test]
    fn chapter_excludes_a_foreign_post_even_when_its_checks_agree() {
        for contribution in changed_targets("foreign").into_iter().take(4) {
            let foreign = VotingSnapshot {
                contribution,
                ..EMPTY
            };
            assert_eq!(
                preview_chapter_participation(CHAPTER, Some(&[contribution]), &[foreign]),
                None
            );
        }
    }

    #[test]
    fn chapter_withholds_the_whole_preview_on_an_invalid_second_post() {
        let stale = UNIX_EPOCH + Duration::from_secs(1);
        let repeated = Reaction {
            contribution: SECOND,
            ..FIRST
        };
        let denied = ReactionCheck {
            reaction: repeated,
            participant_eligible: false,
            ..CHECK
        };
        let replay = ReactionAdd {
            observed: repeated,
            checks: &[denied],
        };
        for bad in [
            VotingSnapshot {
                visible_for_voting: false,
                ..SECOND_EMPTY
            },
            VotingSnapshot {
                validated: false,
                ..SECOND_EMPTY
            },
            VotingSnapshot {
                voting_open: false,
                ..SECOND_EMPTY
            },
            VotingSnapshot {
                reactions_intent: false,
                ..SECOND_EMPTY
            },
            VotingSnapshot {
                complete: false,
                ..SECOND_EMPTY
            },
            VotingSnapshot {
                as_of: stale,
                ..SECOND_EMPTY
            },
            VotingSnapshot {
                additions: &[VALID],
                ..SECOND_EMPTY
            },
            VotingSnapshot {
                additions: &[replay],
                ..SECOND_EMPTY
            },
        ] {
            assert_eq!(chapter(&[ONE, bad]), None);
            assert_eq!(chapter(&[bad, ONE]), None);
        }
    }
}
