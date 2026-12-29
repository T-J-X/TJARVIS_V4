use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::events::{
    first_signup::{
        preview_first_signup, FirstSignupAccess, FirstSignupEligibility, FirstSignupPreview,
        FirstSignupRead,
    },
    rsvp_change::{Answer, Member, ReadScope, RecordedRsvp, RsvpRead},
    rsvps::{preview_rsvps, RsvpRow, RsvpSnapshot},
    EventInstance,
};

const ME: Member<'static> = Member {
    user_id: "member",
    snapshot: RsvpSnapshot {
        guild_id: "guild-A",
        event_instance_id: "slot-A",
        as_of: UNIX_EPOCH,
    },
};
const ANSWER: Answer<'static> = Answer {
    status: "going",
    source: "discord_button",
};
const ACCESS: FirstSignupAccess<'static> = FirstSignupAccess {
    member: ME,
    selected: ANSWER,
    events_enabled: true,
    paid_entitled: true,
    can_signup_own: true,
};
const APPROVAL: FirstSignupEligibility<'static> = FirstSignupEligibility {
    member: ME,
    selected: ANSWER,
    signups_open: true,
    role_requirements_met: true,
    eligible: true,
    response_authorized: true,
};

fn own<'a>(member: Member<'a>, responses: &'a [RecordedRsvp<'a>]) -> FirstSignupRead<'a> {
    let snapshot = member.snapshot;
    FirstSignupRead {
        member,
        current_and_complete: true,
        read: RsvpRead {
            scope: ReadScope::Own,
            snapshot,
            instance: EventInstance {
                guild_id: snapshot.guild_id,
                id: snapshot.event_instance_id,
                status: "scheduled",
            },
            responses,
        },
    }
}

fn preview(
    member: Member<'_>,
    selected: Answer<'static>,
    reads: &[FirstSignupRead<'_>],
) -> Option<FirstSignupPreview<'static>> {
    let access = FirstSignupAccess {
        member,
        selected,
        ..ACCESS
    };
    let approval = FirstSignupEligibility {
        member,
        selected,
        ..APPROVAL
    };
    preview_first_signup(
        member,
        selected,
        &[access],
        &[approval],
        |requested, scope| {
            assert!(requested == member);
            assert!(scope == ReadScope::Own);
            reads
        },
    )
}

fn denied(
    member: Member<'_>,
    selected: Answer<'_>,
    access: &[FirstSignupAccess<'_>],
    approval: &[FirstSignupEligibility<'_>],
) {
    assert!(
        preview_first_signup(member, selected, access, approval, |_, _| {
            panic!("unauthorized member lookup")
        })
        .is_none()
    );
}

#[test]
fn previews_only_the_exact_approved_answer_with_the_current_rsvp_vocabulary() {
    let reads = [own(ME, &[])];
    for status in [
        "going",
        "maybe",
        "declined",
        "waitlisted",
        "Going",
        "other",
        "",
    ] {
        for source in [
            "dashboard",
            "discord_button",
            "slash_command",
            "gateway",
            "",
        ] {
            let selected = Answer { status, source };
            let row = RsvpRow {
                snapshot: ME.snapshot,
                user_id: ME.user_id,
                status,
                source,
            };
            if preview_rsvps(ME.snapshot, reads[0].read.instance, Some(&[row])).is_some() {
                let result = preview(ME, selected, &reads).unwrap();
                assert!(result.selected == selected);
                assert_eq!(format!("{result:?}"), "FirstSignupPreview([redacted])");
            } else {
                let access = FirstSignupAccess { selected, ..ACCESS };
                let approval = FirstSignupEligibility {
                    selected,
                    ..APPROVAL
                };
                denied(ME, selected, &[access], &[approval]);
            }
        }
    }
}

#[test]
fn both_current_decisions_must_pin_the_option_and_source_before_lookup() {
    denied(ME, ANSWER, &[], &[APPROVAL]);
    denied(ME, ANSWER, &[ACCESS], &[]);
    denied(ME, ANSWER, &[ACCESS, ACCESS], &[APPROVAL]);
    denied(ME, ANSWER, &[ACCESS], &[APPROVAL, APPROVAL]);
    let revoked = |change: fn(&mut FirstSignupAccess<'static>)| {
        let mut access = ACCESS;
        change(&mut access);
        denied(ME, ANSWER, &[access], &[APPROVAL]);
        denied(ME, ANSWER, &[ACCESS, access], &[APPROVAL]);
    };
    revoked(|a| a.events_enabled = false);
    revoked(|a| a.paid_entitled = false);
    revoked(|a| a.can_signup_own = false);
    revoked(|a| a.selected.status = "maybe");
    revoked(|a| a.selected.source = "dashboard");
    let restricted = |change: fn(&mut FirstSignupEligibility<'static>)| {
        let mut approval = APPROVAL;
        change(&mut approval);
        denied(ME, ANSWER, &[ACCESS], &[approval]);
        denied(ME, ANSWER, &[ACCESS], &[APPROVAL, approval]);
    };
    restricted(|a| a.signups_open = false);
    restricted(|a| a.role_requirements_met = false);
    restricted(|a| a.eligible = false);
    restricted(|a| a.response_authorized = false);
    restricted(|a| a.selected.status = "waitlisted");
    restricted(|a| a.selected.source = "slash_command");
}

#[test]
fn matching_decisions_cannot_authorize_a_malformed_subject() {
    let invalid = |change: fn(&mut Member<'static>)| {
        let mut member = ME;
        change(&mut member);
        let access = FirstSignupAccess { member, ..ACCESS };
        let approval = FirstSignupEligibility { member, ..APPROVAL };
        denied(member, ANSWER, &[access], &[approval]);
    };
    invalid(|m| m.user_id = "<@guest>");
    invalid(|m| m.snapshot.guild_id = "guild-*");
    invalid(|m| m.snapshot.event_instance_id = "");
}

#[test]
fn identical_ids_and_retries_need_fresh_matching_evidence_even_for_absence() {
    let separate = |change: fn(&mut Member<'static>)| {
        let mut member = ME;
        change(&mut member);
        let access = FirstSignupAccess { member, ..ACCESS };
        let approval = FirstSignupEligibility { member, ..APPROVAL };
        denied(member, ANSWER, &[ACCESS], &[approval]);
        denied(member, ANSWER, &[access], &[APPROVAL]);
        let mut misbound = own(member, &[]);
        misbound.member = ME;
        assert!(preview(member, ANSWER, &[misbound]).is_none());
        assert!(preview(member, ANSWER, &[own(ME, &[])]).is_none());
        assert!(preview(member, ANSWER, &[own(member, &[])]).is_some());
    };
    separate(|m| m.user_id = "other");
    separate(|m| m.snapshot.guild_id = "guild-B");
    separate(|m| m.snapshot.event_instance_id = "slot-B");
    separate(|m| m.snapshot.as_of += Duration::from_micros(1));
}

#[test]
fn only_one_complete_scheduled_own_read_proves_absence() {
    assert!(preview(ME, ANSWER, &[]).is_none());
    assert!(preview(ME, ANSWER, &[own(ME, &[]), own(ME, &[])]).is_none());
    let invalid = |change: fn(&mut FirstSignupRead<'static>)| {
        let mut read = own(ME, &[]);
        change(&mut read);
        assert!(preview(ME, ANSWER, &[read]).is_none());
    };
    invalid(|r| r.current_and_complete = false);
    invalid(|r| r.read.scope = ReadScope::PrivateTotals);
    invalid(|r| r.read.snapshot.guild_id = "guild-B");
    invalid(|r| r.read.snapshot.event_instance_id = "slot-B");
    invalid(|r| r.read.snapshot.as_of += Duration::from_secs(1));
    invalid(|r| r.read.instance.guild_id = "guild-B");
    invalid(|r| r.read.instance.id = "slot-B");
    for status in ["draft", "live", "cancelled", "completed", "unknown"] {
        let mut read = own(ME, &[]);
        read.read.instance.status = status;
        assert!(preview(ME, ANSWER, &[read]).is_none());
    }
}

#[test]
fn a_retry_after_any_recorded_response_never_becomes_a_change() {
    let absent = [own(ME, &[])];
    assert!(preview(ME, ANSWER, &absent).is_some());
    assert!(preview(ME, ANSWER, &absent).is_some());
    let current = RecordedRsvp {
        row: RsvpRow {
            snapshot: ME.snapshot,
            user_id: ME.user_id,
            status: ANSWER.status,
            source: ANSWER.source,
        },
        updated_at: ME.snapshot.as_of,
    };
    let blocked = |rows: &[RecordedRsvp<'_>]| {
        assert!(preview(ME, ANSWER, &[own(ME, rows)]).is_none());
    };
    blocked(&[current]);
    blocked(&[current, current]);
    let mut other = current;
    other.row.status = "declined";
    blocked(&[other]);
    other.row.user_id = "another-member";
    blocked(&[other]);
}
