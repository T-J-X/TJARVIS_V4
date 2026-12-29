//! An existing member response needs a current Events plan and fresh member
//! decisions. This read has no gateway frame, subscription or delivery.
use super::{plan, rows, CompiledRuntimeConfig, RuntimeConfigInputs};
use std::time::UNIX_EPOCH;
use tjarvis_bot::events::preview_compiled_rsvp_change;
use tjarvis_modules::events::{
    rsvp_change::{
        Answer, ChangeAccess, Member, ReadScope, RecordedRsvp, RsvpChange, RsvpRead,
        SignupEligibility,
    },
    rsvps::{RsvpRow, RsvpSnapshot},
    EventInstance,
};

const GUILD: &str = "guild-a";
const EVENTS: &str = "events";
// The caller obtains this version independently of the plan being checked.
const CURRENT: u64 = 42;
const MEMBER: Member<'static> = Member {
    snapshot: RsvpSnapshot {
        guild_id: GUILD,
        event_instance_id: "workshop",
        as_of: UNIX_EPOCH,
    },
    user_id: "attendee",
};
const CHANGE: RsvpChange<'static> = RsvpChange {
    expected: Answer {
        status: "maybe",
        source: "dashboard",
    },
    expected_updated_at: UNIX_EPOCH,
    selected: Answer {
        status: "going",
        source: "discord_button",
    },
};
const ACCESS: ChangeAccess<'static> = ChangeAccess {
    member: MEMBER,
    events_enabled: true,
    entitled: true,
    can_change_own: true,
};
const ELIGIBILITY: SignupEligibility<'static> = SignupEligibility {
    member: MEMBER,
    change: CHANGE,
    signups_open: true,
    eligible: true,
    response_authorized: true,
};

fn inputs(guild: &str, previous: i64, grant: &str) -> RuntimeConfigInputs {
    let mut input = rows(guild, previous, "live", &[grant]);
    input.module_settings.clear();
    input
}

fn no_read(
    config: &CompiledRuntimeConfig,
    current: u64,
    access: Option<ChangeAccess<'_>>,
    eligibility: Option<SignupEligibility<'_>>,
) {
    assert!(preview_compiled_rsvp_change(
        config,
        current,
        MEMBER,
        CHANGE,
        access,
        eligibility,
        |_, _| panic!("denied preview attempted a member lookup"),
    )
    .is_none());
}

fn reject(config: &CompiledRuntimeConfig, current: u64) {
    no_read(config, current, Some(ACCESS), Some(ELIGIBILITY));
}

fn own_only(config: &CompiledRuntimeConfig, current: u64) {
    assert!(config.event_routes.is_empty());
    let answers = [RecordedRsvp {
        row: RsvpRow {
            snapshot: MEMBER.snapshot,
            user_id: MEMBER.user_id,
            status: CHANGE.expected.status,
            source: CHANGE.expected.source,
        },
        updated_at: CHANGE.expected_updated_at,
    }];
    let mut requested = false;
    let preview = preview_compiled_rsvp_change(
        config,
        current,
        MEMBER,
        CHANGE,
        Some(ACCESS),
        Some(ELIGIBILITY),
        |who, scope| {
            requested = true;
            assert!(who == MEMBER);
            assert!(scope == ReadScope::Own);
            Some(RsvpRead {
                scope,
                snapshot: MEMBER.snapshot,
                instance: EventInstance {
                    guild_id: GUILD,
                    id: MEMBER.snapshot.event_instance_id,
                    status: "scheduled",
                },
                responses: &answers,
            })
        },
    )
    .expect("authorized existing response");
    assert!(requested);
    assert!(preview.before == CHANGE.expected && preview.after == CHANGE.selected);
    assert!(preview.totals.is_none());
}

#[test]
fn active_and_trial_plans_allow_only_the_members_own_response() {
    for state in ["active", "trial"] {
        own_only(&plan(inputs(GUILD, 41, state)), CURRENT);
    }
}

#[test]
fn a_fresh_plan_cannot_borrow_a_previous_or_unrelated_grant() {
    let mut input = inputs(GUILD, 42, "active");
    own_only(&plan(input.clone()), CURRENT + 1);
    let grant = input
        .entitlements
        .iter()
        .position(|row| row.module_id == EVENTS)
        .unwrap();
    let removed = input.entitlements.remove(grant);
    let missing = plan(input.clone());
    assert!(!missing.enabled_modules.is_empty());
    reject(&missing, CURRENT + 1);

    input.entitlements.push(removed.clone());
    input.entitlements.push(removed);
    reject(&plan(input), CURRENT + 1);
    reject(&plan(inputs(GUILD, 42, "revoked")), CURRENT + 1);

    let mut disabled = inputs(GUILD, 42, "active");
    disabled
        .guild_modules
        .iter_mut()
        .find(|row| row.module_id == EVENTS)
        .unwrap()
        .state = "disabled".into();
    reject(&plan(disabled), CURRENT + 1);
}

#[test]
fn only_the_current_guild_and_worker_version_can_reach_the_member() {
    reject(&plan(inputs("guild-b", 41, "active")), CURRENT);
    let mut config = plan(inputs(GUILD, 41, "active"));
    reject(&config, CURRENT - 1);
    reject(&config, CURRENT + 1);
    let limit = i64::MAX as u64;
    own_only(&plan(inputs(GUILD, i64::MAX - 1, "active")), limit);
    for invalid in [0, limit + 1, u64::MAX] {
        config.version = invalid;
        reject(&config, invalid);
    }
}

#[test]
fn aggregate_and_entry_evidence_must_agree_unambiguously() {
    let config = plan(inputs(GUILD, 41, "active"));
    let index = config
        .compiled_modules
        .iter()
        .position(|row| row.module_id == EVENTS)
        .unwrap();
    let corruptions: [fn(&mut CompiledRuntimeConfig, usize); 8] = [
        |p, _| p.enabled_modules.retain(|id| id != EVENTS),
        |p, _| p.enabled_modules.push(EVENTS.into()),
        |p, _| p.disabled_modules.push(EVENTS.into()),
        |p, _| p.entitlement_locked_modules.push(EVENTS.into()),
        |p, _| p.compiled_modules.retain(|row| row.module_id != EVENTS),
        |p, i| p.compiled_modules.push(p.compiled_modules[i].clone()),
        |p, i| p.compiled_modules[i].enabled = false,
        |p, i| p.compiled_modules[i].locked_by_entitlement = true,
    ];
    for corrupt in corruptions {
        let mut changed = config.clone();
        corrupt(&mut changed, index);
        reject(&changed, CURRENT);
    }
}

#[test]
fn a_live_grant_cannot_supply_member_authority_or_response_approval() {
    let config = plan(inputs(GUILD, 41, "active"));
    no_read(&config, CURRENT, None, Some(ELIGIBILITY));
    no_read(&config, CURRENT, Some(ACCESS), None);
    // The adapter must not overwrite a negative member decision with
    // positive aggregate or per-module evidence from the worker.
    for denied in [
        ChangeAccess {
            can_change_own: false,
            ..ACCESS
        },
        ChangeAccess {
            events_enabled: false,
            ..ACCESS
        },
        ChangeAccess {
            entitled: false,
            ..ACCESS
        },
    ] {
        no_read(&config, CURRENT, Some(denied), Some(ELIGIBILITY));
    }
    let blocked = SignupEligibility {
        response_authorized: false,
        ..ELIGIBILITY
    };
    no_read(&config, CURRENT, Some(ACCESS), Some(blocked));
}
