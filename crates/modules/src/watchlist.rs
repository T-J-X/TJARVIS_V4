//! Offline, private check for a routed GUILD_MEMBER_UPDATE. No scoring,
//! enforcement, storage or delivery. Never log or publish the outcome.

use std::time::SystemTime;

/// The platform validates the member update independently of the viewer.
/// Leave `current` false on stale, incomplete or unverified input.
#[derive(Clone, Copy)]
pub struct MemberUpdate<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub current: bool,
    /// Evaluation instant covered by the platform's validation of this
    /// update. Revalidate on retry, independently of the event timestamp.
    pub as_of: SystemTime,
}

/// The platform verifies the viewer's authorised watchlist role in this
/// guild. A module entitlement or founder label cannot supply this evidence.
#[derive(Clone, Copy)]
pub struct WatchlistRoleCheck<'a> {
    pub guild_id: &'a str,
    pub viewer_user_id: &'a str,
    pub authorized: bool,
    pub as_of: SystemTime,
}

/// Minimal projection of one current entry. Omit reasons and trust signals.
/// All `as_of` fields denote the instant for which the respective source
/// confirms validity, independent of record creation and update timestamps.
#[derive(Clone, Copy)]
pub struct WatchlistEntry<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub status: &'a str,
    pub expires_at: Option<SystemTime>,
    pub as_of: SystemTime,
}

/// Sensitive even without identifiers. For this private evaluation only.
/// Its presence grants no permission to reveal data or take action.
pub struct PrivateMatch {
    _private: (),
}

/// After the platform checks the current route, flags, intent and entitlement,
/// supply the authenticated viewer and trusted evaluation time independently
/// of request claims. Revalidate the member update and role on every call.
///
/// Supply the complete candidate set for this guild and member. Return no
/// candidates on errors or incomplete evidence. An `Option` is sufficient
/// when the source already guarantees uniqueness. Never truncate to a
/// first match or skip a conflicting candidate.
///
/// The lookup requires a current member update and an exact current role
/// check. Every failed check yields `None`. A null expiry has no defined lifetime
/// in the schema, so this check abstains until expiry can be established.
pub fn passive_match<'a, Candidates>(
    trusted_guild_id: &str,
    authenticated_viewer_id: &str,
    update: MemberUpdate<'_>,
    role: Option<WatchlistRoleCheck<'_>>,
    as_of: SystemTime,
    lookup: impl FnOnce(&str, &str) -> Candidates,
) -> Option<PrivateMatch>
where
    Candidates: IntoIterator<Item = WatchlistEntry<'a>>,
{
    let role = role?;
    if !update.current
        || update.as_of != as_of
        || !role.authorized
        || role.as_of != as_of
        || update.guild_id != trusted_guild_id
        || role.guild_id != trusted_guild_id
        || role.viewer_user_id != authenticated_viewer_id
        || ![trusted_guild_id, authenticated_viewer_id, update.user_id]
            .into_iter()
            .all(|id| id != "*" && crate::valid_key_segment(id))
    {
        return None;
    }

    let mut candidates = lookup(trusted_guild_id, update.user_id).into_iter();
    let entry = candidates.next()?;
    if candidates.next().is_some()
        || entry.guild_id != trusted_guild_id
        || entry.user_id != update.user_id
        || entry.as_of != as_of
        || entry.status != "active"
        || entry.expires_at? <= as_of
    {
        return None;
    }
    Some(PrivateMatch { _private: () })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const UPDATE: MemberUpdate<'static> = MemberUpdate {
        guild_id: "Guild-A",
        user_id: "Member-001",
        current: true,
        as_of: UNIX_EPOCH,
    };
    const ROLE: WatchlistRoleCheck<'static> = WatchlistRoleCheck {
        guild_id: UPDATE.guild_id,
        viewer_user_id: "Reviewer-002",
        authorized: true,
        as_of: UNIX_EPOCH,
    };

    fn active() -> WatchlistEntry<'static> {
        WatchlistEntry {
            guild_id: UPDATE.guild_id,
            user_id: UPDATE.user_id,
            status: "active",
            expires_at: Some(UNIX_EPOCH + Duration::from_secs(1)),
            as_of: UNIX_EPOCH,
        }
    }

    fn check<'a>(entries: impl IntoIterator<Item = WatchlistEntry<'a>>) -> Option<PrivateMatch> {
        passive_match(
            UPDATE.guild_id,
            ROLE.viewer_user_id,
            UPDATE,
            Some(ROLE),
            UNIX_EPOCH,
            |guild, subject| {
                assert_eq!((guild, subject), (UPDATE.guild_id, UPDATE.user_id));
                entries
            },
        )
    }

    fn no_lookup(
        guild: &str,
        viewer: &str,
        update: MemberUpdate<'_>,
        role: Option<WatchlistRoleCheck<'_>>,
    ) {
        fn forbidden(_: &str, _: &str) -> Option<WatchlistEntry<'static>> {
            panic!("unauthorised lookup")
        }
        assert!(passive_match(guild, viewer, update, role, UNIX_EPOCH, forbidden).is_none());
    }

    #[test]
    fn replay_rechecks_the_viewer_before_any_lookup() {
        assert!(check(Some(active())).is_some());
        let guild = UPDATE.guild_id;
        let viewer = ROLE.viewer_user_id;
        no_lookup(guild, viewer, UPDATE, None);
        no_lookup(guild, "Reviewer-003", UPDATE, Some(ROLE));
        let mut revoked = ROLE;
        revoked.authorized = false;
        no_lookup(guild, viewer, UPDATE, Some(revoked));
        let mut stale = UPDATE;
        stale.current = false;
        no_lookup(guild, viewer, stale, Some(ROLE));
        let tick = Duration::from_secs(1);
        for as_of in [UNIX_EPOCH - tick, UNIX_EPOCH + tick] {
            let role = WatchlistRoleCheck { as_of, ..ROLE };
            no_lookup(guild, viewer, UPDATE, Some(role));
            let update = MemberUpdate { as_of, ..UPDATE };
            no_lookup(guild, viewer, update, Some(ROLE));
        }
    }

    #[test]
    fn a_viewer_in_one_guild_cannot_check_the_same_member_elsewhere() {
        let mut other = UPDATE;
        other.guild_id = "Guild-B";
        no_lookup(other.guild_id, ROLE.viewer_user_id, other, Some(ROLE));
        no_lookup(UPDATE.guild_id, ROLE.viewer_user_id, other, Some(ROLE));
        no_lookup(other.guild_id, ROLE.viewer_user_id, UPDATE, Some(ROLE));
        let mut entry = active();
        entry.guild_id = other.guild_id;
        assert!(check(Some(entry)).is_none());
        for user_id in ["Member-1", "member-001", ROLE.viewer_user_id, ""] {
            let foreign = WatchlistEntry {
                user_id,
                ..active()
            };
            assert!(check(Some(foreign)).is_none());
        }
    }

    #[test]
    fn matching_invalid_identifiers_never_reach_lookup() {
        for bad in ["", "*", " id", "id ", "a:b", "a\0b", "a\u{a0}b"] {
            let mut update = UPDATE;
            let mut role = ROLE;
            update.guild_id = bad;
            role.guild_id = bad;
            no_lookup(bad, ROLE.viewer_user_id, update, Some(role));

            let mut role = ROLE;
            role.viewer_user_id = bad;
            no_lookup(UPDATE.guild_id, bad, UPDATE, Some(role));

            let mut update = UPDATE;
            update.user_id = bad;
            no_lookup(UPDATE.guild_id, ROLE.viewer_user_id, update, Some(ROLE));
        }
    }

    #[test]
    fn ambiguous_candidates_cannot_be_resolved_by_order_or_status() {
        let valid = active();
        let removed = WatchlistEntry {
            status: "removed",
            ..valid
        };
        assert!(check([valid]).is_some());
        for entries in [[valid, valid], [valid, removed], [removed, valid]] {
            assert!(check(entries).is_none());
        }
    }

    #[test]
    fn a_second_candidate_stops_iteration() {
        let mut reads = 0;
        let candidates = std::iter::from_fn(|| {
            reads += 1;
            assert!(reads <= 2);
            Some(active())
        });
        assert!(check(candidates).is_none());
        assert_eq!(reads, 2);
    }

    #[test]
    fn only_a_current_active_entry_with_time_remaining_matches() {
        assert!(check(None).is_none());
        for status in ["removed", "expired", "ACTIVE", "active ", "", "unknown"] {
            let entry = WatchlistEntry { status, ..active() };
            assert!(check(Some(entry)).is_none());
        }
        let past = UNIX_EPOCH - Duration::from_secs(1);
        let future = UNIX_EPOCH + Duration::from_secs(1);
        for as_of in [past, future] {
            let entry = WatchlistEntry { as_of, ..active() };
            assert!(check(Some(entry)).is_none());
        }
        for expires_at in [None, Some(past), Some(UNIX_EPOCH)] {
            let entry = WatchlistEntry {
                expires_at,
                ..active()
            };
            assert!(check(Some(entry)).is_none());
        }
    }
}
