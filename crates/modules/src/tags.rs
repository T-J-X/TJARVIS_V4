//! Offline verification of one pre-parsed tag invocation. No message bodies,
//! role names, alias traversal, usage counters, rendering or delivery.

use std::time::SystemTime;

/// Opaque identifiers from one routed MESSAGE_CREATE. The key identifies
/// the exact invocation binding, never a command string or message body.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Invocation<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    pub key: &'a str,
}

/// Opaque reference to one immutable version of the intended tag.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TagRef<'a> {
    pub guild_id: &'a str,
    pub tag_id: &'a str,
    pub revision: &'a str,
}

/// The platform independently confirms eligibility for this exact invocation
/// and target. Require positive confirmation of all applicable role restrictions
/// and access to complete, current trigger content. Unknowns cannot pass.
#[derive(Clone, Copy)]
pub struct TagAccess<'a> {
    pub invocation: Invocation<'a>,
    pub user_id: &'a str,
    pub target: TagRef<'a>,
    pub as_of: SystemTime,
    pub authorized: bool,
    pub roles_satisfied: bool,
    pub content_available: bool,
}

/// A current binding and its independently confirmed destination. Use None
/// for a dangling or unresolved reference. A deleted binding or destination
/// cannot be live. The caller supplies metadata only.
#[derive(Clone, Copy)]
pub struct TagMetadata<'a> {
    pub guild_id: &'a str,
    pub key: &'a str,
    pub target: Option<TagRef<'a>>,
    pub as_of: SystemTime,
    pub live: bool,
}

/// Private comparison against the original tag revision. Retains only the
/// pinned reference. It grants no authority to read, render or send a response.
pub struct TagMatch<'a>(TagRef<'a>);

impl TagMatch<'_> {
    pub fn matches(&self, target: TagRef<'_>) -> bool {
        self.0 == target
    }

    /// Recheck the original target without following a reassigned alias or
    /// edited tag. The caller keeps the original invocation, reauthenticates
    /// its user and repeats the platform checks required by [`resolve_tag`].
    /// This match retains neither the invocation nor the user's identity.
    ///
    /// Refuse a changed grant target before reading any binding metadata.
    /// A successful comparison applies only at this evaluation instant.
    #[must_use]
    pub fn recheck<'a, 'b>(
        &self,
        trusted_guild_id: &str,
        authenticated_user_id: &str,
        invocation: Invocation<'a>,
        access: &[TagAccess<'_>],
        as_of: SystemTime,
        lookup: impl FnOnce(Invocation<'a>) -> &'b [TagMetadata<'b>],
    ) -> bool {
        let [grant] = access else {
            return false;
        };
        self.matches(grant.target)
            && resolve_tag(
                trusted_guild_id,
                authenticated_user_id,
                invocation,
                access,
                as_of,
                lookup,
            )
            .is_some()
    }
}

/// After checking module access, route and capabilities, supply the guild,
/// authenticated invoking user and evaluation time independently of the
/// invocation. Each source must confirm validity at that instant on every
/// attempt. Pass all candidates for the exact lookup, including conflicts.
/// Supply an empty slice for incomplete or uncertain results.
///
/// Look up metadata once, only after confirming current access. A missing
/// grant, stale tag and failed lookup all yield the same private result.
pub fn resolve_tag<'a, 'b, 'c>(
    trusted_guild_id: &str,
    authenticated_user_id: &str,
    invocation: Invocation<'a>,
    access: &[TagAccess<'b>],
    as_of: SystemTime,
    lookup: impl FnOnce(Invocation<'a>) -> &'c [TagMetadata<'c>],
) -> Option<TagMatch<'b>> {
    let [grant] = access else {
        return None;
    };
    if !grant.authorized
        || !grant.roles_satisfied
        || !grant.content_available
        || grant.as_of != as_of
        || grant.user_id != authenticated_user_id
        || grant.invocation != invocation
        || invocation.guild_id != trusted_guild_id
        || grant.target.guild_id != trusted_guild_id
        || ![
            trusted_guild_id,
            authenticated_user_id,
            invocation.channel_id,
            invocation.message_id,
            invocation.key,
            grant.target.tag_id,
            grant.target.revision,
        ]
        .into_iter()
        .all(|id| id != "*" && crate::valid_key_segment(id))
    {
        return None;
    }

    let [binding] = lookup(invocation) else {
        return None;
    };
    if !binding.live
        || binding.as_of != as_of
        || binding.guild_id != trusted_guild_id
        || binding.key != invocation.key
        || binding.target != Some(grant.target)
    {
        return None;
    }
    Some(TagMatch(grant.target))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const CALL: Invocation<'static> = Invocation {
        guild_id: "Guild-A",
        channel_id: "Channel-A",
        message_id: "Message-A",
        key: "Quick-Help",
    };
    const TARGET: TagRef<'static> = TagRef {
        guild_id: CALL.guild_id,
        tag_id: "Tag-A",
        revision: "Revision-A",
    };
    const GRANT: TagAccess<'static> = TagAccess {
        invocation: CALL,
        user_id: "User-A",
        target: TARGET,
        as_of: UNIX_EPOCH,
        authorized: true,
        roles_satisfied: true,
        content_available: true,
    };
    const ROW: TagMetadata<'static> = TagMetadata {
        guild_id: CALL.guild_id,
        key: CALL.key,
        target: Some(TARGET),
        as_of: UNIX_EPOCH,
        live: true,
    };

    fn check(rows: &[TagMetadata<'_>]) -> Option<TagMatch<'static>> {
        resolve_tag(
            CALL.guild_id,
            GRANT.user_id,
            CALL,
            &[GRANT],
            UNIX_EPOCH,
            |invocation| {
                assert!(invocation == CALL);
                rows
            },
        )
    }

    fn no_lookup(call: Invocation<'_>, grants: &[TagAccess<'_>]) {
        let matched = resolve_tag(
            CALL.guild_id,
            GRANT.user_id,
            call,
            grants,
            UNIX_EPOCH,
            |_| panic!("ineligible invocation reached tag lookup"),
        );
        assert!(matched.is_none());
    }

    #[test]
    fn only_the_pinned_live_revision_matches() {
        let found = check(&[ROW]).unwrap();
        assert!(found.matches(TARGET));
        for target in [
            TagRef {
                guild_id: "Guild-B",
                ..TARGET
            },
            TagRef {
                tag_id: "Tag-B",
                ..TARGET
            },
            TagRef {
                revision: "Revision-B",
                ..TARGET
            },
        ] {
            assert!(!found.matches(target));
            assert!(check(&[TagMetadata {
                target: Some(target),
                ..ROW
            }])
            .is_none());
        }
    }

    #[test]
    fn revoked_roles_missing_content_and_ambiguous_grants_prevent_lookup() {
        no_lookup(CALL, &[]);
        no_lookup(CALL, &[GRANT, GRANT]);
        for denied in [
            TagAccess {
                authorized: false,
                ..GRANT
            },
            TagAccess {
                roles_satisfied: false,
                ..GRANT
            },
            TagAccess {
                content_available: false,
                ..GRANT
            },
            TagAccess {
                user_id: "User-B",
                ..GRANT
            },
            TagAccess {
                as_of: UNIX_EPOCH + Duration::from_secs(1),
                ..GRANT
            },
            TagAccess {
                target: TagRef {
                    guild_id: "Guild-B",
                    ..TARGET
                },
                ..GRANT
            },
        ] {
            no_lookup(CALL, &[denied]);
            no_lookup(CALL, &[denied, GRANT]);
            no_lookup(CALL, &[GRANT, denied]);
        }
    }

    #[test]
    fn another_invocation_cannot_reuse_a_grant() {
        for call in [
            Invocation {
                guild_id: "Guild-B",
                ..CALL
            },
            Invocation {
                channel_id: "Channel-B",
                ..CALL
            },
            Invocation {
                message_id: "Message-B",
                ..CALL
            },
            Invocation {
                key: "quick-help",
                ..CALL
            },
        ] {
            no_lookup(call, &[GRANT]);
        }
        for key in ["", "*", " padded", "a\nb", "a:b"] {
            let invocation = Invocation { key, ..CALL };
            no_lookup(
                invocation,
                &[TagAccess {
                    invocation,
                    ..GRANT
                }],
            );
        }
    }

    #[test]
    fn no_fallback_on_deletion_dangling_reference_or_stale_binding() {
        let deleted = TagMetadata { live: false, ..ROW };
        let foreign = TagMetadata {
            guild_id: "Guild-B",
            target: Some(TagRef {
                guild_id: "Guild-B",
                ..TARGET
            }),
            ..ROW
        };
        assert!(check(&[]).is_none());
        assert!(check(&[deleted, foreign]).is_none());
        assert!(check(&[ROW, ROW]).is_none());
        for invalid in [
            deleted,
            foreign,
            TagMetadata {
                target: None,
                ..ROW
            },
            TagMetadata {
                key: "quick-help",
                ..ROW
            },
            TagMetadata {
                as_of: UNIX_EPOCH + Duration::from_secs(1),
                ..ROW
            },
        ] {
            assert!(check(&[invalid]).is_none());
            assert!(check(&[ROW, invalid]).is_none());
            assert!(check(&[invalid, ROW]).is_none());
        }
    }

    #[test]
    fn a_retry_cannot_follow_reassignment_or_an_edited_tag() {
        let original = check(&[ROW]).unwrap();
        let later = UNIX_EPOCH + Duration::from_secs(1);
        for replacement in [
            TagRef {
                tag_id: "Tag-B",
                ..TARGET
            },
            TagRef {
                revision: "Revision-B",
                ..TARGET
            },
        ] {
            // The refreshed grant and binding agree with one another.
            // Neither can change the target of the original invocation.
            let grant = TagAccess {
                target: replacement,
                as_of: later,
                ..GRANT
            };
            let rows = [TagMetadata {
                target: Some(replacement),
                as_of: later,
                ..ROW
            }];
            let mut queried = false;
            let matched =
                original.recheck(CALL.guild_id, GRANT.user_id, CALL, &[grant], later, |_| {
                    queried = true;
                    &rows
                });
            assert!(!matched);
            assert!(!queried);

            let next = Invocation {
                message_id: "Message-B",
                ..CALL
            };
            let access = TagAccess {
                invocation: next,
                ..grant
            };
            let hit = resolve_tag(CALL.guild_id, GRANT.user_id, next, &[access], later, |_| {
                &rows
            });
            assert!(hit.unwrap().matches(replacement));
        }
    }

    #[test]
    fn retries_need_fresh_access_and_fresh_target_metadata() {
        let later = UNIX_EPOCH + Duration::from_secs(3);
        let original = check(&[ROW]).unwrap();
        let retry = |grant, rows: &[TagMetadata<'_>]| {
            original.recheck(CALL.guild_id, GRANT.user_id, CALL, &[grant], later, |_| {
                assert!(grant.as_of == later && grant.roles_satisfied && grant.content_available);
                rows
            })
        };
        let renewed = TagAccess {
            as_of: later,
            ..GRANT
        };
        let current = TagMetadata {
            as_of: later,
            ..ROW
        };
        let revoked = TagAccess {
            roles_satisfied: false,
            ..renewed
        };
        let unavailable = TagAccess {
            content_available: false,
            ..renewed
        };
        assert!(!retry(GRANT, &[current]));
        assert!(!retry(revoked, &[current]));
        assert!(!retry(unavailable, &[current]));
        assert!(!retry(renewed, &[ROW]));
        assert!(retry(renewed, &[current]));
    }
}
