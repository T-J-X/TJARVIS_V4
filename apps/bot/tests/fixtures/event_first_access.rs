//! The first-answer path is separate from edits and from private totals.
use super::{plan, rows};
use std::time::UNIX_EPOCH;
use tjarvis_bot::events::preview_compiled_first_signup;
use tjarvis_modules::events::{
    first_signup::{FirstSignupAccess, FirstSignupEligibility, FirstSignupRead},
    rsvp_change::{Answer, Member, ReadScope, RecordedRsvp, RsvpRead},
    rsvps::{RsvpRow, RsvpSnapshot},
    EventInstance,
};

const MEMBER: Member<'static> = Member {
    user_id: "guest",
    snapshot: RsvpSnapshot {
        guild_id: "guild-a",
        event_instance_id: "team-a",
        as_of: UNIX_EPOCH,
    },
};
const FIRST: Answer<'static> = Answer {
    status: "going",
    source: "discord_button",
};
const ACCESS: FirstSignupAccess<'static> = FirstSignupAccess {
    member: MEMBER,
    selected: FIRST,
    events_enabled: true,
    paid_entitled: true,
    can_signup_own: true,
};
const ELIGIBLE: FirstSignupEligibility<'static> = FirstSignupEligibility {
    member: MEMBER,
    selected: FIRST,
    signups_open: true,
    role_requirements_met: true,
    eligible: true,
    response_authorized: true,
};

#[test]
fn a_first_response_requires_verified_absence_and_stops_when_a_row_appears() {
    let scope = MEMBER.snapshot;
    let plan = plan(rows(scope.guild_id, 1, "live", &["active"]));
    let try_first = |responses: &[RecordedRsvp<'_>]| {
        let read = [FirstSignupRead {
            member: MEMBER,
            current_and_complete: true,
            read: RsvpRead {
                scope: ReadScope::Own,
                snapshot: scope,
                instance: EventInstance {
                    guild_id: scope.guild_id,
                    id: scope.event_instance_id,
                    status: "scheduled",
                },
                responses,
            },
        }];
        preview_compiled_first_signup(
            &plan,
            2,
            MEMBER,
            FIRST,
            &[ACCESS],
            &[ELIGIBLE],
            |who, requested| {
                assert!(who == MEMBER && requested == ReadScope::Own);
                &read
            },
        )
    };
    assert!(try_first(&[]).unwrap().selected == FIRST);
    for status in ["going", "maybe"] {
        let existing = RecordedRsvp {
            row: RsvpRow {
                snapshot: scope,
                user_id: MEMBER.user_id,
                status,
                source: "dashboard",
            },
            updated_at: UNIX_EPOCH,
        };
        assert!(try_first(&[existing]).is_none());
    }
}

#[test]
fn stale_plans_closed_signups_or_unauthorized_choices_stop_before_lookup() {
    let guild = MEMBER.snapshot.guild_id;
    let current = plan(rows(guild, 1, "live", &["active"]));
    let deny = |plan, version, answer, eligibility| {
        assert!(preview_compiled_first_signup(
            plan,
            version,
            MEMBER,
            answer,
            &[ACCESS],
            &[eligibility],
            |_, _| panic!("denied first answer reached a member read")
        )
        .is_none());
    };
    deny(&current, 3, FIRST, ELIGIBLE);
    let other = plan(rows("guild-b", 1, "live", &["active"]));
    deny(&other, 2, FIRST, ELIGIBLE);
    let mut reduced = rows(guild, 2, "live", &["active"]);
    reduced.entitlements.retain(|row| row.module_id != "events");
    let revoked = plan(reduced);
    assert!(!revoked.enabled_modules.is_empty());
    deny(&revoked, 3, FIRST, ELIGIBLE);
    deny(
        &current,
        2,
        Answer {
            source: "dashboard",
            ..FIRST
        },
        ELIGIBLE,
    );
    deny(
        &current,
        2,
        Answer {
            status: "maybe",
            ..FIRST
        },
        ELIGIBLE,
    );
    deny(
        &current,
        2,
        FIRST,
        FirstSignupEligibility {
            signups_open: false,
            ..ELIGIBLE
        },
    );
    deny(
        &current,
        2,
        FIRST,
        FirstSignupEligibility {
            role_requirements_met: false,
            ..ELIGIBLE
        },
    );
}
