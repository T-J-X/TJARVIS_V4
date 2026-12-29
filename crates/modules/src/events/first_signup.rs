//! Offline preview of an authenticated member's first scheduled RSVP.

use super::rsvp_change::{concrete, Answer, Member, ReadScope, RsvpRead};
use std::fmt;

/// Fresh platform authorization for this member's own first answer.
/// Permission to change an existing response cannot supply this decision.
#[derive(Clone, Copy)]
pub struct FirstSignupAccess<'a> {
    pub member: Member<'a>,
    pub selected: Answer<'a>,
    pub events_enabled: bool,
    pub paid_entitled: bool,
    pub can_signup_own: bool,
}

/// Independent current signup decision for this exact answer and source.
/// The platform resolves all applicable restrictions, including roles,
/// capacity and queue rules. Never derive approval from an answer label.
#[derive(Clone, Copy)]
pub struct FirstSignupEligibility<'a> {
    pub member: Member<'a>,
    pub selected: Answer<'a>,
    pub signups_open: bool,
    pub role_requirements_met: bool,
    pub eligible: bool,
    pub response_authorized: bool,
}

/// Preserve the member actually queried, even when no response was found.
/// A bare empty roster cannot establish whose response is absent.
pub struct FirstSignupRead<'a> {
    pub member: Member<'a>,
    pub current_and_complete: bool,
    pub read: RsvpRead<'a>,
}

pub struct FirstSignupPreview<'a> {
    pub selected: Answer<'a>,
}

impl fmt::Debug for FirstSignupPreview<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FirstSignupPreview([redacted])")
    }
}

/// Resolve the caller, trusted snapshot and both approvals independently
/// on every attempt. Preserve duplicate decisions and reads. Return no
/// reads on uncertainty. The only acceptable result is one complete own
/// read with zero responses, including on retry. Never fall back to an edit.
/// No seat, queue position or response is reserved.
pub fn preview_first_signup<'a, 'b>(
    trusted: Member<'_>,
    selected: Answer<'a>,
    access: &[FirstSignupAccess<'_>],
    eligibility: &[FirstSignupEligibility<'_>],
    lookup: impl FnOnce(Member<'_>, ReadScope) -> &'b [FirstSignupRead<'b>],
) -> Option<FirstSignupPreview<'a>> {
    let ([access], [approval]) = (access, eligibility) else {
        return None;
    };
    let scope = trusted.snapshot;
    if ![scope.guild_id, scope.event_instance_id, trusted.user_id]
        .into_iter()
        .all(concrete)
        || !selected.known()
        || access.member != trusted
        || access.selected != selected
        || !access.events_enabled
        || !access.paid_entitled
        || !access.can_signup_own
        || approval.member != trusted
        || approval.selected != selected
        || !approval.signups_open
        || !approval.role_requirements_met
        || !approval.eligible
        || !approval.response_authorized
    {
        return None;
    }

    let [result] = lookup(trusted, ReadScope::Own) else {
        return None;
    };
    let read = &result.read;
    if !result.current_and_complete
        || result.member != trusted
        || read.scope != ReadScope::Own
        || read.snapshot != scope
        || read.instance.guild_id != scope.guild_id
        || read.instance.id != scope.event_instance_id
        || read.instance.status != "scheduled"
        || !read.responses.is_empty()
    {
        return None;
    }
    Some(FirstSignupPreview { selected })
}
