//! Private, read-only readiness for one attendee and one configured role.

use super::rsvp_change::Member;

/// Resolve the role from current settings and the attendee from the exact
/// guild, occurrence, user and evaluation instant independently of any form.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AttendeeRole<'a> {
    pub attendee: Member<'a>,
    pub role_id: &'a str,
}

/// Current platform decision for the authenticated reviewer and this target.
#[derive(Clone, Copy)]
pub struct RoleAccess<'a> {
    pub reviewer_user_id: &'a str,
    pub target: AttendeeRole<'a>,
    pub events_enabled: bool,
    pub paid_entitled: bool,
    pub attendee_roles_enabled: bool,
    pub private_review_authorized: bool,
}

/// The platform must independently confirm attendance and eligibility for
/// this exact role under the current occurrence rules. An RSVP proves neither.
#[derive(Clone, Copy)]
pub struct AttendanceCheck<'a> {
    pub target: AttendeeRole<'a>,
    pub currently_attending: bool,
    pub eligible_for_role: bool,
}

#[derive(Clone, Copy)]
pub struct MembershipCheck<'a> {
    pub target: AttendeeRole<'a>,
    pub current_member: bool,
    /// Only a complete current membership read may establish Some(false).
    pub already_held: Option<bool>,
}

/// Fresh role metadata and bot evidence for the same target. Withhold
/// current_and_complete while a refresh is outstanding.
#[derive(Clone, Copy)]
pub struct RoleCheck<'a> {
    pub target: AttendeeRole<'a>,
    pub current_and_complete: bool,
    /// Platform-resolved discord.roles.manage for the bot in this guild.
    pub can_manage_roles: bool,
    pub managed: Option<bool>,
    pub manually_assignable: bool,
    pub target_position: Option<u32>,
    /// Position of the bot's highest role.
    pub bot_position: Option<u32>,
}

/// Preserve every matching observation and its original scope and instant.
pub struct RoleRead<'a> {
    pub attendance: &'a [AttendanceCheck<'a>],
    pub memberships: &'a [MembershipCheck<'a>],
    pub roles: &'a [RoleCheck<'a>],
}

fn concrete(id: &str) -> bool {
    crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ','])
}

/// Require a single current decision before looking up private evidence.
/// Supply None for incomplete reads. Refresh every source on each attempt.
/// A positive check grants no authority, claims no delivery and changes no role.
#[must_use]
pub fn check_attendee_role<'a>(
    reviewer_user_id: &str,
    trusted: AttendeeRole<'_>,
    decisions: &[RoleAccess<'_>],
    lookup: impl FnOnce(AttendeeRole<'_>) -> Option<RoleRead<'a>>,
) -> bool {
    let [access] = decisions else { return false };
    let scope = trusted.attendee.snapshot;
    let ids = [
        reviewer_user_id,
        scope.guild_id,
        scope.event_instance_id,
        trusted.attendee.user_id,
        trusted.role_id,
    ];
    // Discord's default role has the guild's ID.
    if !ids.into_iter().all(concrete)
        || trusted.role_id == scope.guild_id
        || access.target != trusted
        || access.reviewer_user_id != reviewer_user_id
        || !access.events_enabled
        || !access.paid_entitled
        || !access.attendee_roles_enabled
        || !access.private_review_authorized
    {
        return false;
    }

    let Some(read) = lookup(trusted) else {
        return false;
    };
    let ([attendance], [member], [role]) = (read.attendance, read.memberships, read.roles) else {
        return false;
    };
    attendance.target == trusted
        && attendance.currently_attending
        && attendance.eligible_for_role
        && member.target == trusted
        && member.current_member
        && member.already_held == Some(false)
        && role.target == trusted
        && role.current_and_complete
        && role.can_manage_roles
        && role.managed == Some(false)
        && role.manually_assignable
        && matches!(
            (role.target_position, role.bot_position),
            (Some(target), Some(bot)) if target < bot
        )
}
