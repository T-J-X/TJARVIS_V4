//! Offline readiness only. There is no role assignment or gateway action.
use super::{plan, rows, Capability, DispatchContext};
use std::time::UNIX_EPOCH;
use tjarvis_bot::events::check_compiled_attendee_role;
use tjarvis_modules::events::{
    attendee_role::{
        AttendanceCheck, AttendeeRole, MembershipCheck, RoleAccess, RoleCheck, RoleRead,
    },
    rsvp_change::Member,
    rsvps::RsvpSnapshot,
};

const GUILD: &str = "guild-a";
const TARGET: AttendeeRole<'static> = AttendeeRole {
    attendee: Member {
        user_id: "participant",
        snapshot: RsvpSnapshot {
            guild_id: GUILD,
            event_instance_id: "team-a",
            as_of: UNIX_EPOCH,
        },
    },
    role_id: "attendee",
};
const REVIEW: RoleAccess<'static> = RoleAccess {
    target: TARGET,
    reviewer_user_id: "organizer",
    events_enabled: true,
    paid_entitled: true,
    attendee_roles_enabled: true,
    private_review_authorized: true,
};

fn context(guild: &str, capability: Capability) -> DispatchContext {
    DispatchContext {
        guild_id: Some(guild.into()),
        shard_id: None,
        event_sequence: None,
        capabilities: vec![capability],
    }
}

#[test]
fn neither_a_paid_plan_nor_event_management_can_replace_role_permission() {
    let current = plan(rows(GUILD, 41, "live", &["active"]));
    let mut reduced = rows(GUILD, 42, "live", &["active"]);
    reduced.entitlements.retain(|e| e.module_id != "events");
    let revoked = plan(reduced);
    assert!(!revoked.enabled_modules.is_empty());
    let grant = context(GUILD, Capability::DiscordRolesManage);
    let deny = |plan, version, ctx: &DispatchContext, review| {
        assert!(!check_compiled_attendee_role(
            plan,
            version,
            ctx,
            "organizer",
            TARGET,
            &[review],
            |_| panic!("denied reviewer reached private attendance")
        ));
    };
    deny(&current, 43, &grant, REVIEW);
    deny(&revoked, 43, &grant, REVIEW);
    deny(
        &current,
        42,
        &context("guild-b", Capability::DiscordRolesManage),
        REVIEW,
    );
    deny(
        &current,
        42,
        &context(GUILD, Capability::DiscordEventsManage),
        REVIEW,
    );
    deny(
        &current,
        42,
        &context(GUILD, Capability::Custom("discord.roles.manage".into())),
        REVIEW,
    );
    deny(
        &current,
        42,
        &grant,
        RoleAccess {
            private_review_authorized: false,
            ..REVIEW
        },
    );
    deny(
        &current,
        42,
        &grant,
        RoleAccess {
            attendee_roles_enabled: false,
            ..REVIEW
        },
    );
}

#[test]
fn recheck_attendance_and_hierarchy_for_this_occurrence_on_every_attempt() {
    let plan = plan(rows(GUILD, 41, "live", &["active"]));
    let context = context(GUILD, Capability::DiscordRolesManage);
    let check = |attending, position| {
        let attendance = [AttendanceCheck {
            target: TARGET,
            currently_attending: attending,
            eligible_for_role: true,
        }];
        let memberships = [MembershipCheck {
            target: TARGET,
            current_member: true,
            already_held: Some(false),
        }];
        let roles = [RoleCheck {
            target: TARGET,
            current_and_complete: true,
            can_manage_roles: true,
            managed: Some(false),
            manually_assignable: true,
            target_position: Some(4),
            bot_position: position,
        }];
        check_compiled_attendee_role(&plan, 42, &context, "organizer", TARGET, &[REVIEW], |who| {
            assert!(who == TARGET);
            Some(RoleRead {
                attendance: &attendance,
                memberships: &memberships,
                roles: &roles,
            })
        })
    };
    assert!(check(true, Some(5)));
    assert!(!check(false, Some(5)));
    assert!(!check(true, Some(4)));
    assert!(!check(true, None));
}
