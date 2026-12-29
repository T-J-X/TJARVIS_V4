use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::events::{
    capacity::{
        preview_capacity, CapacityAccess, CapacityInstance, CapacityPreview, CapacityPreview::*,
        CapacityRead,
    },
    rsvp_change::Member,
    rsvps::{RsvpRow, RsvpSnapshot},
    EventInstance,
};

const SCOPE: RsvpSnapshot<'static> = RsvpSnapshot {
    guild_id: "A",
    event_instance_id: "occurrence",
    as_of: UNIX_EPOCH,
};
const EDITOR: Member<'static> = Member {
    snapshot: SCOPE,
    user_id: "editor",
};
const ACCESS: CapacityAccess<'static> = CapacityAccess {
    editor: EDITOR,
    events_enabled: true,
    paid_entitled: true,
    organizer_authorized: true,
    private_totals_authorized: true,
};
const RECORD: CapacityInstance<'static> = CapacityInstance {
    instance: EventInstance {
        guild_id: SCOPE.guild_id,
        id: SCOPE.event_instance_id,
        status: "scheduled",
    },
    as_of: SCOPE.as_of,
    capacity: Some(1),
};
const GOING: RsvpRow<'static> = RsvpRow {
    snapshot: SCOPE,
    user_id: "guest",
    status: "going",
    source: "dashboard",
};

fn answer(user_id: &'static str, status: &'static str, source: &'static str) -> RsvpRow<'static> {
    RsvpRow {
        user_id,
        status,
        source,
        snapshot: SCOPE,
    }
}

fn review(
    editor: Member<'_>,
    snapshot: RsvpSnapshot<'_>,
    instances: &[CapacityInstance<'_>],
    responses: &[RsvpRow<'_>],
) -> Option<CapacityPreview> {
    preview_capacity(
        editor,
        &[CapacityAccess { editor, ..ACCESS }],
        |requested| {
            assert!(requested == editor);
            Some(CapacityRead {
                snapshot,
                instances,
                responses,
            })
        },
    )
}

fn denied(editor: Member<'_>, decisions: &[CapacityAccess<'_>]) {
    assert!(preview_capacity(editor, decisions, |_| panic!("private lookup")).is_none());
}

#[test]
fn compares_only_recorded_going_with_the_confirmed_value() {
    let responses = [
        GOING,
        answer("second", "going", "discord_button"),
        answer("third", "maybe", "slash_command"),
        answer("fourth", "declined", "dashboard"),
        answer("fifth", "waitlisted", "dashboard"),
    ];
    for (capacity, expected) in [
        (None, Unset { going: 2 }),
        (
            Some(3),
            Below {
                going: 2,
                capacity: 3,
            },
        ),
        (
            Some(2),
            Equal {
                going: 2,
                capacity: 2,
            },
        ),
        (
            Some(1),
            Above {
                going: 2,
                capacity: 1,
            },
        ),
    ] {
        let instance = CapacityInstance { capacity, ..RECORD };
        let result = review(EDITOR, SCOPE, &[instance], &responses).unwrap();
        assert_eq!(result, expected);
        assert_eq!(format!("{result:?}"), "CapacityPreview([redacted])");
    }
    assert_eq!(
        review(EDITOR, SCOPE, &[RECORD], &[]),
        Some(Below {
            going: 0,
            capacity: 1
        })
    );
    assert!(preview_capacity(EDITOR, &[ACCESS], |_| None).is_none());
}

#[test]
fn retries_recheck_grant_activation_private_access_and_both_current_reads() {
    assert_eq!(
        review(EDITOR, SCOPE, &[RECORD], &[GOING]),
        Some(Equal {
            going: 1,
            capacity: 1
        })
    );
    let revoked = CapacityAccess {
        paid_entitled: false,
        ..ACCESS
    };
    denied(EDITOR, &[]);
    denied(EDITOR, &[ACCESS, ACCESS]);
    denied(EDITOR, &[ACCESS, revoked]);
    for decision in [
        revoked,
        CapacityAccess {
            events_enabled: false,
            ..ACCESS
        },
        CapacityAccess {
            organizer_authorized: false,
            ..ACCESS
        },
        CapacityAccess {
            private_totals_authorized: false,
            ..ACCESS
        },
    ] {
        denied(EDITOR, &[decision]);
    }
    let now = RsvpSnapshot {
        as_of: UNIX_EPOCH + Duration::from_secs(1),
        ..SCOPE
    };
    let editor = Member {
        snapshot: now,
        ..EDITOR
    };
    let row = CapacityInstance {
        as_of: now.as_of,
        capacity: Some(7),
        ..RECORD
    };
    denied(editor, &[ACCESS]);
    assert!(review(editor, now, &[RECORD], &[]).is_none());
    assert!(review(editor, SCOPE, &[row], &[]).is_none());
    assert!(review(editor, now, &[row], &[GOING]).is_none());
    assert_eq!(
        review(editor, now, &[row], &[]),
        Some(Below {
            going: 0,
            capacity: 7
        })
    );
}

#[test]
fn same_editor_guest_and_occurrence_ids_in_another_guild_need_independent_evidence() {
    let scope = RsvpSnapshot {
        guild_id: "B",
        ..SCOPE
    };
    let editor = Member {
        snapshot: scope,
        ..EDITOR
    };
    let instance = EventInstance {
        guild_id: scope.guild_id,
        ..RECORD.instance
    };
    let row = CapacityInstance { instance, ..RECORD };
    let guest = RsvpRow {
        snapshot: scope,
        ..GOING
    };
    denied(editor, &[ACCESS]);
    assert!(review(editor, SCOPE, &[row], &[]).is_none());
    assert!(review(editor, scope, &[RECORD], &[guest]).is_none());
    assert!(review(editor, scope, &[row], &[GOING]).is_none());
    assert_eq!(
        review(editor, scope, &[row], &[guest]),
        Some(Equal {
            going: 1,
            capacity: 1
        })
    );
}

#[test]
fn editor_and_occurrence_must_be_concrete_and_exact_before_lookup() {
    let subject = |guild_id, event_instance_id, user_id| Member {
        snapshot: RsvpSnapshot {
            guild_id,
            event_instance_id,
            ..SCOPE
        },
        user_id,
    };
    denied(subject("A", "occurrence", "other"), &[ACCESS]);
    denied(subject("A", "other", "editor"), &[ACCESS]);
    for editor in [
        subject("A", "occurrence", "<@editor>"),
        subject("A,*", "occurrence", "editor"),
        subject("A", "", "editor"),
    ] {
        denied(editor, &[CapacityAccess { editor, ..ACCESS }]);
    }
}

#[test]
fn ambiguous_or_malformed_rows_withhold_the_whole_comparison() {
    assert!(review(EDITOR, SCOPE, &[], &[GOING]).is_none());
    assert!(review(EDITOR, SCOPE, &[RECORD, RECORD], &[GOING]).is_none());
    for capacity in [0, -1] {
        let row = CapacityInstance {
            capacity: Some(capacity),
            ..RECORD
        };
        assert!(review(EDITOR, SCOPE, &[row], &[]).is_none());
    }
    for status in ["draft", "live", "cancelled", "completed", "unknown"] {
        let instance = EventInstance {
            status,
            ..RECORD.instance
        };
        let row = CapacityInstance { instance, ..RECORD };
        assert!(review(EDITOR, SCOPE, &[row], &[GOING]).is_none());
    }
    let instance = EventInstance {
        id: "other",
        ..RECORD.instance
    };
    let row = CapacityInstance { instance, ..RECORD };
    assert!(review(EDITOR, SCOPE, &[row], &[]).is_none());
    let other = RsvpSnapshot {
        event_instance_id: "other",
        ..SCOPE
    };
    for bad in [
        GOING,
        answer(GOING.user_id, "maybe", "slash_command"),
        answer("guest*", "going", "dashboard"),
        answer("second", "going", "unknown"),
        answer("second", "unknown", "dashboard"),
        RsvpRow {
            snapshot: other,
            user_id: "second",
            ..GOING
        },
    ] {
        assert!(review(EDITOR, SCOPE, &[RECORD], &[GOING, bad]).is_none());
    }
}
