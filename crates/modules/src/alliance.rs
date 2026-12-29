//! Offline relay consent check. No messages, admission secrets or side effects.

use std::time::SystemTime;

/// The platform pins this exact route independently of the supplied evidence.
#[derive(Clone, Copy)]
pub struct RelayScope<'a> {
    pub alliance_id: &'a str,
    pub source_guild_id: &'a str,
    pub target_guild_id: &'a str,
}

/// Independent platform result for the incident switch
/// `cross_server_alliance.disable_global` at one trusted evaluation instant.
/// A guild's enabled flag cannot establish that this global stop is clear.
#[derive(Clone, Copy)]
pub struct GlobalRelayStop {
    pub disabled: Option<bool>,
    pub as_of: SystemTime,
}

#[derive(Clone, Copy)]
pub struct AllianceState<'a> {
    pub alliance_id: &'a str,
    pub status: &'a str,
    pub emergency_disabled: Option<bool>,
    pub as_of: SystemTime,
}

/// Trusted projection of one actual membership and its checks for this peer.
/// Confirm admission, owner/admin activation, consent and relay opt-in separately
/// for each guild. A grant to publish settings cannot stand in for activation.
/// Supply only the admission result. Never pass a join code or its hash.
#[derive(Clone, Copy)]
pub struct RelayMembership<'a> {
    pub alliance_id: &'a str,
    pub guild_id: &'a str,
    pub peer_guild_id: &'a str,
    pub status: &'a str,
    pub admission_verified: bool,
    pub owner_or_admin_activated: bool,
    pub consent_confirmed: bool,
    pub relay_opted_in: bool,
    pub emergency_disabled: Option<bool>,
    pub as_of: SystemTime,
}

impl RelayMembership<'_> {
    fn confirms(self, alliance: &str, guild: &str, peer: &str, as_of: SystemTime) -> bool {
        self.alliance_id == alliance
            && self.guild_id == guild
            && self.peer_guild_id == peer
            && self.as_of == as_of
            && self.status == "active"
            && self.emergency_disabled == Some(false)
            && self.admission_verified
            && self.owner_or_admin_activated
            && self.consent_confirmed
            && self.relay_opted_in
    }
}

/// A transient observation for this evaluation only. It grants no authority
/// to relay. Access, permissions, provenance, audit, per-alliance limits and
/// idempotent platform delivery remain independent obligations.
pub struct BilateralConsent {
    _private: (),
}

/// Recheck on every attempt, including retries. Each source must confirm its
/// evidence for the trusted evaluation instant `as_of`, independent of when
/// the record was created. Supply None for missing, ambiguous or uncertain
/// evidence. A previous positive result cannot establish current consent.
pub fn relay_consent(
    scope: RelayScope<'_>,
    as_of: SystemTime,
    global_stop: Option<GlobalRelayStop>,
    alliance: Option<AllianceState<'_>>,
    source: Option<RelayMembership<'_>>,
    target: Option<RelayMembership<'_>>,
) -> Option<BilateralConsent> {
    let stop = global_stop?;
    if stop.as_of != as_of || stop.disabled != Some(false) {
        return None;
    }
    let alliance = alliance?;
    let RelayScope {
        alliance_id,
        source_guild_id: from,
        target_guild_id: to,
    } = scope;
    if from == to
        || ![alliance_id, from, to]
            .into_iter()
            .all(|id| id != "*" && crate::valid_key_segment(id))
        || alliance.alliance_id != alliance_id
        || alliance.as_of != as_of
        || alliance.status != "active"
        || alliance.emergency_disabled != Some(false)
        || !source?.confirms(alliance_id, from, to, as_of)
        || !target?.confirms(alliance_id, to, from, as_of)
    {
        return None;
    }
    Some(BilateralConsent { _private: () })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const SCOPE: RelayScope<'static> = RelayScope {
        alliance_id: "alliance-1",
        source_guild_id: "guild-a",
        target_guild_id: "guild-b",
    };
    const CLEAR: GlobalRelayStop = GlobalRelayStop {
        disabled: Some(false),
        as_of: UNIX_EPOCH,
    };
    const ALLIANCE: AllianceState<'static> = AllianceState {
        alliance_id: SCOPE.alliance_id,
        status: "active",
        emergency_disabled: Some(false),
        as_of: UNIX_EPOCH,
    };
    const A: RelayMembership<'static> = RelayMembership {
        alliance_id: SCOPE.alliance_id,
        guild_id: SCOPE.source_guild_id,
        peer_guild_id: SCOPE.target_guild_id,
        status: "active",
        admission_verified: true,
        owner_or_admin_activated: true,
        consent_confirmed: true,
        relay_opted_in: true,
        emergency_disabled: Some(false),
        as_of: UNIX_EPOCH,
    };
    const B: RelayMembership<'static> = RelayMembership {
        guild_id: A.peer_guild_id,
        peer_guild_id: A.guild_id,
        ..A
    };

    fn both_directions(
        alliance: Option<AllianceState<'_>>,
        a: Option<RelayMembership<'_>>,
        b: Option<RelayMembership<'_>>,
        expected: bool,
    ) {
        let reverse = RelayScope {
            source_guild_id: SCOPE.target_guild_id,
            target_guild_id: SCOPE.source_guild_id,
            ..SCOPE
        };
        for (scope, from, to) in [(SCOPE, a, b), (reverse, b, a)] {
            let result = relay_consent(scope, UNIX_EPOCH, Some(CLEAR), alliance, from, to);
            assert_eq!(result.is_some(), expected);
        }
    }

    #[test]
    fn both_memberships_and_alliance_must_be_present_and_active() {
        both_directions(Some(ALLIANCE), Some(A), Some(B), true);
        both_directions(None, Some(A), Some(B), false);
        both_directions(Some(ALLIANCE), None, Some(B), false);
        for status in ["disabled", "archived", "ACTIVE", "unknown"] {
            let alliance = AllianceState { status, ..ALLIANCE };
            both_directions(Some(alliance), Some(A), Some(B), false);
        }
        for status in [
            "pending",
            "suspended",
            "left",
            "removed",
            "active ",
            "unknown",
        ] {
            let a = RelayMembership { status, ..A };
            both_directions(Some(ALLIANCE), Some(a), Some(B), false);
        }
    }

    #[test]
    fn either_endpoint_can_withhold_or_revoke_each_confirmation() {
        for a in [
            RelayMembership {
                admission_verified: false,
                ..A
            },
            RelayMembership {
                owner_or_admin_activated: false,
                ..A
            },
            RelayMembership {
                consent_confirmed: false,
                ..A
            },
            RelayMembership {
                relay_opted_in: false,
                ..A
            },
        ] {
            both_directions(Some(ALLIANCE), Some(a), Some(B), false);
        }
        for emergency_disabled in [Some(true), None] {
            let b = RelayMembership {
                emergency_disabled,
                ..B
            };
            both_directions(Some(ALLIANCE), Some(A), Some(b), false);
            let alliance = AllianceState {
                emergency_disabled,
                ..ALLIANCE
            };
            both_directions(Some(alliance), Some(A), Some(B), false);
        }
    }

    #[test]
    fn evidence_cannot_be_substituted_between_routes() {
        both_directions(Some(ALLIANCE), Some(A), Some(A), false);
        both_directions(Some(ALLIANCE), Some(B), Some(A), false);
        let foreign = AllianceState {
            alliance_id: "alliance-2",
            ..ALLIANCE
        };
        both_directions(Some(foreign), Some(A), Some(B), false);
        for a in [
            RelayMembership {
                alliance_id: foreign.alliance_id,
                ..A
            },
            RelayMembership {
                guild_id: "guild-c",
                ..A
            },
            RelayMembership {
                peer_guild_id: "guild-c",
                ..A
            },
        ] {
            both_directions(Some(ALLIANCE), Some(a), Some(B), false);
        }
    }

    #[test]
    fn matching_bad_keys_and_self_relays_still_fail() {
        for id in [A.guild_id, "", "*", "guild:b", "guild b", "b\0"] {
            let scope = RelayScope {
                target_guild_id: id,
                ..SCOPE
            };
            let a = RelayMembership {
                peer_guild_id: id,
                ..A
            };
            let b = RelayMembership { guild_id: id, ..B };
            assert!(relay_consent(
                scope,
                UNIX_EPOCH,
                Some(CLEAR),
                Some(ALLIANCE),
                Some(a),
                Some(b),
            )
            .is_none());
        }
    }

    #[test]
    fn global_stop_requires_explicit_clearance_for_the_evaluation_instant() {
        let check = |stop| relay_consent(SCOPE, UNIX_EPOCH, stop, Some(ALLIANCE), Some(A), Some(B));
        assert!(check(Some(CLEAR)).is_some());
        assert!(check(None).is_none());
        for disabled in [Some(true), None] {
            let stop = GlobalRelayStop { disabled, ..CLEAR };
            assert!(check(Some(stop)).is_none());
        }
        let tick = Duration::from_secs(1);
        for as_of in [UNIX_EPOCH - tick, UNIX_EPOCH + tick] {
            let stop = GlobalRelayStop { as_of, ..CLEAR };
            assert!(check(Some(stop)).is_none());
        }
    }

    #[test]
    fn retry_requires_fresh_confirmations_even_when_old_snapshots_agree() {
        let tick = Duration::from_secs(1);
        for as_of in [UNIX_EPOCH - tick, UNIX_EPOCH + tick] {
            let alliance = AllianceState { as_of, ..ALLIANCE };
            let a = RelayMembership { as_of, ..A };
            both_directions(Some(alliance), Some(A), Some(B), false);
            both_directions(Some(ALLIANCE), Some(a), Some(B), false);
            let clear = GlobalRelayStop { as_of, ..CLEAR };
            assert!(
                relay_consent(SCOPE, as_of, Some(clear), Some(ALLIANCE), Some(A), Some(B))
                    .is_none()
            );
        }
    }
}
