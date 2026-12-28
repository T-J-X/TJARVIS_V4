//! Offline consistency check for one leaderboard vanity binding.
//! No URL parsing, data lookup, publication or access decision.

use std::time::SystemTime;

/// Minimal metadata from `leaderboard_vanity_urls`.
#[derive(Clone, Copy)]
pub struct VanityBinding<'a> {
    pub guild_id: &'a str,
    pub slug: &'a str,
    pub enabled: bool,
}

/// Trusted metadata for the pinned guild OR exact slug at one instant.
/// Include each matching row once, even if disabled or matching both keys.
/// Never filter to the desired pair first. A conflict on either unique key
/// invalidates the binding. Supply only these indexed matches, never a list
/// of servers. The platform can withhold evidence on conflict to avoid
/// disclosing another guild. Leave `complete` false if either check is uncertain.
pub struct VanityMatches<'a> {
    /// The keys used for the lookup. A returned row may match just one key,
    /// so copying these values from the row would lose the lookup scope.
    pub queried_guild_id: &'a str,
    pub queried_slug: &'a str,
    pub rows: &'a [VanityBinding<'a>],
    pub as_of: SystemTime,
    pub complete: bool,
}

/// Hold the original pair across retries, even if the slug changes hands.
pub struct VanityRoute<'a> {
    guild_id: &'a str,
    slug: &'a str,
}

impl<'a> VanityRoute<'a> {
    /// Establish the guild independently of the slug and matching rows.
    /// Reject malformed input without rewriting it. The caller remains
    /// responsible for validating URL syntax before supplying an opaque slug.
    pub fn pin(expected_guild_id: &'a str, candidate_slug: &'a str) -> Option<Self> {
        if expected_guild_id == "*"
            || !crate::valid_key_segment(expected_guild_id)
            || candidate_slug.is_empty()
            || candidate_slug.trim() != candidate_slug
            || candidate_slug.chars().any(char::is_control)
        {
            return None;
        }
        Some(Self {
            guild_id: expected_guild_id,
            slug: candidate_slug,
        })
    }

    /// Independently resolve the active guild on every attempt.
    /// Refresh both checks for each trusted evaluation instant, including
    /// retries. Use None when evidence is unavailable. A match only confirms
    /// the binding for this evaluation. It grants no authority to read or act.
    #[must_use]
    pub fn matches_current(
        &self,
        active_guild_id: &str,
        as_of: SystemTime,
        evidence: Option<VanityMatches<'_>>,
    ) -> bool {
        if active_guild_id != self.guild_id {
            return false;
        }
        let Some(VanityMatches {
            queried_guild_id,
            queried_slug,
            rows: [row],
            as_of: observed,
            complete: true,
        }) = evidence
        else {
            return false;
        };
        observed == as_of
            && queried_guild_id == self.guild_id
            && queried_slug == self.slug
            && row.enabled
            && row.guild_id == self.guild_id
            && row.slug == self.slug
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const BINDING: VanityBinding<'static> = enabled("guild-A", "Blue-Team");
    const REASSIGNED: VanityBinding<'static> = enabled("guild-B", "Blue-Team");
    const RENAMED: VanityBinding<'static> = enabled("guild-A", "Other");
    const DISABLED: VanityBinding<'static> = VanityBinding {
        enabled: false,
        ..BINDING
    };

    const fn enabled(guild_id: &'static str, slug: &'static str) -> VanityBinding<'static> {
        VanityBinding {
            guild_id,
            slug,
            enabled: true,
        }
    }

    fn pin() -> VanityRoute<'static> {
        VanityRoute::pin("guild-A", "Blue-Team").unwrap()
    }

    fn current<'a>(rows: &'a [VanityBinding<'a>]) -> VanityMatches<'a> {
        VanityMatches {
            queried_guild_id: BINDING.guild_id,
            queried_slug: BINDING.slug,
            rows,
            as_of: UNIX_EPOCH,
            complete: true,
        }
    }

    #[test]
    fn matches_only_the_exact_enabled_pair() {
        let route = pin();
        assert!(route.matches_current(BINDING.guild_id, UNIX_EPOCH, Some(current(&[BINDING]))));
        for row in [
            DISABLED,
            enabled("guild-a", "Blue-Team"),
            enabled("guild-A", "blue-team"),
            enabled("guild-A", "Blue-Team "),
            enabled("guild-A", "Blue%2DTeam"),
        ] {
            assert!(!route.matches_current(BINDING.guild_id, UNIX_EPOCH, Some(current(&[row]))));
        }
    }

    #[test]
    fn malformed_inputs_cannot_be_pinned() {
        for invalid in ["", " ", " padded", "trailing ", "x\ny", "x\0y"] {
            assert!(VanityRoute::pin(invalid, BINDING.slug).is_none());
            assert!(VanityRoute::pin(BINDING.guild_id, invalid).is_none());
        }
        for guild in ["*", "guild A", "guild:A"] {
            assert!(VanityRoute::pin(guild, BINDING.slug).is_none());
        }
    }

    #[test]
    fn missing_or_incomplete_checks_cannot_confirm_uniqueness() {
        let route = pin();
        assert!(!route.matches_current(BINDING.guild_id, UNIX_EPOCH, None));
        assert!(!route.matches_current(BINDING.guild_id, UNIX_EPOCH, Some(current(&[]))));
        let partial = VanityMatches {
            complete: false,
            ..current(&[BINDING])
        };
        assert!(!route.matches_current(BINDING.guild_id, UNIX_EPOCH, Some(partial)));
    }

    #[test]
    fn one_matching_row_does_not_prove_both_keys_were_checked() {
        let route = pin();
        // All three lookups can return this same row under guild OR slug.
        // Only the first checked both unique keys of the pinned link.
        for (queried_guild_id, queried_slug, expected) in [
            (BINDING.guild_id, BINDING.slug, true),
            (REASSIGNED.guild_id, BINDING.slug, false),
            (BINDING.guild_id, RENAMED.slug, false),
        ] {
            let evidence = VanityMatches {
                queried_guild_id,
                queried_slug,
                ..current(&[BINDING])
            };
            assert_eq!(
                route.matches_current(BINDING.guild_id, UNIX_EPOCH, Some(evidence)),
                expected
            );
        }
    }

    #[test]
    fn either_unique_key_conflicting_in_any_order_blocks_the_pair() {
        let route = pin();
        for mut conflict in [BINDING, REASSIGNED, RENAMED] {
            for active in [true, false] {
                conflict.enabled = active;
                for rows in [[BINDING, conflict], [conflict, BINDING]] {
                    assert!(!route.matches_current(
                        BINDING.guild_id,
                        UNIX_EPOCH,
                        Some(current(&rows))
                    ));
                }
            }
        }
    }

    #[test]
    fn retry_rechecks_original_pair_without_following_reassignment() {
        let route = pin();
        assert!(route.matches_current(BINDING.guild_id, UNIX_EPOCH, Some(current(&[BINDING]))));
        assert!(!route.matches_current(REASSIGNED.guild_id, UNIX_EPOCH, Some(current(&[BINDING]))));
        let retry = UNIX_EPOCH + Duration::from_secs(1);
        let future = VanityMatches {
            as_of: retry,
            ..current(&[BINDING])
        };
        assert!(!route.matches_current(BINDING.guild_id, UNIX_EPOCH, Some(future)));
        assert!(!route.matches_current(BINDING.guild_id, retry, Some(current(&[BINDING]))));
        for (row, expected) in [
            (REASSIGNED, false),
            (RENAMED, false),
            (DISABLED, false),
            (BINDING, true),
        ] {
            let rows = [row];
            let refreshed = VanityMatches {
                as_of: retry,
                ..current(&rows)
            };
            assert_eq!(
                route.matches_current(BINDING.guild_id, retry, Some(refreshed)),
                expected
            );
        }
    }
}
