//! Offline reaction-role reference checks for Server Management.
//! Recheck after channel or role changes (sync 03, health 20 and 22).
//! A resolved choice can be compared with a current reference review.
//! This neither processes gateway reactions nor grants roles.

pub mod reaction_choice;

use std::collections::BTreeMap;

/// One configured pair. Keep the original order so diagnostics can identify
/// affected choices without returning Discord IDs, names or message content.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ReactionRoleRef<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub role_id: &'a str,
}

#[derive(Clone, Copy)]
pub struct ChannelCheck<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    /// Positive platform confirmation of access to this exact channel.
    pub accessible: bool,
}

#[derive(Clone, Copy)]
pub struct RoleCheck<'a> {
    pub guild_id: &'a str,
    pub role_id: &'a str,
    pub position: Option<u32>,
    /// Excludes managed roles. Hierarchy and bot capability are checked separately.
    pub manually_assignable: bool,
}

/// One authoritative guild read. Preserve duplicate rows for validation.
/// Do not mark this current while a role or channel refresh is outstanding.
#[derive(Clone, Copy)]
pub struct ReactionRoleSync<'a> {
    pub guild_id: &'a str,
    pub current_and_complete: bool,
    /// Positive platform confirmation of discord.roles.manage for the bot.
    pub can_manage_roles: bool,
    pub bot_position: Option<u32>,
    pub channels: &'a [ChannelCheck<'a>],
    pub roles: &'a [RoleCheck<'a>],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReactionRoleIssue {
    MissingChannel,
    MissingChannelAccess,
    MissingRole,
    UnassignableRole,
    MissingRoleManagement,
    UnknownHierarchy,
    HierarchyFailed,
}

#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum ReactionRoleHealth {
    /// No reliable diagnostic, including an empty selection or inconsistent read.
    Unverified,
    /// Zero-based indices into the supplied references. One index can recur.
    Blocked(Vec<(usize, ReactionRoleIssue)>),
    ReferencesClear,
}

fn concrete(id: &str) -> bool {
    id != "*" && crate::valid_key_segment(id)
}

/// One review of an active guild configuration. The caller selects the
/// current version and complete ordered references independently of sync.
/// Use a distinct opaque attempt ID for each refresh, retry or edit.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ReactionRoleReview<'a> {
    pub guild_id: &'a str,
    pub runtime_version: u64,
    pub attempt_id: &'a str,
    pub references: &'a [ReactionRoleRef<'a>],
}

/// Preserve the review associated with the read when it was requested.
/// Never relabel an earlier response with the latest configuration.
#[derive(Clone, Copy)]
pub struct ReactionRoleRead<'a> {
    pub review: ReactionRoleReview<'a>,
    pub sync: ReactionRoleSync<'a>,
}

/// Recheck one review after a refresh. An older read can concern the same
/// guild and version but refer to different choices at the returned indices.
/// Supply all competing responses for this attempt without choosing a winner.
/// The caller still establishes freshness, access and the active version.
pub fn recheck_reaction_roles(
    expected: ReactionRoleReview<'_>,
    reads: &[ReactionRoleRead<'_>],
) -> ReactionRoleHealth {
    let [read] = reads else {
        return ReactionRoleHealth::Unverified;
    };
    if expected.runtime_version == 0 || !concrete(expected.attempt_id) || read.review != expected {
        return ReactionRoleHealth::Unverified;
    }
    check_reaction_roles(expected.guild_id, expected.references, Some(read.sync))
}

/// The caller supplies the selected guild and a complete set of configured
/// references independently of sync. Discard these indices on any edit.
/// A clear result provides no authority to publish or perform a role change.
pub fn check_reaction_roles(
    guild_id: &str,
    references: &[ReactionRoleRef<'_>],
    sync: Option<ReactionRoleSync<'_>>,
) -> ReactionRoleHealth {
    use ReactionRoleHealth::*;
    use ReactionRoleIssue::*;

    let Some(sync) = sync else { return Unverified };
    if !concrete(guild_id)
        || sync.guild_id != guild_id
        || !sync.current_and_complete
        || references.is_empty()
    {
        return Unverified;
    }

    let mut channels = BTreeMap::new();
    for row in sync.channels {
        if row.guild_id != guild_id
            || !concrete(row.channel_id)
            || channels.insert(row.channel_id, row.accessible).is_some()
        {
            return Unverified;
        }
    }
    let mut roles = BTreeMap::new();
    for row in sync.roles {
        if row.guild_id != guild_id
            || !concrete(row.role_id)
            || roles.insert(row.role_id, row).is_some()
        {
            return Unverified;
        }
    }

    let mut issues = Vec::new();
    for (index, reference) in references.iter().enumerate() {
        if reference.guild_id != guild_id
            || !concrete(reference.channel_id)
            || !concrete(reference.role_id)
        {
            return Unverified;
        }
        match channels.get(reference.channel_id) {
            None => issues.push((index, MissingChannel)),
            Some(false) => issues.push((index, MissingChannelAccess)),
            Some(true) => {}
        }
        if !sync.can_manage_roles {
            issues.push((index, MissingRoleManagement));
        }
        let Some(role) = roles.get(reference.role_id) else {
            issues.push((index, MissingRole));
            continue;
        };
        // The default role has the guild's ID even if a row claims it is assignable.
        if role.role_id == guild_id || !role.manually_assignable {
            issues.push((index, UnassignableRole));
        }
        match (role.position, sync.bot_position) {
            (Some(target), Some(bot)) if target < bot => {}
            (Some(_), Some(_)) => issues.push((index, HierarchyFailed)),
            _ => issues.push((index, UnknownHierarchy)),
        }
    }
    if issues.is_empty() {
        ReferencesClear
    } else {
        Blocked(issues)
    }
}

#[cfg(test)]
mod tests {
    use super::{ReactionRoleHealth::*, ReactionRoleIssue::*, *};

    const GUILD: &str = "guild-a";
    const LOBBY: ChannelCheck<'static> = ChannelCheck {
        guild_id: GUILD,
        channel_id: "lobby",
        accessible: true,
    };
    const GAMES: ChannelCheck<'static> = ChannelCheck {
        channel_id: "games",
        ..LOBBY
    };
    const NEWS: RoleCheck<'static> = RoleCheck {
        guild_id: GUILD,
        role_id: "news",
        position: Some(3),
        manually_assignable: true,
    };
    const TEAM: RoleCheck<'static> = RoleCheck {
        role_id: "team",
        ..NEWS
    };
    const FIRST: ReactionRoleRef<'static> = ReactionRoleRef {
        guild_id: GUILD,
        channel_id: LOBBY.channel_id,
        role_id: NEWS.role_id,
    };
    const REFS: &[ReactionRoleRef<'static>] = &[
        FIRST,
        ReactionRoleRef {
            role_id: TEAM.role_id,
            ..FIRST
        },
        ReactionRoleRef {
            channel_id: GAMES.channel_id,
            role_id: TEAM.role_id,
            ..FIRST
        },
    ];
    const SYNC: ReactionRoleSync<'static> = ReactionRoleSync {
        guild_id: GUILD,
        current_and_complete: true,
        can_manage_roles: true,
        bot_position: Some(4),
        channels: &[GAMES, LOBBY],
        roles: &[TEAM, NEWS],
    };

    fn check(sync: ReactionRoleSync<'_>) -> ReactionRoleHealth {
        check_reaction_roles(GUILD, REFS, Some(sync))
    }

    const REVIEW: ReactionRoleReview<'static> = ReactionRoleReview {
        guild_id: GUILD,
        runtime_version: 7,
        attempt_id: "refresh-a",
        references: REFS,
    };
    const READ: ReactionRoleRead<'static> = ReactionRoleRead {
        review: REVIEW,
        sync: SYNC,
    };

    #[test]
    fn editing_one_pair_invalidates_the_old_read_even_with_every_target_in_sync() {
        assert_eq!(recheck_reaction_roles(REVIEW, &[READ]), ReferencesClear);
        // Both the old and replacement choices resolve in the same guild.
        // Even a change that preserves the sets of channels and roles matters.
        let different_role = [
            FIRST,
            REFS[1],
            ReactionRoleRef {
                role_id: NEWS.role_id,
                ..REFS[2]
            },
        ];
        let different_channel = [
            ReactionRoleRef {
                channel_id: GAMES.channel_id,
                ..FIRST
            },
            REFS[1],
            REFS[2],
        ];
        let reordered = [REFS[1], FIRST, REFS[2]];
        for references in [
            &different_role[..],
            &different_channel[..],
            &reordered[..],
            &REFS[..2],
        ] {
            let review = ReactionRoleReview {
                references,
                ..REVIEW
            };
            assert_eq!(recheck_reaction_roles(review, &[READ]), Unverified);
            let fresh = ReactionRoleRead { review, sync: SYNC };
            assert_eq!(recheck_reaction_roles(review, &[fresh]), ReferencesClear);
        }
    }

    #[test]
    fn rollback_or_retry_with_the_same_choices_does_not_reuse_a_clean_read() {
        for review in [
            ReactionRoleReview {
                runtime_version: 6,
                ..REVIEW
            },
            ReactionRoleReview {
                runtime_version: 8,
                ..REVIEW
            },
            ReactionRoleReview {
                attempt_id: "refresh-b",
                ..REVIEW
            },
        ] {
            assert_eq!(recheck_reaction_roles(review, &[READ]), Unverified);
            let revoked = ReactionRoleRead {
                review,
                sync: ReactionRoleSync {
                    can_manage_roles: false,
                    ..SYNC
                },
            };
            assert_eq!(
                recheck_reaction_roles(review, &[revoked]),
                Blocked(vec![
                    (0, MissingRoleManagement),
                    (1, MissingRoleManagement),
                    (2, MissingRoleManagement)
                ])
            );
        }
    }

    #[test]
    fn competing_or_incomplete_responses_never_establish_current_health() {
        let wrong_review = ReactionRoleRead {
            review: ReactionRoleReview {
                guild_id: "guild-b",
                ..REVIEW
            },
            ..READ
        };
        let stale = ReactionRoleRead {
            sync: ReactionRoleSync {
                current_and_complete: false,
                ..SYNC
            },
            ..READ
        };
        let denied = ReactionRoleRead {
            sync: ReactionRoleSync {
                can_manage_roles: false,
                ..SYNC
            },
            ..READ
        };
        for reads in [
            &[][..],
            &[wrong_review],
            &[stale],
            &[READ, READ],
            &[READ, stale],
            &[READ, denied],
            &[denied, READ],
        ] {
            assert_eq!(recheck_reaction_roles(REVIEW, reads), Unverified);
        }
    }

    #[test]
    fn agreeing_on_invalid_review_metadata_cannot_establish_a_current_read() {
        let check = |review| recheck_reaction_roles(review, &[ReactionRoleRead { review, ..READ }]);
        assert_eq!(
            check(ReactionRoleReview {
                runtime_version: 0,
                ..REVIEW
            }),
            Unverified
        );
        for attempt_id in ["", "*", " retry", "a:b", "a\0b", "a\u{a0}b"] {
            assert_eq!(
                check(ReactionRoleReview {
                    attempt_id,
                    ..REVIEW
                }),
                Unverified
            );
        }
    }

    #[test]
    fn moving_one_role_rechecks_every_reference_to_it_across_channels() {
        assert_eq!(check(SYNC), ReferencesClear);
        for position in [4, 5] {
            let roles = [
                NEWS,
                RoleCheck {
                    position: Some(position),
                    ..TEAM
                },
            ];
            assert_eq!(
                check(ReactionRoleSync {
                    roles: &roles,
                    ..SYNC
                }),
                Blocked(vec![(1, HierarchyFailed), (2, HierarchyFailed)])
            );
        }
        assert_eq!(check(SYNC), ReferencesClear);
    }

    #[test]
    fn deleted_channels_and_roles_are_reported_independently_after_resync() {
        let changed = ReactionRoleSync {
            channels: &[GAMES],
            roles: &[
                NEWS,
                RoleCheck {
                    role_id: "Team",
                    ..TEAM
                },
            ],
            ..SYNC
        };
        assert_eq!(
            check(changed),
            Blocked(vec![
                (0, MissingChannel),
                (1, MissingChannel),
                (1, MissingRole),
                (2, MissingRole)
            ])
        );
        assert_eq!(
            check(ReactionRoleSync {
                current_and_complete: false,
                ..changed
            }),
            Unverified
        );
        assert_eq!(check_reaction_roles(GUILD, REFS, None), Unverified);
    }

    #[test]
    fn access_to_one_channel_cannot_cover_another_or_supply_role_management() {
        let changed = ReactionRoleSync {
            channels: &[
                LOBBY,
                ChannelCheck {
                    accessible: false,
                    ..GAMES
                },
            ],
            ..SYNC
        };
        assert_eq!(check(changed), Blocked(vec![(2, MissingChannelAccess)]));
        assert_eq!(
            check(ReactionRoleSync {
                can_manage_roles: false,
                ..changed
            }),
            Blocked(vec![
                (0, MissingRoleManagement),
                (1, MissingRoleManagement),
                (2, MissingChannelAccess),
                (2, MissingRoleManagement)
            ])
        );
    }

    #[test]
    fn default_and_unassignable_roles_never_clear_even_below_the_bot() {
        for role in [
            RoleCheck {
                role_id: GUILD,
                ..NEWS
            },
            RoleCheck {
                manually_assignable: false,
                ..NEWS
            },
        ] {
            let roles = [role];
            let reference = ReactionRoleRef {
                role_id: role.role_id,
                ..FIRST
            };
            let sync = ReactionRoleSync {
                roles: &roles,
                ..SYNC
            };
            assert_eq!(
                check_reaction_roles(GUILD, &[reference], Some(sync)),
                Blocked(vec![(0, UnassignableRole)])
            );
        }
    }

    #[test]
    fn unknown_positions_and_duplicate_rows_cannot_supply_a_rank() {
        let unknown = RoleCheck {
            position: None,
            ..NEWS
        };
        let roles = [TEAM, unknown];
        assert_eq!(
            check(ReactionRoleSync {
                roles: &roles,
                ..SYNC
            }),
            Blocked(vec![(0, UnknownHierarchy)])
        );
        let sync = ReactionRoleSync {
            bot_position: None,
            ..SYNC
        };
        assert_eq!(
            check_reaction_roles(GUILD, &[FIRST], Some(sync)),
            Blocked(vec![(0, UnknownHierarchy)])
        );
        for roles in [
            [NEWS, TEAM, unknown],
            [unknown, NEWS, TEAM],
            [TEAM, NEWS, NEWS],
        ] {
            assert_eq!(
                check(ReactionRoleSync {
                    roles: &roles,
                    ..SYNC
                }),
                Unverified
            );
        }
        assert_eq!(
            check(ReactionRoleSync {
                channels: &[LOBBY, GAMES, LOBBY],
                ..SYNC
            }),
            Unverified
        );
    }

    #[test]
    fn foreign_evidence_invalidates_the_whole_diagnostic_even_after_local_failures() {
        let other = "guild-b";
        assert_eq!(check_reaction_roles(other, REFS, Some(SYNC)), Unverified);
        assert_eq!(
            check(ReactionRoleSync {
                guild_id: other,
                ..SYNC
            }),
            Unverified
        );
        let channels = [
            LOBBY,
            ChannelCheck {
                guild_id: other,
                ..GAMES
            },
        ];
        let roles = [
            NEWS,
            RoleCheck {
                guild_id: other,
                ..TEAM
            },
        ];
        assert_eq!(
            check(ReactionRoleSync {
                channels: &channels,
                ..SYNC
            }),
            Unverified
        );
        assert_eq!(
            check(ReactionRoleSync {
                roles: &roles,
                ..SYNC
            }),
            Unverified
        );
        let references = [
            FIRST,
            ReactionRoleRef {
                guild_id: other,
                ..FIRST
            },
        ];
        let missing = ReactionRoleSync { roles: &[], ..SYNC };
        assert_eq!(
            check_reaction_roles(GUILD, &references, Some(missing)),
            Unverified
        );
    }

    #[test]
    fn malformed_or_empty_selections_never_return_clear() {
        assert_eq!(check_reaction_roles(GUILD, &[], Some(SYNC)), Unverified);
        let check_matching = |guild_id, channel_id, role_id| {
            let channels = [ChannelCheck {
                guild_id,
                channel_id,
                ..LOBBY
            }];
            let roles = [RoleCheck {
                guild_id,
                role_id,
                ..NEWS
            }];
            let reference = ReactionRoleRef {
                guild_id,
                channel_id,
                role_id,
            };
            let sync = ReactionRoleSync {
                guild_id,
                channels: &channels,
                roles: &roles,
                ..SYNC
            };
            check_reaction_roles(guild_id, &[reference], Some(sync))
        };
        assert_eq!(check_matching(GUILD, "channel", "role"), ReferencesClear);
        for bad in ["", "*", "a:b", "a b", "a\0b", "a\u{a0}b"] {
            assert_eq!(check_matching(bad, "channel", "role"), Unverified);
            assert_eq!(check_matching(GUILD, bad, "role"), Unverified);
            assert_eq!(check_matching(GUILD, "channel", bad), Unverified);
        }
    }
}
