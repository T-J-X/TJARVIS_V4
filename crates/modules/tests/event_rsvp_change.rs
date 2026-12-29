//! Synthetic scheduled responses. Both the access checks and the reads are
//! supplied by the fixture. Nothing is persisted or delivered.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::events::{
    rsvp_change::{
        preview_rsvp_change, Answer, ChangeAccess, ChangePreview, Member, ReadScope, RecordedRsvp,
        RsvpChange, RsvpRead, SignupEligibility, TotalsAccess,
    },
    rsvps::{RsvpCounts, RsvpRow, RsvpSnapshot},
    EventInstance,
};

const TICK: Duration = Duration::from_micros(1);
const SNAPSHOT: RsvpSnapshot<'static> = RsvpSnapshot {
    guild_id: "guild-a",
    event_instance_id: "first",
    as_of: UNIX_EPOCH,
};
const ME: Member<'static> = Member {
    snapshot: SNAPSHOT,
    user_id: "member",
};
const INSTANCE: EventInstance<'static> = EventInstance {
    guild_id: SNAPSHOT.guild_id,
    id: SNAPSHOT.event_instance_id,
    status: "scheduled",
};
const BEFORE: Answer<'static> = Answer {
    status: "maybe",
    source: "dashboard",
};
const AFTER: Answer<'static> = Answer {
    status: "going",
    source: "discord_button",
};
const CHANGE: RsvpChange<'static> = RsvpChange {
    expected: BEFORE,
    expected_updated_at: UNIX_EPOCH,
    selected: AFTER,
};
const ACCESS: ChangeAccess<'static> = ChangeAccess {
    member: ME,
    events_enabled: true,
    entitled: true,
    can_change_own: true,
};
const APPROVAL: SignupEligibility<'static> = SignupEligibility {
    member: ME,
    change: CHANGE,
    signups_open: true,
    eligible: true,
    response_authorized: true,
};
const REVIEW: TotalsAccess<'static> = TotalsAccess {
    member: ME,
    authorized: true,
};
const fn recorded(user_id: &'static str, answer: Answer<'static>) -> RecordedRsvp<'static> {
    RecordedRsvp {
        row: RsvpRow {
            snapshot: SNAPSHOT,
            user_id,
            status: answer.status,
            source: answer.source,
        },
        updated_at: UNIX_EPOCH,
    }
}

const CURRENT: RecordedRsvp<'static> = recorded(ME.user_id, BEFORE);
const OTHER: RecordedRsvp<'static> = recorded(
    "Member",
    Answer {
        status: "waitlisted",
        source: "slash_command",
    },
);

fn select(status: &'static str, source: &'static str) -> RsvpChange<'static> {
    RsvpChange {
        selected: Answer { status, source },
        ..CHANGE
    }
}

fn read<'a>(scope: ReadScope, responses: &'a [RecordedRsvp<'a>]) -> RsvpRead<'a> {
    RsvpRead {
        scope,
        snapshot: SNAPSHOT,
        instance: INSTANCE,
        responses,
    }
}

fn check(
    change: RsvpChange<'static>,
    review: Option<TotalsAccess<'static>>,
    rows: &[RecordedRsvp<'_>],
) -> Option<ChangePreview<'static>> {
    preview_rsvp_change(
        ME,
        change,
        Some(ACCESS),
        Some(SignupEligibility { change, ..APPROVAL }),
        review,
        |member, scope| {
            assert!(member == ME);
            let requested = if review.is_some() {
                ReadScope::PrivateTotals
            } else {
                ReadScope::Own
            };
            assert!(scope == requested);
            Some(read(requested, rows))
        },
    )
}

fn no_read(
    trusted: Member<'_>,
    change: RsvpChange<'_>,
    access: Option<ChangeAccess<'_>>,
    approval: Option<SignupEligibility<'_>>,
    review: Option<TotalsAccess<'_>>,
) {
    assert!(
        preview_rsvp_change(trusted, change, access, approval, review, |_, _| {
            panic!("unauthorized lookup")
        })
        .is_none()
    );
}

#[test]
fn private_review_never_bypasses_change_access_or_response_eligibility() {
    for access in [
        None,
        Some(ChangeAccess {
            events_enabled: false,
            ..ACCESS
        }),
        Some(ChangeAccess {
            entitled: false,
            ..ACCESS
        }),
        Some(ChangeAccess {
            can_change_own: false,
            ..ACCESS
        }),
    ] {
        no_read(ME, CHANGE, access, Some(APPROVAL), Some(REVIEW));
    }
    for approval in [
        None,
        Some(SignupEligibility {
            signups_open: false,
            ..APPROVAL
        }),
        Some(SignupEligibility {
            eligible: false,
            ..APPROVAL
        }),
        Some(SignupEligibility {
            response_authorized: false,
            ..APPROVAL
        }),
    ] {
        no_read(ME, CHANGE, Some(ACCESS), approval, Some(REVIEW));
    }
    no_read(
        ME,
        CHANGE,
        Some(ACCESS),
        Some(APPROVAL),
        Some(TotalsAccess {
            authorized: false,
            ..REVIEW
        }),
    );
}

#[test]
fn neither_identity_nor_clock_can_be_rebound_between_decisions() {
    let member = |guild_id, event_instance_id, user_id, as_of| Member {
        snapshot: RsvpSnapshot {
            guild_id,
            event_instance_id,
            as_of,
        },
        user_id,
    };
    let (g, i, u, t) = (SNAPSHOT.guild_id, INSTANCE.id, ME.user_id, SNAPSHOT.as_of);
    for other in [
        member(g, i, "Member", t),
        member("guild-b", i, u, t),
        member(g, "second", u, t),
        member(g, i, u, t - TICK),
        member(g, i, u, t + TICK),
    ] {
        let access = ChangeAccess {
            member: other,
            ..ACCESS
        };
        let approval = SignupEligibility {
            member: other,
            ..APPROVAL
        };
        let review = TotalsAccess {
            member: other,
            ..REVIEW
        };
        no_read(ME, CHANGE, Some(access), Some(APPROVAL), None);
        no_read(ME, CHANGE, Some(ACCESS), Some(approval), None);
        no_read(ME, CHANGE, Some(ACCESS), Some(APPROVAL), Some(review));
    }
    for bad in ["", "*", "a*b", "a b", "<@m>", "a:b"] {
        for member in [
            member(g, i, bad, t),
            member(bad, i, u, t),
            member(g, bad, u, t),
        ] {
            let access = ChangeAccess { member, ..ACCESS };
            let approval = SignupEligibility { member, ..APPROVAL };
            no_read(member, CHANGE, Some(access), Some(approval), None);
        }
    }
}

#[test]
fn a_decision_cannot_be_reused_for_another_answer_or_source() {
    for change in [
        select("waitlisted", AFTER.source),
        select(AFTER.status, "slash_command"),
        RsvpChange {
            expected: AFTER,
            ..CHANGE
        },
        RsvpChange {
            expected_updated_at: UNIX_EPOCH - TICK,
            ..CHANGE
        },
    ] {
        no_read(ME, change, Some(ACCESS), Some(APPROVAL), None);
    }
    for change in [
        select("Going", AFTER.source),
        select(AFTER.status, "gateway"),
        RsvpChange {
            expected: select("unknown", BEFORE.source).selected,
            ..CHANGE
        },
        RsvpChange {
            expected_updated_at: UNIX_EPOCH + TICK,
            ..CHANGE
        },
    ] {
        let gate = SignupEligibility { change, ..APPROVAL };
        no_read(ME, change, Some(ACCESS), Some(gate), None);
    }
}

#[test]
fn a_member_read_requires_only_the_current_own_row_and_never_returns_totals() {
    let preview = check(CHANGE, None, &[CURRENT]).unwrap();
    assert!(preview.before == BEFORE && preview.after == AFTER);
    assert!(preview.totals.is_none());
    assert_eq!(format!("{preview:?}"), "ChangePreview([redacted])");
    assert!(check(CHANGE, None, &[]).is_none());
    assert!(check(CHANGE, None, &[OTHER]).is_none());
    assert!(check(CHANGE, None, &[CURRENT, OTHER]).is_none());
    assert!(
        preview_rsvp_change(ME, CHANGE, Some(ACCESS), Some(APPROVAL), None, |_, _| None).is_none()
    );
}

#[test]
fn a_closed_or_different_instance_cannot_use_a_valid_member_row() {
    let current = [CURRENT];
    let attempt = |data| {
        preview_rsvp_change(ME, CHANGE, Some(ACCESS), Some(APPROVAL), None, |_, _| {
            Some(data)
        })
    };
    let own = || read(ReadScope::Own, &current);
    for status in ["cancelled", "draft", "live", "completed", "Scheduled", ""] {
        let instance = EventInstance { status, ..INSTANCE };
        assert!(attempt(RsvpRead { instance, ..own() }).is_none());
    }
    for instance in [
        EventInstance {
            guild_id: "guild-b",
            ..INSTANCE
        },
        EventInstance {
            id: "second",
            ..INSTANCE
        },
    ] {
        assert!(attempt(RsvpRead { instance, ..own() }).is_none());
    }
    for snapshot in [
        RsvpSnapshot {
            guild_id: "guild-b",
            ..SNAPSHOT
        },
        RsvpSnapshot {
            event_instance_id: "second",
            ..SNAPSHOT
        },
        RsvpSnapshot {
            as_of: UNIX_EPOCH + TICK,
            ..SNAPSHOT
        },
    ] {
        assert!(attempt(RsvpRead { snapshot, ..own() }).is_none());
        let mut wrong = CURRENT;
        wrong.row.snapshot = snapshot;
        assert!(check(CHANGE, None, &[wrong]).is_none());
    }
}

#[test]
fn returned_read_scope_must_match_the_authorized_request() {
    let current = [CURRENT];
    for (review, wrong_scope) in [
        (None, ReadScope::PrivateTotals),
        (Some(REVIEW), ReadScope::Own),
    ] {
        let result =
            preview_rsvp_change(ME, CHANGE, Some(ACCESS), Some(APPROVAL), review, |_, _| {
                Some(read(wrong_scope, &current))
            });
        assert!(result.is_none());
    }
}

#[test]
fn private_totals_replace_once_and_a_fresh_retry_keeps_the_recorded_source() {
    let rows = [OTHER, CURRENT];
    let before = RsvpCounts {
        maybe: 1,
        waitlisted: 1,
        ..RsvpCounts::default()
    };
    let after = RsvpCounts {
        going: 1,
        waitlisted: 1,
        ..RsvpCounts::default()
    };
    for _ in 0..2 {
        let preview = check(CHANGE, Some(REVIEW), &rows).unwrap();
        assert_eq!(format!("{preview:?}"), "ChangePreview([redacted])");
        let totals = preview.totals.unwrap();
        assert_eq!((totals.before, totals.after), (before, after));
    }
    assert!(rows[1].row.status == BEFORE.status);

    let recorded = recorded(ME.user_id, AFTER);
    // A stale prior answer fails even when the requested status is already recorded.
    assert!(check(CHANGE, Some(REVIEW), &[recorded, OTHER]).is_none());
    let retry = RsvpChange {
        expected: AFTER,
        ..select(AFTER.status, "slash_command")
    };
    let preview = check(retry, Some(REVIEW), &[recorded, OTHER]).unwrap();
    assert!(preview.before == AFTER && preview.after == AFTER);
    let totals = preview.totals.unwrap();
    assert_eq!((totals.before, totals.after), (after, after));
}

#[test]
fn stale_sources_or_updates_and_ambiguous_rosters_never_yield_counts() {
    let mut different_source = CHANGE;
    different_source.expected.source = "slash_command";
    let mut outdated = CHANGE;
    outdated.expected_updated_at = UNIX_EPOCH - TICK;
    for expected in [different_source, outdated] {
        assert!(check(expected, None, &[CURRENT]).is_none());
        assert!(check(expected, Some(REVIEW), &[CURRENT]).is_none());
    }
    let mut future = OTHER;
    future.updated_at += TICK;
    let mut unknown = OTHER;
    unknown.row.status = "unknown";
    let mut unsupported = OTHER;
    unsupported.row.source = "other";
    let mut foreign = OTHER;
    foreign.row.snapshot.guild_id = "guild-b";
    for bad in [CURRENT, future, unknown, unsupported, foreign] {
        assert!(check(CHANGE, Some(REVIEW), &[CURRENT, bad]).is_none());
    }
    assert!(check(CHANGE, Some(REVIEW), &[OTHER]).is_none());
}

#[test]
fn waitlisting_requires_approval_of_that_specific_transition() {
    let waitlist = select("waitlisted", AFTER.source);
    no_read(ME, waitlist, Some(ACCESS), Some(APPROVAL), Some(REVIEW));
    let preview = check(waitlist, Some(REVIEW), &[CURRENT, OTHER]).unwrap();
    let totals = preview.totals.unwrap();
    assert_eq!(totals.before.waitlisted, 1);
    assert_eq!(
        totals.after,
        RsvpCounts {
            waitlisted: 2,
            ..RsvpCounts::default()
        }
    );
}
