//! Synthetic private reads. No message, moderation action or successful
//! preflight establishes authority to read history. No writes or enforcement.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tjarvis_modules::moderation::{
    case_links::{
        review_case_links, CaseIdentity, CaseLinkSummary, CaseSnapshot, InfractionIdentity,
    },
    preflight_ban, BanCapability, BanCase, BanCheck, TargetRole,
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Review {
    guild: &'static str,
    reviewer: &'static str,
    target: &'static str,
    as_of: SystemTime,
}

const REVIEW: Review = Review {
    guild: "a",
    reviewer: "reviewer",
    target: "subject",
    as_of: UNIX_EPOCH,
};

// Test-only caller. Require an independent current review decision before
// even requesting the two projections for this guild and target.
fn read<'a>(
    request: Review,
    access: Option<(Review, bool)>,
    lookup: impl FnOnce(&str, &str) -> Option<CaseSnapshot<'a>>,
) -> Option<CaseLinkSummary> {
    let concrete = |id: &str| {
        !id.is_empty()
            && id != "*"
            && !id
                .chars()
                .any(|c| c == ':' || c.is_control() || c.is_whitespace())
    };
    if ![request.guild, request.reviewer, request.target]
        .into_iter()
        .all(concrete)
        || access != Some((request, true))
    {
        return None;
    }
    review_case_links(
        request.guild,
        request.target,
        lookup(request.guild, request.target),
    )
}

#[test]
fn even_matching_evidence_cannot_trigger_an_unscoped_read() {
    for bad in ["", "*", "a:b", "a ", "a\n"] {
        for request in [
            Review {
                guild: bad,
                ..REVIEW
            },
            Review {
                reviewer: bad,
                ..REVIEW
            },
            Review {
                target: bad,
                ..REVIEW
            },
        ] {
            assert!(read(request, Some((request, true)), |_, _| {
                panic!("invalid scope reached history lookup")
            })
            .is_none());
        }
    }
}

#[test]
fn a_preflighted_case_needs_separate_review_rights_and_an_exact_case_reference() {
    let case = BanCase {
        guild_id: "a",
        target_user_id: "subject",
        case_id: "case-a",
    };
    let check = BanCheck {
        guild_id: REVIEW.guild,
        target_user_id: REVIEW.target,
        ban_capability: BanCapability::Granted,
        target_role: TargetRole::BelowBot,
    };
    let action = preflight_ban(REVIEW.guild, case, Some(check)).unwrap();
    let denied = |decision| {
        let result = read(REVIEW, decision, |_, _| {
            panic!("unauthorized history lookup")
        });
        assert!(result.is_none());
    };
    denied(None);
    denied(Some((REVIEW, false)));
    for other in [
        Review {
            guild: "b",
            ..REVIEW
        },
        Review {
            reviewer: "other",
            ..REVIEW
        },
        Review {
            target: "other",
            ..REVIEW
        },
    ] {
        denied(Some((other, true)));
    }

    // This synthetic repository independently confirms the case exists.
    let cases = [CaseIdentity {
        guild_id: case.guild_id,
        target_user_id: case.target_user_id,
        case_id: case.case_id,
        case_number: 17,
    }];
    let linked = InfractionIdentity {
        guild_id: case.guild_id,
        user_id: case.target_user_id,
        infraction_id: "infraction",
        case_id: Some(case.case_id),
    };
    let snapshot = CaseSnapshot {
        guild_id: REVIEW.guild,
        target_user_id: REVIEW.target,
        current_and_complete: true,
        cases: &cases,
        infractions: &[linked],
    };
    let granted = Some((REVIEW, true));
    let summary = read(REVIEW, granted, |guild, target| {
        assert!(guild == case.guild_id && target == case.target_user_id);
        Some(snapshot)
    })
    .unwrap();
    assert!(summary.cases == 1 && summary.linked_infractions == 1);
    // A retry key identifies the action. It cannot serve as the case ID.
    let wrong = [InfractionIdentity {
        case_id: Some(action.idempotency_key()),
        ..linked
    }];
    let misbound = CaseSnapshot {
        infractions: &wrong,
        ..snapshot
    };
    assert!(read(REVIEW, granted, |_, _| Some(misbound)).is_none());
}

#[test]
fn a_refresh_after_deletion_requires_current_access_and_confirmed_null() {
    let later = Review {
        as_of: UNIX_EPOCH + Duration::from_secs(1),
        ..REVIEW
    };
    let stale = read(later, Some((REVIEW, true)), |_, _| {
        panic!("stale authorization")
    });
    assert!(stale.is_none());
    let granted = Some((later, true));
    let prior = InfractionIdentity {
        guild_id: later.guild,
        user_id: later.target,
        infraction_id: "infraction",
        case_id: Some("case-a"),
    };
    let unresolved = CaseSnapshot {
        guild_id: later.guild,
        target_user_id: later.target,
        current_and_complete: true,
        cases: &[],
        infractions: &[prior],
    };
    assert!(read(later, granted, |_, _| Some(unresolved)).is_none());
    // Only a complete refreshed read can attest to ON DELETE SET NULL.
    let cleared = CaseSnapshot {
        infractions: &[InfractionIdentity {
            case_id: None,
            ..prior
        }],
        ..unresolved
    };
    let partial = CaseSnapshot {
        current_and_complete: false,
        ..cleared
    };
    assert!(read(later, granted, |_, _| Some(partial)).is_none());
    let summary = read(later, granted, |_, _| Some(cleared)).unwrap();
    assert!(
        summary.cases == 0 && summary.linked_infractions == 0 && summary.unlinked_infractions == 1
    );
}
