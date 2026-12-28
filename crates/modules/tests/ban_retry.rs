//! Synthetic ledger only. Retrying can inspect an existing observation but
//! cannot insert a case, append an infraction or emit another audit event.
use std::collections::{btree_map::Entry, BTreeMap};

use tjarvis_modules::moderation::{
    ban_retry::{matches_recorded_ban, RecordedCase},
    case_links::CaseIdentity,
    preflight_ban, BanCapability, BanCase, BanCheck, BanPreflight, TargetRole,
};

const EAST: CaseIdentity<'static> = CaseIdentity {
    guild_id: "guild-east",
    target_user_id: "target",
    case_id: "case-east",
    case_number: 12,
};
const WEST: CaseIdentity<'static> = CaseIdentity {
    guild_id: "guild-west",
    case_id: "case-west",
    ..EAST
};

fn granted(case: CaseIdentity<'_>) -> BanCheck<'_> {
    BanCheck {
        guild_id: case.guild_id,
        target_user_id: case.target_user_id,
        ban_capability: BanCapability::Granted,
        target_role: TargetRole::BelowBot,
    }
}

fn plan(case: CaseIdentity<'_>) -> BanPreflight {
    let ban = BanCase {
        guild_id: case.guild_id,
        target_user_id: case.target_user_id,
        case_id: case.case_id,
    };
    preflight_ban(case.guild_id, ban, Some(granted(case))).unwrap()
}

struct Observation {
    case: CaseIdentity<'static>,
    infraction: Option<&'static str>,
    audit: &'static str,
}

#[test]
fn only_the_exact_record_can_confirm_a_retry_after_access_or_metadata_drift() {
    // Separate guilds can have the same case number for the same target.
    let mut ledger = BTreeMap::new();
    for (case, infraction) in [(EAST, Some("linked")), (WEST, None)] {
        let action = plan(case);
        let Entry::Vacant(slot) = ledger.entry(action.idempotency_key().to_owned()) else {
            panic!("independent synthetic cases collided");
        };
        slot.insert(Observation {
            case,
            infraction,
            audit: action.audit_event_name(),
        });
    }
    let recorded = |case| {
        let key = plan(case);
        let (stored_key, row) = ledger.get_key_value(key.idempotency_key()).unwrap();
        RecordedCase {
            identity: row.case,
            idempotency_key: stored_key,
            action: "ban",
            current_and_complete: true,
        }
    };
    let totals = || {
        (
            ledger.len(),
            ledger
                .values()
                .filter(|row| row.infraction.is_some())
                .count(),
            ledger
                .values()
                .filter(|row| row.audit == "moderation.action_created")
                .count(),
        )
    };
    assert_eq!(totals(), (2, 1, 2));

    for (original, other) in [(EAST, WEST), (WEST, EAST)] {
        let exact = recorded(original);
        let foreign = recorded(other);
        let fresh = granted(original);
        let retry = |check, rows: &[RecordedCase<'_>]| {
            let matched = matches_recorded_ban(original.guild_id, original, check, rows);
            assert_eq!(totals(), (2, 1, 2));
            matched
        };
        assert!(retry(Some(fresh), &[exact]));

        // The independently supplied case number is absent from the retry key.
        let renumbered = CaseIdentity {
            case_number: original.case_number + 1,
            ..original
        };
        assert!(plan(renumbered).idempotency_key() == exact.idempotency_key);
        assert!(!matches_recorded_ban(
            original.guild_id,
            renumbered,
            Some(fresh),
            &[exact]
        ));
        let collision = RecordedCase {
            identity: renumbered,
            ..exact
        };
        let swapped_key = RecordedCase {
            idempotency_key: foreign.idempotency_key,
            ..exact
        };
        let stale = RecordedCase {
            current_and_complete: false,
            ..exact
        };
        assert!(!retry(Some(fresh), &[]));
        assert!(!retry(Some(fresh), &[exact, exact]));
        for bad in [foreign, collision, swapped_key, stale] {
            assert!(!retry(Some(fresh), &[bad]));
            assert!(!retry(Some(fresh), &[bad, exact]));
            assert!(!retry(Some(fresh), &[exact, bad]));
        }
        for revoked in [
            None,
            Some(granted(other)),
            Some(BanCheck {
                ban_capability: BanCapability::Denied,
                ..fresh
            }),
            Some(BanCheck {
                target_role: TargetRole::EqualToBot,
                ..fresh
            }),
        ] {
            assert!(!retry(revoked, &[exact]));
            assert!(retry(Some(granted(original)), &[recorded(original)]));
        }
        let row = &ledger[exact.idempotency_key];
        assert_eq!(row.case.case_number, original.case_number);
        assert!(row.infraction == (original.guild_id == EAST.guild_id).then_some("linked"));
    }
}
