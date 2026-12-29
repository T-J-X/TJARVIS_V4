//! Synthetic private history only. No case mutation or enforcement.
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::moderation::{
    case_links::{CaseIdentity, InfractionIdentity},
    infraction_window::{
        summarize_infractions, InfractionRead, InfractionRow, InfractionSummary, InfractionTotals,
        InfractionWindow, ModerationGrant, ReviewPermission,
    },
};

const REVIEWER: &str = "staff-A";
const TICK: Duration = Duration::from_micros(1);
const WINDOW: InfractionWindow<'static> = InfractionWindow {
    guild_id: "guild-A",
    target_user_id: "member-A",
    window_minutes: 2,
    as_of: UNIX_EPOCH,
};
const GRANT: ModerationGrant<'static> = ModerationGrant {
    guild_id: "guild-A",
    module_id: "moderation-and-auto-mod",
    enabled: true,
    entitled: true,
    window_minutes: 2,
    as_of: UNIX_EPOCH,
};
const PERMISSION: ReviewPermission<'static> = ReviewPermission {
    window: WINDOW,
    reviewer_user_id: REVIEWER,
    authorized: true,
};
const CASE: CaseIdentity<'static> = CaseIdentity {
    guild_id: "guild-A",
    target_user_id: "member-A",
    case_id: "case-X",
    case_number: 17,
};
const EMPTY: InfractionRead<'static> = InfractionRead {
    window: WINDOW,
    current_and_complete: true,
    cases: &[],
    rows: &[],
};

fn row(id: &'static str, created_at: SystemTime, points: i32) -> InfractionRow<'static> {
    InfractionRow {
        identity: InfractionIdentity {
            guild_id: "guild-A",
            user_id: "member-A",
            infraction_id: id,
            case_id: Some(CASE.case_id),
        },
        created_at,
        as_of: UNIX_EPOCH,
        expires_at: None,
        points: Some(points),
    }
}

fn batch<'a>(rows: &'a [InfractionRow<'a>]) -> InfractionRead<'a> {
    InfractionRead {
        cases: &[CASE],
        rows,
        ..EMPTY
    }
}

fn review(reads: &[InfractionRead<'_>]) -> Option<InfractionSummary> {
    summarize_infractions(WINDOW, REVIEWER, &[GRANT], &[PERMISSION], |scope| {
        assert!(scope == WINDOW);
        reads
    })
}

fn blocked(
    window: InfractionWindow<'_>,
    reviewer: &str,
    grants: &[ModerationGrant<'_>],
    permissions: &[ReviewPermission<'_>],
) {
    assert!(
        summarize_infractions(window, reviewer, grants, permissions, |_| {
            panic!("private lookup before both checks passed")
        })
        .is_none()
    );
}

#[test]
fn exactly_one_current_entitlement_and_separate_review_permission_precede_lookup() {
    let deny = |grants: &[ModerationGrant<'_>], permissions: &[ReviewPermission<'_>]| {
        blocked(WINDOW, REVIEWER, grants, permissions)
    };
    deny(&[], &[PERMISSION]);
    deny(&[GRANT], &[]);
    deny(&[GRANT, GRANT], &[PERMISSION]);
    deny(&[GRANT], &[PERMISSION, PERMISSION]);
    for grant in [
        ModerationGrant {
            enabled: false,
            ..GRANT
        },
        ModerationGrant {
            entitled: false,
            ..GRANT
        },
        ModerationGrant {
            guild_id: "guild-a",
            ..GRANT
        },
        ModerationGrant {
            module_id: "translations-and-language-mesh",
            ..GRANT
        },
        ModerationGrant {
            window_minutes: 3,
            ..GRANT
        },
        ModerationGrant {
            as_of: UNIX_EPOCH - TICK,
            ..GRANT
        },
    ] {
        deny(&[grant], &[PERMISSION]);
        deny(&[grant, GRANT], &[PERMISSION]);
        deny(&[GRANT, grant], &[PERMISSION]);
    }
    let revoked = ReviewPermission {
        authorized: false,
        ..PERMISSION
    };
    deny(&[GRANT], &[revoked]);
    deny(&[GRANT], &[PERMISSION, revoked]);
    deny(&[GRANT], &[revoked, PERMISSION]);
    blocked(WINDOW, "staff-a", &[GRANT], &[PERMISSION]);
    for window in [
        InfractionWindow {
            guild_id: "guild-a",
            ..WINDOW
        },
        InfractionWindow {
            target_user_id: "member-a",
            ..WINDOW
        },
        InfractionWindow {
            window_minutes: 1,
            ..WINDOW
        },
        InfractionWindow {
            as_of: UNIX_EPOCH + TICK,
            ..WINDOW
        },
    ] {
        deny(
            &[GRANT],
            &[ReviewPermission {
                window,
                ..PERMISSION
            }],
        );
        assert!(review(&[InfractionRead { window, ..EMPTY }]).is_none());
    }
}

#[test]
fn matching_evidence_cannot_rescue_invalid_identifiers_or_window_arithmetic() {
    let invalid = |window: InfractionWindow<'_>, reviewer: &str| {
        let grant = ModerationGrant {
            guild_id: window.guild_id,
            window_minutes: window.window_minutes,
            as_of: window.as_of,
            ..GRANT
        };
        let permission = ReviewPermission {
            window,
            reviewer_user_id: reviewer,
            ..PERMISSION
        };
        blocked(window, reviewer, &[grant], &[permission]);
    };
    for bad in ["", "*", "a:b", "a ", "a\n"] {
        invalid(
            InfractionWindow {
                guild_id: bad,
                ..WINDOW
            },
            REVIEWER,
        );
        invalid(
            InfractionWindow {
                target_user_id: bad,
                ..WINDOW
            },
            REVIEWER,
        );
        invalid(WINDOW, bad);
    }
    for window_minutes in [i32::MIN, -1, 0] {
        invalid(
            InfractionWindow {
                window_minutes,
                ..WINDOW
            },
            REVIEWER,
        );
    }
    // Find the earliest representable whole second on this platform.
    let mut earliest = UNIX_EPOCH;
    for bit in (0..64).rev() {
        if let Some(earlier) = earliest.checked_sub(Duration::from_secs(1_u64 << bit)) {
            earliest = earlier;
        }
    }
    assert!(earliest.checked_sub(Duration::from_secs(60)).is_none());
    invalid(
        InfractionWindow {
            as_of: earliest,
            ..WINDOW
        },
        REVIEWER,
    );
}

#[test]
fn incomplete_or_ambiguous_observations_are_distinct_from_a_confirmed_zero() {
    assert_eq!(review(&[EMPTY]), Some(InfractionSummary::default()));
    assert!(review(&[]).is_none());
    assert!(review(&[EMPTY, EMPTY]).is_none());
    let partial = InfractionRead {
        current_and_complete: false,
        ..EMPTY
    };
    assert!(review(&[partial]).is_none());
    assert!(review(&[partial, EMPTY]).is_none());
    assert!(review(&[EMPTY, partial]).is_none());
}

#[test]
fn creation_boundaries_and_expiry_facts_remain_separate_across_the_epoch() {
    let start = UNIX_EPOCH - Duration::from_secs(120);
    let mut expired = row("a", start, -3);
    expired.expires_at = Some(UNIX_EPOCH - TICK);
    let mut exact = row("A", start + TICK, 0);
    exact.expires_at = Some(UNIX_EPOCH);
    let mut later = row("b", UNIX_EPOCH, i32::MAX);
    later.expires_at = Some(UNIX_EPOCH + TICK);
    let mut unlinked = row("c", UNIX_EPOCH - TICK, i32::MAX);
    unlinked.identity.case_id = None;

    let mut rows = [expired, exact, later, unlinked];
    let summary = review(&[batch(&rows)]).unwrap();
    let totals = |records, points| InfractionTotals { records, points };
    let max = i64::from(i32::MAX);
    assert_eq!(summary.observed, totals(4, 2 * max - 3));
    assert_eq!(summary.expired, totals(1, -3));
    assert_eq!(summary.expires_at_review, totals(1, 0));
    assert_eq!(summary.unexpired, totals(1, max));
    assert_eq!(summary.no_expiry, totals(1, max));
    assert_eq!(summary.created_at_start, totals(1, -3));
    assert_eq!(summary.created_at_review, totals(1, max));
    assert_eq!(format!("{summary:#?}"), "InfractionSummary([redacted])");
    assert_eq!(
        format!("{:?}", summary.observed),
        "InfractionTotals([redacted])"
    );
    rows.reverse();
    assert_eq!(review(&[batch(&rows)]), Some(summary));
}

#[test]
fn no_partial_total_survives_a_bad_identity_duplicate_link_clock_or_point_value() {
    let first = row("one", UNIX_EPOCH - TICK, 1);
    let second = row("two", UNIX_EPOCH - TICK, 2);
    let reject = |bad| {
        for rows in [[first, bad], [bad, first]] {
            assert!(review(&[batch(&rows)]).is_none());
        }
    };
    reject(first);
    reject(InfractionRow {
        points: Some(2),
        ..first
    });
    reject(InfractionRow {
        points: None,
        ..second
    });
    reject(InfractionRow {
        as_of: UNIX_EPOCH - TICK,
        ..second
    });
    reject(InfractionRow {
        as_of: UNIX_EPOCH + TICK,
        ..second
    });
    reject(InfractionRow {
        created_at: UNIX_EPOCH + TICK,
        ..second
    });
    reject(InfractionRow {
        created_at: UNIX_EPOCH - Duration::from_secs(120) - TICK,
        ..second
    });
    reject(InfractionRow {
        expires_at: Some(second.created_at - TICK),
        ..second
    });
    for identity in [
        InfractionIdentity {
            guild_id: "guild-a",
            ..second.identity
        },
        InfractionIdentity {
            user_id: "member-a",
            ..second.identity
        },
        InfractionIdentity {
            infraction_id: "*",
            ..second.identity
        },
        InfractionIdentity {
            case_id: Some("17"),
            ..second.identity
        },
        InfractionIdentity {
            case_id: None,
            ..first.identity
        },
    ] {
        reject(InfractionRow { identity, ..second });
    }
    let rows = [first];
    for cases in [
        &[][..],
        &[CASE, CASE],
        &[CaseIdentity {
            guild_id: "guild-a",
            ..CASE
        }],
        &[CaseIdentity {
            target_user_id: "member-a",
            ..CASE
        }],
    ] {
        assert!(review(&[InfractionRead {
            cases,
            ..batch(&rows)
        }])
        .is_none());
    }
}

#[test]
fn a_valid_case_outside_the_requested_links_withholds_the_entire_summary() {
    let unrelated = CaseIdentity {
        case_id: "case-Y",
        case_number: 18,
        ..CASE
    };
    let rows = [row("one", UNIX_EPOCH, 2)];
    assert_eq!(review(&[batch(&rows)]).unwrap().observed.records, 1);
    let cases = [CASE, unrelated];
    assert!(review(&[InfractionRead {
        cases: &cases,
        ..batch(&rows)
    }])
    .is_none());
    assert!(review(&[InfractionRead {
        cases: &[unrelated],
        ..EMPTY
    }])
    .is_none());
}

#[test]
fn the_largest_integer_window_preserves_minutes_without_wrapping_seconds() {
    let as_of = UNIX_EPOCH + Duration::from_secs(60 * i32::MAX as u64);
    let window = InfractionWindow {
        window_minutes: i32::MAX,
        as_of,
        ..WINDOW
    };
    let grant = ModerationGrant {
        window_minutes: i32::MAX,
        as_of,
        ..GRANT
    };
    let permission = ReviewPermission {
        window,
        ..PERMISSION
    };
    let rows = [InfractionRow {
        as_of,
        ..row("one", UNIX_EPOCH, i32::MIN)
    }];
    let reads = [InfractionRead {
        window,
        ..batch(&rows)
    }];
    let summary =
        summarize_infractions(window, REVIEWER, &[grant], &[permission], |_| &reads).unwrap();
    assert_eq!(summary.created_at_start.records, 1);
    assert_eq!(summary.observed.points, i64::from(i32::MIN));
}

#[test]
fn refresh_requires_new_access_and_new_rows_before_reclassifying_expiry() {
    let mut original = row("one", UNIX_EPOCH, 4);
    original.expires_at = Some(UNIX_EPOCH + TICK);
    let rows = [original];
    let old = batch(&rows);
    assert_eq!(review(&[old]).unwrap().unexpired.records, 1);
    let as_of = UNIX_EPOCH + TICK * 2;
    let window = InfractionWindow { as_of, ..WINDOW };
    let grant = ModerationGrant { as_of, ..GRANT };
    let permission = ReviewPermission {
        window,
        ..PERMISSION
    };
    blocked(window, REVIEWER, &[GRANT], &[permission]);
    blocked(window, REVIEWER, &[grant], &[PERMISSION]);
    let refreshed = |read| {
        let reads = [read];
        summarize_infractions(window, REVIEWER, &[grant], &[permission], |_| &reads)
    };
    assert!(refreshed(old).is_none());
    assert!(refreshed(InfractionRead { window, ..old }).is_none());
    let current = [InfractionRow { as_of, ..original }];
    let summary = refreshed(InfractionRead {
        window,
        ..batch(&current)
    })
    .unwrap();
    assert_eq!(summary.expired.records, 1);
    assert_eq!(summary.unexpired.records, 0);
}
