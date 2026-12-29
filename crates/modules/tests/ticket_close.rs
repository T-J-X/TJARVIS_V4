//! Synthetic metadata only. A rejected caller must never trigger a lookup.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::tickets::{
    claim::{
        preview_staff_claim, ClaimAccess, ClaimInteraction, ClaimTarget, InteractionCheck,
        TicketState,
    },
    close::{preview_staff_close, CloseAccess, ClosePreview, CloseRequest},
};

const SUBJECT: ClaimInteraction<'static> = ClaimInteraction {
    target: ClaimTarget {
        guild_id: "guild-a",
        ticket_id: "ticket",
        channel_id: "room",
    },
    staff_user_id: "staff",
    interaction_id: "0042",
};
const SCOPE: (&str, &str) = ("guild-a", "staff");
const REQUEST: CloseRequest<'static> = CloseRequest {
    subject: SUBJECT,
    as_of: UNIX_EPOCH,
    reason_present: true,
};
const ACCESS: CloseAccess<'static> = CloseAccess {
    subject: SUBJECT,
    as_of: UNIX_EPOCH,
    staff_close_authorized: true,
};
const CLEAR: InteractionCheck<'static> = InteractionCheck {
    interaction_key: "interaction:0042",
    as_of: UNIX_EPOCH,
    unclaimed: true,
};
const OPEN: TicketState<'static> = TicketState {
    target: SUBJECT.target,
    as_of: UNIX_EPOCH,
    status: "open",
    claimed_by_user_id: None,
    closed_at: None,
};
const TICK: Duration = Duration::from_micros(1);

fn preview(rows: &[TicketState<'_>]) -> Option<ClosePreview<'static>> {
    preview_staff_close(
        SCOPE.0,
        SCOPE.1,
        UNIX_EPOCH,
        &[REQUEST],
        &[ACCESS],
        &[CLEAR],
        |target| {
            assert!(target == SUBJECT.target);
            rows
        },
    )
}

#[track_caller]
fn before_lookup(
    scope: (&str, &str),
    requests: &[CloseRequest<'_>],
    access: &[CloseAccess<'_>],
    replay: &[InteractionCheck<'_>],
) {
    let outcome = preview_staff_close(
        scope.0,
        scope.1,
        UNIX_EPOCH,
        requests,
        access,
        replay,
        |_| panic!("unexpected private ticket lookup"),
    );
    assert!(outcome.is_none());
}

fn changed(value: &'static str) -> [ClaimInteraction<'static>; 5] {
    let mut subjects = [SUBJECT; 5];
    subjects[0].target.guild_id = value;
    subjects[1].target.ticket_id = value;
    subjects[2].target.channel_id = value;
    subjects[3].staff_user_id = value;
    subjects[4].interaction_id = value;
    subjects
}

#[test]
fn preview_is_specific_to_this_request_and_reserves_nothing() {
    let close = preview(&[OPEN]).unwrap();
    assert!(close.matches(REQUEST));
    assert_eq!(close.next_status(), "closed");
    assert_eq!(close.audit_event_name(), "ticket.closed");
    assert_eq!(close.interaction_key(), "interaction:0042");
    for subject in changed("different") {
        assert!(!close.matches(CloseRequest { subject, ..REQUEST }));
    }
    assert!(!close.matches(CloseRequest {
        as_of: UNIX_EPOCH + TICK,
        ..REQUEST
    }));
    assert!(preview(&[OPEN]).is_some());
}

#[test]
fn requires_one_verified_reason_and_a_separate_current_close_grant() {
    let missing = CloseRequest {
        reason_present: false,
        ..REQUEST
    };
    let denied = CloseAccess {
        staff_close_authorized: false,
        ..ACCESS
    };
    let requests: &[&[CloseRequest<'_>]] =
        &[&[], &[missing], &[REQUEST, REQUEST], &[REQUEST, missing]];
    for input in requests {
        before_lookup(SCOPE, input, &[ACCESS], &[CLEAR]);
    }
    let grants: &[&[CloseAccess<'_>]] = &[
        &[],
        &[denied],
        &[ACCESS, ACCESS],
        &[denied, ACCESS],
        &[ACCESS, denied],
    ];
    for input in grants {
        before_lookup(SCOPE, &[REQUEST], input, &[CLEAR]);
    }
    for as_of in [UNIX_EPOCH - TICK, UNIX_EPOCH + TICK] {
        let request = CloseRequest { as_of, ..REQUEST };
        let access = CloseAccess { as_of, ..ACCESS };
        let replay = InteractionCheck { as_of, ..CLEAR };
        before_lookup(SCOPE, &[request], &[ACCESS], &[CLEAR]);
        before_lookup(SCOPE, &[REQUEST], &[access], &[CLEAR]);
        before_lookup(SCOPE, &[REQUEST], &[ACCESS], &[replay]);
        before_lookup(SCOPE, &[request], &[access], &[replay]);
    }
}

#[test]
fn wrong_guild_operator_or_rebound_decision_cannot_read_a_ticket() {
    before_lookup(("guild-b", "staff"), &[REQUEST], &[ACCESS], &[CLEAR]);
    before_lookup(("guild-a", "other"), &[REQUEST], &[ACCESS], &[CLEAR]);
    for subject in changed("other") {
        let grant = CloseAccess { subject, ..ACCESS };
        before_lookup(SCOPE, &[REQUEST], &[grant], &[CLEAR]);
        let request = CloseRequest { subject, ..REQUEST };
        before_lookup(SCOPE, &[request], &[ACCESS], &[CLEAR]);
    }
}

#[test]
fn matching_malformed_identifiers_are_still_unavailable() {
    for value in ["", "*", "staff*", "a:b", "a b", "a\0b", "<@role>", "a,b"] {
        for subject in changed(value) {
            let request = CloseRequest { subject, ..REQUEST };
            let grant = CloseAccess { subject, ..ACCESS };
            let key = format!("interaction:{}", subject.interaction_id);
            let replay = InteractionCheck {
                interaction_key: &key,
                ..CLEAR
            };
            before_lookup(
                (subject.target.guild_id, subject.staff_user_id),
                &[request],
                &[grant],
                &[replay],
            );
        }
    }
}

#[test]
fn claim_authority_cannot_close_a_ticket_or_reset_the_global_interaction() {
    let grant = ClaimAccess {
        request: SUBJECT,
        as_of: UNIX_EPOCH,
        staff_claim_authorized: true,
    };
    let rows = [OPEN];
    let claim = preview_staff_claim(
        SCOPE.0,
        SCOPE.1,
        SUBJECT,
        UNIX_EPOCH,
        &[grant],
        &[CLEAR],
        |_| &rows,
    )
    .unwrap();
    assert_eq!(claim.audit_event_name(), "ticket.claimed");
    assert_eq!(claim.interaction_key(), CLEAR.interaction_key);
    before_lookup(SCOPE, &[REQUEST], &[], &[CLEAR]);

    // Simulate a global reservation after the preview. No action-specific
    // prefix or second guild can make this interaction available again.
    let spent = InteractionCheck {
        interaction_key: claim.interaction_key(),
        unclaimed: false,
        ..CLEAR
    };
    let wrong = InteractionCheck {
        interaction_key: "interaction:42",
        ..CLEAR
    };
    let checks: &[&[InteractionCheck<'_>]] =
        &[&[], &[spent], &[wrong], &[CLEAR, CLEAR], &[spent, CLEAR]];
    for input in checks {
        before_lookup(SCOPE, &[REQUEST], &[ACCESS], input);
    }
    let mut other = SUBJECT;
    other.target.guild_id = "guild-b";
    before_lookup(
        ("guild-b", "staff"),
        &[CloseRequest {
            subject: other,
            ..REQUEST
        }],
        &[CloseAccess {
            subject: other,
            ..ACCESS
        }],
        &[spent],
    );
}

#[test]
fn even_authorized_retries_require_one_fresh_exact_metadata_row() {
    assert!(preview(&[]).is_none());
    assert!(preview(&[OPEN, OPEN]).is_none());
    for subject in changed("other")
        .into_iter()
        .filter(|s| s.target != SUBJECT.target)
    {
        let foreign = TicketState {
            target: subject.target,
            ..OPEN
        };
        assert!(preview(&[foreign]).is_none());
        assert!(preview(&[OPEN, foreign]).is_none());
    }
    for as_of in [UNIX_EPOCH - TICK, UNIX_EPOCH + TICK] {
        assert!(preview(&[TicketState { as_of, ..OPEN }]).is_none());
    }
}

#[test]
fn retry_stops_after_a_status_change_assignment_or_closure() {
    assert!(preview(&[OPEN]).is_some());
    for status in [
        "", "OPEN", "open ", "claimed", "pending", "closed", "archived", "unknown",
    ] {
        assert!(preview(&[TicketState { status, ..OPEN }]).is_none());
    }
    let closed = TicketState {
        closed_at: Some(UNIX_EPOCH),
        ..OPEN
    };
    assert!(preview(&[closed]).is_none());
    for actor in ["", "staff", "other"] {
        let assigned = TicketState {
            claimed_by_user_id: Some(actor),
            ..OPEN
        };
        assert!(preview(&[assigned]).is_none());
    }
}
