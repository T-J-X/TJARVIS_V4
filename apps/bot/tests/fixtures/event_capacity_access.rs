//! A paid module grant alone cannot open an organizer's private totals.
use super::{plan, rows, CompiledRuntimeConfig};
use std::time::UNIX_EPOCH;
use tjarvis_bot::events::preview_compiled_capacity;
use tjarvis_modules::events::{
    capacity::{CapacityAccess, CapacityInstance, CapacityPreview, CapacityRead},
    rsvp_change::Member,
    rsvps::{RsvpRow, RsvpSnapshot},
    EventInstance,
};

const SLOT: RsvpSnapshot<'static> = RsvpSnapshot {
    guild_id: "guild-a",
    event_instance_id: "team-b",
    as_of: UNIX_EPOCH,
};
const EDITOR: Member<'static> = Member {
    snapshot: SLOT,
    user_id: "organizer",
};
const ALLOW: CapacityAccess<'static> = CapacityAccess {
    editor: EDITOR,
    events_enabled: true,
    paid_entitled: true,
    organizer_authorized: true,
    private_totals_authorized: true,
};

fn compiled(guild: &str, state: &str) -> CompiledRuntimeConfig {
    let mut inputs = rows(guild, 41, "live", &[state]);
    inputs.module_settings.clear();
    plan(inputs)
}

fn no_read(plan: &CompiledRuntimeConfig, version: u64, access: CapacityAccess<'_>) {
    assert!(
        preview_compiled_capacity(plan, version, EDITOR, &[access], |_| {
            panic!("denied organizer reached the roster")
        })
        .is_none()
    );
}

#[test]
fn an_active_plan_and_fresh_independent_approval_open_one_occurrence() {
    let plan = compiled(SLOT.guild_id, "active");
    let instances = [CapacityInstance {
        instance: EventInstance {
            guild_id: SLOT.guild_id,
            id: SLOT.event_instance_id,
            status: "scheduled",
        },
        as_of: SLOT.as_of,
        capacity: Some(1),
    }];
    let responses = [RsvpRow {
        snapshot: SLOT,
        user_id: "guest",
        status: "going",
        source: "discord_button",
    }];
    let compare = |snapshot| {
        preview_compiled_capacity(&plan, 42, EDITOR, &[ALLOW], |requested| {
            assert!(requested == EDITOR);
            Some(CapacityRead {
                snapshot,
                instances: &instances,
                responses: &responses,
            })
        })
    };
    assert_eq!(
        compare(SLOT),
        Some(CapacityPreview::Equal {
            going: 1,
            capacity: 1
        })
    );
    assert!(compare(RsvpSnapshot {
        event_instance_id: "team-a",
        ..SLOT
    })
    .is_none());
}

#[test]
fn a_retry_checks_the_plan_and_both_private_permissions_before_reading() {
    let current = compiled(SLOT.guild_id, "active");
    no_read(&compiled("guild-b", "active"), 42, ALLOW);
    no_read(&current, 43, ALLOW);
    no_read(&compiled(SLOT.guild_id, "revoked"), 42, ALLOW);
    let mut inputs = rows(SLOT.guild_id, 41, "live", &["active"]);
    inputs.module_settings.clear();
    inputs.entitlements.retain(|row| row.module_id != "events");
    let without_events = plan(inputs);
    assert!(!without_events.enabled_modules.is_empty());
    no_read(&without_events, 42, ALLOW);
    for decision in [
        CapacityAccess {
            paid_entitled: false,
            ..ALLOW
        },
        CapacityAccess {
            organizer_authorized: false,
            ..ALLOW
        },
        CapacityAccess {
            private_totals_authorized: false,
            ..ALLOW
        },
    ] {
        no_read(&current, 42, decision);
    }
}
