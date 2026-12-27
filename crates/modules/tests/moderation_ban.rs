//! Synthetic preflight consumer. One in-memory insertion models the case,
//! optional infraction and audit action together. No durable deduplication,
//! permission lookup, audit emission or Discord action occurs here.
use std::collections::{btree_map::Entry, BTreeMap};

use tjarvis_modules::moderation::{
    preflight_ban, BanBlock, BanCapability, BanCase, BanCheck, TargetRole,
};

const GRANTED: BanCheck<'static> = BanCheck {
    guild_id: "guild-a",
    target_user_id: "target-a",
    ban_capability: BanCapability::Granted,
    target_role: TargetRole::BelowBot,
};

struct Observation {
    case_id: &'static str,
    infraction: Option<&'static str>,
    audit_event: &'static str,
}

fn observe(
    ledger: &mut BTreeMap<String, Observation>,
    case_id: &'static str,
    check: Option<BanCheck<'_>>,
    infraction: Option<&'static str>,
) -> Result<bool, BanBlock> {
    let case = BanCase {
        guild_id: "guild-a",
        target_user_id: "target-a",
        case_id,
    };
    let action = preflight_ban("guild-a", case, check)?;
    match ledger.entry(action.idempotency_key().to_owned()) {
        Entry::Occupied(_) => Ok(false),
        Entry::Vacant(slot) => {
            slot.insert(Observation {
                case_id,
                infraction,
                audit_event: action.audit_event_name(),
            });
            Ok(true)
        }
    }
}

#[test]
fn blocked_preflights_leave_no_case_infraction_or_audit_action() {
    let mut ledger = BTreeMap::new();
    for check in [
        None,
        Some(BanCheck {
            ban_capability: BanCapability::Missing,
            ..GRANTED
        }),
        Some(BanCheck {
            target_role: TargetRole::EqualToBot,
            ..GRANTED
        }),
    ] {
        assert!(observe(&mut ledger, "case-a", check, Some("infraction-a")).is_err());
        assert!(ledger.is_empty());
    }
}

#[test]
fn retries_share_a_single_mock_transaction_per_case() {
    let mut ledger = BTreeMap::new();
    for (id, infraction) in [("case-a", Some("infraction-a")), ("case-b", None)] {
        let mut attempt = || observe(&mut ledger, id, Some(GRANTED), infraction);
        assert!(matches!(attempt(), Ok(true)));
        assert!(matches!(attempt(), Ok(false)));
        // A previous reservation cannot substitute for a current check.
        let revoked = BanCheck {
            ban_capability: BanCapability::Denied,
            ..GRANTED
        };
        assert!(observe(&mut ledger, id, Some(revoked), infraction).is_err());
        let recorded = &ledger[&format!("moderation:guild-a:ban:target-a:{id}")];
        assert_eq!(recorded.case_id, id);
        assert_eq!(recorded.infraction, infraction);
        assert_eq!(recorded.audit_event, "moderation.action_created");
    }
    assert_eq!(ledger.len(), 2);
}
