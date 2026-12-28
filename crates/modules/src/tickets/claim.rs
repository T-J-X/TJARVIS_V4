//! Private, offline preview of a staff claim on an open, unassigned ticket.
//! This snapshot cannot establish claim history or eligibility after reopening.
//! No assignment, transfer, reopening, transcript access, audit write or delivery.

use std::time::SystemTime;

/// Exact ticket and channel bound to the verified component.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ClaimTarget<'a> {
    pub guild_id: &'a str,
    pub ticket_id: &'a str,
    pub channel_id: &'a str,
}

/// The claimant is the authenticated staff actor. There is no assignee input.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ClaimInteraction<'a> {
    pub target: ClaimTarget<'a>,
    pub staff_user_id: &'a str,
    pub interaction_id: &'a str,
}

/// Independent platform decision for this exact action, actor and target.
/// General dashboard visibility cannot supply this decision.
#[derive(Clone, Copy)]
pub struct ClaimAccess<'a> {
    pub request: ClaimInteraction<'a>,
    pub as_of: SystemTime,
    pub staff_claim_authorized: bool,
}

/// Current global duplicate check under contract 25, independent of guild,
/// ticket, actor and gateway sequence. Uncertain outcomes cannot clear it.
#[derive(Clone, Copy)]
pub struct InteractionCheck<'a> {
    pub interaction_key: &'a str,
    pub as_of: SystemTime,
    pub unclaimed: bool,
}

/// Complete metadata for the current ticket. Only a confirmed null value
/// may populate an absent claimant or closure time.
#[derive(Clone, Copy)]
pub struct TicketState<'a> {
    pub target: ClaimTarget<'a>,
    pub as_of: SystemTime,
    pub status: &'a str,
    pub claimed_by_user_id: Option<&'a str>,
    pub closed_at: Option<SystemTime>,
}

/// Proposed change for this evaluation only. Keep identifiers out of logs.
pub struct ClaimPreview<'a> {
    request: ClaimInteraction<'a>,
    interaction_key: String,
}

impl ClaimPreview<'_> {
    pub fn matches(&self, request: ClaimInteraction<'_>) -> bool {
        self.request == request
    }

    pub fn next_status(&self) -> &'static str {
        "claimed"
    }

    pub fn claimed_by_user_id(&self) -> &str {
        self.request.staff_user_id
    }

    pub fn interaction_key(&self) -> &str {
        &self.interaction_key
    }

    /// Contract 21 distinguishes staff claims from assignments.
    pub fn audit_event_name(&self) -> &'static str {
        "ticket.claimed"
    }
}

/// The platform authenticates the staff actor, verifies the signed claim
/// component and its source, and checks module access and bot capabilities.
/// The caller resolves any history-dependent restrictions before granting access.
/// Supply independently resolved evidence valid at the trusted instant on
/// each attempt. Pass all matching records, or an empty slice if incomplete.
///
/// A preview reserves nothing. Before any future mutation the caller must
/// recheck authority and atomically guard both the global interaction key
/// and the open, unassigned ticket. Two previews can race.
pub fn preview_staff_claim<'a, 'b>(
    trusted_guild_id: &str,
    authenticated_staff_id: &str,
    request: ClaimInteraction<'a>,
    as_of: SystemTime,
    access: &[ClaimAccess<'_>],
    replay: &[InteractionCheck<'_>],
    lookup: impl FnOnce(ClaimTarget<'a>) -> &'b [TicketState<'b>],
) -> Option<ClaimPreview<'a>> {
    let ([grant], [check]) = (access, replay) else {
        return None;
    };
    let target = request.target;
    if target.guild_id != trusted_guild_id
        || request.staff_user_id != authenticated_staff_id
        || ![
            trusted_guild_id,
            authenticated_staff_id,
            target.ticket_id,
            target.channel_id,
            request.interaction_id,
        ]
        .into_iter()
        .all(|id| id != "*" && crate::valid_key_segment(id))
        || grant.request != request
        || grant.as_of != as_of
        || !grant.staff_claim_authorized
        || check.as_of != as_of
        || !check.unclaimed
    {
        return None;
    }
    let interaction_key = format!("interaction:{}", request.interaction_id);
    if check.interaction_key != interaction_key.as_str() {
        return None;
    }

    let [ticket] = lookup(target) else {
        return None;
    };
    if ticket.target != target
        || ticket.as_of != as_of
        || ticket.status != "open"
        || ticket.claimed_by_user_id.is_some()
        || ticket.closed_at.is_some()
    {
        return None;
    }
    Some(ClaimPreview {
        request,
        interaction_key,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const TARGET: ClaimTarget<'static> = ClaimTarget {
        guild_id: "guild-A",
        ticket_id: "ticket-B",
        channel_id: "channel-C",
    };
    const REQUEST: ClaimInteraction<'static> = ClaimInteraction {
        target: TARGET,
        staff_user_id: "staff-D",
        interaction_id: "00042",
    };
    const GRANT: ClaimAccess<'static> = ClaimAccess {
        request: REQUEST,
        as_of: UNIX_EPOCH,
        staff_claim_authorized: true,
    };
    const CLEAR: InteractionCheck<'static> = InteractionCheck {
        interaction_key: "interaction:00042",
        as_of: UNIX_EPOCH,
        unclaimed: true,
    };
    const OPEN: TicketState<'static> = TicketState {
        target: TARGET,
        as_of: UNIX_EPOCH,
        status: "open",
        claimed_by_user_id: None,
        closed_at: None,
    };

    fn preview(rows: &[TicketState<'_>]) -> Option<ClaimPreview<'static>> {
        preview_staff_claim(
            TARGET.guild_id,
            REQUEST.staff_user_id,
            REQUEST,
            UNIX_EPOCH,
            &[GRANT],
            &[CLEAR],
            |target| {
                assert!(target == TARGET);
                rows
            },
        )
    }

    fn no_lookup(
        guild: &str,
        staff: &str,
        request: ClaimInteraction<'_>,
        access: &[ClaimAccess<'_>],
        replay: &[InteractionCheck<'_>],
    ) {
        assert!(
            preview_staff_claim(guild, staff, request, UNIX_EPOCH, access, replay, |_| {
                panic!("private ticket lookup before authorization and replay clearance")
            })
            .is_none()
        );
    }

    fn changed_targets(value: &str) -> [ClaimTarget<'_>; 3] {
        [
            ClaimTarget {
                guild_id: value,
                ..TARGET
            },
            ClaimTarget {
                ticket_id: value,
                ..TARGET
            },
            ClaimTarget {
                channel_id: value,
                ..TARGET
            },
        ]
    }

    #[test]
    fn previews_only_the_authenticated_staff_claim() {
        let claim = preview(&[OPEN]).unwrap();
        assert!(claim.matches(REQUEST));
        assert!(!claim.matches(ClaimInteraction {
            staff_user_id: "staff-E",
            ..REQUEST
        }));
        assert_eq!(claim.next_status(), "claimed");
        assert_eq!(claim.claimed_by_user_id(), REQUEST.staff_user_id);
        assert_eq!(claim.interaction_key(), "interaction:00042");
        assert_eq!(claim.audit_event_name(), "ticket.claimed");
        assert!(preview(&[OPEN]).is_some());
    }

    #[test]
    fn requires_current_unique_staff_authority_before_lookup() {
        let denied = ClaimAccess {
            staff_claim_authorized: false,
            ..GRANT
        };
        let stale = ClaimAccess {
            as_of: UNIX_EPOCH - Duration::from_secs(1),
            ..GRANT
        };
        let cases: &[&[ClaimAccess<'_>]] = &[
            &[],
            &[denied],
            &[stale],
            &[GRANT, GRANT],
            &[GRANT, denied],
            &[denied, GRANT],
        ];
        for access in cases {
            no_lookup(
                TARGET.guild_id,
                REQUEST.staff_user_id,
                REQUEST,
                access,
                &[CLEAR],
            );
        }
    }

    #[test]
    fn rejects_rebound_actor_guild_target_and_interaction_before_lookup() {
        let staff = REQUEST.staff_user_id;
        let guild = TARGET.guild_id;
        no_lookup("guild-a", staff, REQUEST, &[GRANT], &[CLEAR]);
        no_lookup(guild, "staff-d", REQUEST, &[GRANT], &[CLEAR]);
        for target in changed_targets("other") {
            let grant = ClaimAccess {
                request: ClaimInteraction { target, ..REQUEST },
                ..GRANT
            };
            no_lookup(guild, staff, REQUEST, &[grant], &[CLEAR]);
        }
        for request in [
            ClaimInteraction {
                staff_user_id: "staff-d",
                ..REQUEST
            },
            ClaimInteraction {
                interaction_id: "42",
                ..REQUEST
            },
        ] {
            no_lookup(
                guild,
                staff,
                REQUEST,
                &[ClaimAccess { request, ..GRANT }],
                &[CLEAR],
            );
        }
    }

    #[test]
    fn matching_malformed_evidence_never_reaches_private_state() {
        for bad in ["", "*", "a:b", "x y", "a\0b"] {
            let reject = |request: ClaimInteraction<'_>| {
                let key = format!("interaction:{}", request.interaction_id);
                no_lookup(
                    request.target.guild_id,
                    request.staff_user_id,
                    request,
                    &[ClaimAccess { request, ..GRANT }],
                    &[InteractionCheck {
                        interaction_key: &key,
                        ..CLEAR
                    }],
                );
            };
            for target in changed_targets(bad) {
                reject(ClaimInteraction { target, ..REQUEST });
            }
            reject(ClaimInteraction {
                staff_user_id: bad,
                ..REQUEST
            });
            reject(ClaimInteraction {
                interaction_id: bad,
                ..REQUEST
            });
        }
    }

    #[test]
    fn unknown_replayed_or_wrong_global_key_stops_before_lookup() {
        let spent = InteractionCheck {
            unclaimed: false,
            ..CLEAR
        };
        let stale = InteractionCheck {
            as_of: UNIX_EPOCH - Duration::from_secs(1),
            ..CLEAR
        };
        let wrong = InteractionCheck {
            interaction_key: "interaction:42",
            ..CLEAR
        };
        let cases: &[&[InteractionCheck<'_>]] = &[
            &[],
            &[spent],
            &[stale],
            &[wrong],
            &[CLEAR, CLEAR],
            &[CLEAR, spent],
        ];
        for replay in cases {
            no_lookup(
                TARGET.guild_id,
                REQUEST.staff_user_id,
                REQUEST,
                &[GRANT],
                replay,
            );
        }
    }

    #[test]
    fn requires_one_current_exact_ticket_even_after_authorization() {
        assert!(preview(&[]).is_none());
        assert!(preview(&[OPEN, OPEN]).is_none());
        for target in changed_targets("other") {
            let foreign = TicketState { target, ..OPEN };
            assert!(preview(&[foreign]).is_none());
            assert!(preview(&[OPEN, foreign]).is_none());
        }
        for as_of in [
            UNIX_EPOCH - Duration::from_secs(1),
            UNIX_EPOCH + Duration::from_secs(1),
        ] {
            assert!(preview(&[TicketState { as_of, ..OPEN }]).is_none());
        }
    }

    #[test]
    fn never_overwrites_a_claim_or_reopens_a_ticket() {
        for status in [
            "claimed", "pending", "closed", "archived", "OPEN", "open ", "unknown",
        ] {
            assert!(preview(&[TicketState { status, ..OPEN }]).is_none());
        }
        for actor in ["", REQUEST.staff_user_id, "other-staff"] {
            assert!(preview(&[TicketState {
                claimed_by_user_id: Some(actor),
                ..OPEN
            }])
            .is_none());
        }
        assert!(preview(&[TicketState {
            closed_at: Some(UNIX_EPOCH),
            ..OPEN
        }])
        .is_none());
    }
}
