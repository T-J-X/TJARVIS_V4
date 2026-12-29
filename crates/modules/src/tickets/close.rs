//! Read-only staff close preview for an open, unassigned ticket.
//! No history, note, reason text or transcript is requested or returned.

use super::claim::{ClaimInteraction, ClaimTarget, InteractionCheck, TicketState};
use std::time::SystemTime;

/// The caller verified the signed close action, source and reason for this
/// interaction. ClaimInteraction supplies only the common staff and target
/// identifiers. A staff claim cannot establish a close request.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CloseRequest<'a> {
    pub subject: ClaimInteraction<'a>,
    pub as_of: SystemTime,
    pub reason_present: bool,
}

/// Independently resolved platform permission to close this exact ticket.
/// Neither claimant status nor access to history supplies this decision.
#[derive(Clone, Copy)]
pub struct CloseAccess<'a> {
    pub subject: ClaimInteraction<'a>,
    pub as_of: SystemTime,
    pub staff_close_authorized: bool,
}

/// A proposal for this observation only. Keep the global key out of logs.
pub struct ClosePreview<'a> {
    request: CloseRequest<'a>,
    interaction_key: String,
}

impl ClosePreview<'_> {
    pub fn matches(&self, request: CloseRequest<'_>) -> bool {
        self.request == request
    }

    pub fn interaction_key(&self) -> &str {
        &self.interaction_key
    }

    pub fn next_status(&self) -> &'static str {
        "closed"
    }

    /// Contract 21 names the event for a completed close. No event is emitted.
    pub fn audit_event_name(&self) -> &'static str {
        "ticket.closed"
    }
}

/// Authenticate the operator and check module access, capabilities and
/// history restrictions upstream. Supply every matching record for this
/// attempt, or an empty slice for incomplete evidence. The trusted instant
/// is the observation time, independent of ticket creation or edit times.
///
/// A preview reserves nothing. Refresh all checks on retry. Any future
/// mutation must guard the global interaction and the current ticket state
/// atomically and reevaluate authority. Transcript access remains separate.
pub fn preview_staff_close<'a, 'b>(
    trusted_guild_id: &str,
    authenticated_staff_id: &str,
    as_of: SystemTime,
    requests: &[CloseRequest<'a>],
    access: &[CloseAccess<'_>],
    replay: &[InteractionCheck<'_>],
    lookup: impl FnOnce(ClaimTarget<'a>) -> &'b [TicketState<'b>],
) -> Option<ClosePreview<'a>> {
    let ([request], [grant], [check]) = (requests, access, replay) else {
        return None;
    };
    let subject = request.subject;
    let target = subject.target;
    if target.guild_id != trusted_guild_id
        || subject.staff_user_id != authenticated_staff_id
        || ![
            trusted_guild_id,
            authenticated_staff_id,
            target.ticket_id,
            target.channel_id,
            subject.interaction_id,
        ]
        .into_iter()
        .all(|id| crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ',']))
        || request.as_of != as_of
        || !request.reason_present
        || grant.subject != subject
        || grant.as_of != as_of
        || !grant.staff_close_authorized
        || check.as_of != as_of
        || !check.unclaimed
    {
        return None;
    }
    let interaction_key = format!("interaction:{}", subject.interaction_id);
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
    Some(ClosePreview {
        request: *request,
        interaction_key,
    })
}
