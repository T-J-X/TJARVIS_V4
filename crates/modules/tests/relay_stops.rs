//! Synthetic observations only. A positive consent check grants no delivery authority.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::alliance::{
    relay_consent, AllianceState, GlobalRelayStop, RelayMembership, RelayScope,
};

const FORWARD: RelayScope<'static> = RelayScope {
    alliance_id: "group",
    source_guild_id: "east",
    target_guild_id: "west",
};
const REVERSE: RelayScope<'static> = RelayScope {
    source_guild_id: FORWARD.target_guild_id,
    target_guild_id: FORWARD.source_guild_id,
    ..FORWARD
};

fn member(scope: RelayScope<'static>, as_of: SystemTime) -> RelayMembership<'static> {
    RelayMembership {
        alliance_id: scope.alliance_id,
        guild_id: scope.source_guild_id,
        peer_guild_id: scope.target_guild_id,
        status: "active",
        admission_verified: true,
        owner_or_admin_activated: true,
        consent_confirmed: true,
        relay_opted_in: true,
        emergency_disabled: Some(false),
        as_of,
    }
}

fn both(
    now: SystemTime,
    global: GlobalRelayStop,
    alliance: Option<AllianceState<'_>>,
    east: Option<RelayMembership<'_>>,
    west: Option<RelayMembership<'_>>,
) -> [bool; 2] {
    [(FORWARD, east, west), (REVERSE, west, east)].map(|(scope, source, target)| {
        relay_consent(scope, now, Some(global), alliance, source, target).is_some()
    })
}

#[test]
fn clearing_the_global_stop_preserves_all_three_local_switches() {
    let switches = [Some(false), Some(true), None];
    let retry = UNIX_EPOCH + Duration::from_micros(1);
    for group in switches {
        for east in switches {
            for west in switches {
                let local = [group, east, west];
                for (now, stopped) in [(UNIX_EPOCH, true), (retry, false)] {
                    let global = GlobalRelayStop {
                        disabled: Some(stopped),
                        as_of: now,
                    };
                    let alliance = AllianceState {
                        alliance_id: FORWARD.alliance_id,
                        status: "active",
                        emergency_disabled: group,
                        as_of: now,
                    };
                    let a = RelayMembership {
                        emergency_disabled: east,
                        ..member(FORWARD, now)
                    };
                    let b = RelayMembership {
                        emergency_disabled: west,
                        ..member(REVERSE, now)
                    };
                    let expected = !stopped && local == [Some(false); 3];
                    assert_eq!(
                        both(now, global, Some(alliance), Some(a), Some(b)),
                        [expected; 2],
                        "global stop {stopped}, local stops {local:?}"
                    );
                }
            }
        }
    }
}

// Only case zero is complete, current and affirmative. The alternatives
// withhold the whole membership or change one fact at a time.
fn alternatives(m: RelayMembership<'static>) -> [Option<RelayMembership<'static>>; 8] {
    [
        Some(m),
        None,
        Some(RelayMembership {
            as_of: UNIX_EPOCH,
            ..m
        }),
        Some(RelayMembership {
            status: "suspended",
            ..m
        }),
        Some(RelayMembership {
            admission_verified: false,
            ..m
        }),
        Some(RelayMembership {
            owner_or_admin_activated: false,
            ..m
        }),
        Some(RelayMembership {
            consent_confirmed: false,
            ..m
        }),
        Some(RelayMembership {
            relay_opted_in: false,
            ..m
        }),
    ]
}

#[test]
fn fresh_global_clearance_cannot_replace_consent_or_activation_at_either_endpoint() {
    let now = UNIX_EPOCH + Duration::from_micros(1);
    let clear = GlobalRelayStop {
        disabled: Some(false),
        as_of: now,
    };
    let current = AllianceState {
        alliance_id: FORWARD.alliance_id,
        status: "active",
        emergency_disabled: Some(false),
        as_of: now,
    };
    let alliances = [
        Some(current),
        None,
        Some(AllianceState {
            as_of: UNIX_EPOCH,
            ..current
        }),
        Some(AllianceState {
            status: "disabled",
            ..current
        }),
    ];
    let east = alternatives(member(FORWARD, now));
    let west = alternatives(member(REVERSE, now));
    for (i, alliance) in alliances.into_iter().enumerate() {
        for (j, a) in east.into_iter().enumerate() {
            for (k, b) in west.into_iter().enumerate() {
                assert_eq!(
                    both(now, clear, alliance, a, b),
                    [i == 0 && j == 0 && k == 0; 2],
                    "alliance case {i}, east case {j}, west case {k}"
                );
            }
        }
    }
}
