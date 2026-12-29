use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::events::{
    attendee_role::{
        check_attendee_role, AttendanceCheck, AttendeeRole, MembershipCheck, RoleAccess, RoleCheck,
        RoleRead,
    },
    rsvp_change::Member,
    rsvps::{preview_rsvps, RsvpRow, RsvpSnapshot},
    EventInstance,
};

const SCOPE: RsvpSnapshot<'static> = RsvpSnapshot {
    guild_id: "guild-A",
    event_instance_id: "slot-A",
    as_of: UNIX_EPOCH,
};
const TARGET: AttendeeRole<'static> = AttendeeRole {
    attendee: Member {
        snapshot: SCOPE,
        user_id: "guest",
    },
    role_id: "badge",
};
const REVIEWER: &str = "organizer";
const ACCESS: RoleAccess<'static> = RoleAccess {
    reviewer_user_id: REVIEWER,
    target: TARGET,
    events_enabled: true,
    paid_entitled: true,
    attendee_roles_enabled: true,
    private_review_authorized: true,
};
const ATTENDANCE: AttendanceCheck<'static> = AttendanceCheck {
    target: TARGET,
    currently_attending: true,
    eligible_for_role: true,
};
const MEMBER: MembershipCheck<'static> = MembershipCheck {
    target: TARGET,
    current_member: true,
    already_held: Some(false),
};
const ROLE: RoleCheck<'static> = RoleCheck {
    target: TARGET,
    current_and_complete: true,
    can_manage_roles: true,
    managed: Some(false),
    manually_assignable: true,
    target_position: Some(4),
    bot_position: Some(5),
};

fn check(
    target: AttendeeRole<'_>,
    attendance: &[AttendanceCheck<'_>],
    memberships: &[MembershipCheck<'_>],
    roles: &[RoleCheck<'_>],
) -> bool {
    let access = RoleAccess { target, ..ACCESS };
    check_attendee_role(REVIEWER, target, &[access], |requested| {
        assert!(requested == target);
        Some(RoleRead {
            attendance,
            memberships,
            roles,
        })
    })
}

fn denied(reviewer: &str, target: AttendeeRole<'_>, decisions: &[RoleAccess<'_>]) {
    assert!(!check_attendee_role(
        reviewer,
        target,
        decisions,
        |_| panic!("private read")
    ));
}

#[test]
fn rechecks_exact_private_access_and_live_feature_before_lookup() {
    assert!(check(TARGET, &[ATTENDANCE], &[MEMBER], &[ROLE]));
    denied(REVIEWER, TARGET, &[]);
    denied(REVIEWER, TARGET, &[ACCESS, ACCESS]);
    denied("someone-else", TARGET, &[ACCESS]);
    let revoked = |change: fn(&mut RoleAccess<'static>)| {
        let mut decision = ACCESS;
        change(&mut decision);
        denied(REVIEWER, TARGET, &[decision]);
        denied(REVIEWER, TARGET, &[ACCESS, decision]);
    };
    revoked(|a| a.events_enabled = false);
    revoked(|a| a.paid_entitled = false);
    revoked(|a| a.attendee_roles_enabled = false);
    revoked(|a| a.private_review_authorized = false);
    assert!(!check_attendee_role(REVIEWER, TARGET, &[ACCESS], |_| None));
}

#[test]
fn going_cannot_establish_attendance_or_role_eligibility() {
    let instance = EventInstance {
        guild_id: SCOPE.guild_id,
        id: SCOPE.event_instance_id,
        status: "live",
    };
    let going = RsvpRow {
        snapshot: SCOPE,
        user_id: TARGET.attendee.user_id,
        status: "going",
        source: "discord_button",
    };
    let counts = preview_rsvps(SCOPE, instance, Some(&[going])).unwrap();
    assert_eq!(counts.going, 1);
    let ready = |attendance: &[AttendanceCheck<'_>]| check(TARGET, attendance, &[MEMBER], &[ROLE]);
    assert!(!ready(&[]));
    assert!(!ready(&[ATTENDANCE, ATTENDANCE]));
    let mut absent = ATTENDANCE;
    absent.currently_attending = false;
    assert!(!ready(&[absent]));
    let mut ineligible = ATTENDANCE;
    ineligible.eligible_for_role = false;
    assert!(!ready(&[ineligible]));
    assert!(ready(&[ATTENDANCE]));
}

#[test]
fn membership_and_role_ownership_must_be_known_on_every_retry() {
    let ready = |members: &[MembershipCheck<'_>]| check(TARGET, &[ATTENDANCE], members, &[ROLE]);
    assert!(ready(&[MEMBER]));
    assert!(!ready(&[]));
    assert!(!ready(&[MEMBER, MEMBER]));
    let mut left = MEMBER;
    left.current_member = false;
    assert!(!ready(&[left]));
    for already_held in [Some(true), None] {
        assert!(!ready(&[MembershipCheck {
            already_held,
            ..MEMBER
        }]));
    }
}

#[test]
fn managed_missing_ambiguous_and_unreachable_roles_never_clear() {
    let ready = |roles: &[RoleCheck<'_>]| check(TARGET, &[ATTENDANCE], &[MEMBER], roles);
    assert!(ready(&[ROLE]));
    assert!(!ready(&[]));
    assert!(!ready(&[ROLE, ROLE]));
    let blocked = |change: fn(&mut RoleCheck<'static>)| {
        let mut role = ROLE;
        change(&mut role);
        assert!(!ready(&[role]));
        assert!(!ready(&[ROLE, role]));
    };
    blocked(|r| r.current_and_complete = false);
    blocked(|r| r.can_manage_roles = false);
    blocked(|r| r.managed = Some(true));
    blocked(|r| r.managed = None);
    blocked(|r| r.manually_assignable = false);
    blocked(|r| r.target_position = None);
    blocked(|r| r.bot_position = None);
    blocked(|r| r.target_position = r.bot_position);
    blocked(|r| r.bot_position = Some(3));
}

#[test]
fn rejects_default_and_ambiguous_targets_even_with_matching_approval() {
    let invalid = |change: fn(&mut RoleAccess<'static>)| {
        let mut access = ACCESS;
        change(&mut access);
        denied(access.reviewer_user_id, access.target, &[access]);
    };
    invalid(|a| a.reviewer_user_id = "*");
    invalid(|a| a.target.attendee.user_id = "<@guest>");
    invalid(|a| a.target.attendee.snapshot.guild_id = "guild-A,*");
    invalid(|a| a.target.attendee.snapshot.event_instance_id = "");
    invalid(|a| a.target.role_id = "badge:other");
    invalid(|a| a.target.role_id = SCOPE.guild_id);
}

#[test]
fn same_ids_across_guilds_and_retries_require_independent_current_evidence() {
    let separate = |change: fn(&mut AttendeeRole<'static>)| {
        let mut target = TARGET;
        change(&mut target);
        denied(REVIEWER, target, &[ACCESS]);
        let attendance = AttendanceCheck {
            target,
            ..ATTENDANCE
        };
        let member = MembershipCheck { target, ..MEMBER };
        let role = RoleCheck { target, ..ROLE };
        assert!(!check(target, &[ATTENDANCE], &[member], &[role]));
        assert!(!check(target, &[attendance], &[MEMBER], &[role]));
        assert!(!check(target, &[attendance], &[member], &[ROLE]));
        assert!(check(target, &[attendance], &[member], &[role]));
    };
    separate(|t| t.attendee.snapshot.guild_id = "guild-B");
    separate(|t| t.attendee.snapshot.event_instance_id = "slot-B");
    separate(|t| t.attendee.user_id = "another-guest");
    separate(|t| t.role_id = "other-badge");
    separate(|t| t.attendee.snapshot.as_of += Duration::from_secs(1));
}
