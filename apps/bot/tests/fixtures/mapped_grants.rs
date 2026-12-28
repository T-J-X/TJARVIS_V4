//! A receipt ID is opaque even when it equals a real launch module ID.

use std::{
    collections::BTreeSet,
    time::{Duration, UNIX_EPOCH},
};

use super::{exercise, plan, rows, scoped, EntitlementRow, Expected, SUBSCRIBERS};
use tjarvis_billing::guild_receipts::{
    normalize_translations, GuildReceipt, ReceiptState, TranslationSku,
};

mod roster {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/catalogue.rs"
    ));
}

const TARGET: &str = "translations-and-language-mesh";
const BENEFICIARY: &str = "guild-b";

#[test]
fn receipt_id_cannot_select_a_module_or_override_an_independent_grant() {
    let sku = TranslationSku {
        application_id: "fixture-app",
        sku_id: "fixture-translations",
    };
    let ids: BTreeSet<_> = SUBSCRIBERS.iter().map(|&(id, _)| id).collect();
    assert_eq!(
        ids,
        roster::LAUNCH
            .into_iter()
            .chain(["music"])
            .collect::<BTreeSet<_>>()
    );
    let now = UNIX_EPOCH + Duration::from_secs(10);

    for collision in roster::LAUNCH {
        let receipt = GuildReceipt {
            id: collision,
            guild_id: Some(BENEFICIARY),
            application_id: sku.application_id,
            sku_id: sku.sku_id,
            state: ReceiptState::Active,
            starts_at: UNIX_EPOCH,
            ends_at: now + Duration::from_secs(10),
        };
        for guild in ["guild-a", BENEFICIARY] {
            let grant = normalize_translations(sku, guild, &[receipt], now);
            assert_eq!(
                grant.as_ref().map(|g| (g.guild_id(), g.module_id())),
                (guild == BENEFICIARY).then_some((BENEFICIARY, TARGET)),
                "{guild}/{collision}"
            );
            for independent in [false, true] {
                // The receipt ID never reaches the compiler. Exercise the two
                // identical no-trial controls once, plus every independent trial.
                if !independent && collision != TARGET {
                    continue;
                }
                let mut input = rows(guild, 1, "live", &[]);
                if independent {
                    input.entitlements.push(EntitlementRow {
                        guild_id: guild.into(),
                        module_id: collision.into(),
                        entitlement_type: "fixture".into(),
                        state: "trial".into(),
                    });
                }
                if let Some(g) = &grant {
                    input.entitlements.push(EntitlementRow {
                        guild_id: g.guild_id().into(),
                        module_id: g.module_id().into(),
                        entitlement_type: "fixture".into(),
                        state: "active".into(),
                    });
                }

                let config = plan(input);
                let expected = |id: &str| {
                    // Two resolved Translations rows are still ambiguous.
                    let count = usize::from(independent && id == collision)
                        + usize::from(guild == BENEFICIARY && id == TARGET);
                    count == 1
                };
                assert_eq!(config.compiled_modules.len(), ids.len());
                let (enabled_ids, locked_ids): (Vec<_>, Vec<_>) =
                    ids.iter().copied().partition(|id| expected(id));
                assert_eq!(config.enabled_modules, enabled_ids);
                assert_eq!(config.entitlement_locked_modules, locked_ids);
                for &id in &ids {
                    let entry = config
                        .compiled_modules
                        .iter()
                        .find(|m| m.module_id == id)
                        .unwrap();
                    let enabled = expected(id);
                    assert_eq!(
                        entry.enabled, enabled,
                        "{guild}/{collision}/{independent}/{id}"
                    );
                    assert_eq!(entry.locked_by_entitlement, !enabled);
                    if !enabled {
                        assert!(entry.event_routes.is_empty() && entry.feature_flags.is_empty());
                        let prefix = format!("{id}.");
                        assert!(!config
                            .feature_flags
                            .keys()
                            .any(|key| key.starts_with(&prefix)));
                        assert!(!config
                            .event_routes
                            .values()
                            .flatten()
                            .any(|target| target == id));
                    }
                }

                // The parent suite covers all off-manifest pairs. Check each
                // reviewed subscription and one exclusion for every unwired ID.
                for &(id, subscriptions) in SUBSCRIBERS {
                    let wires = if subscriptions.is_empty() {
                        &["MESSAGE_CREATE"][..]
                    } else {
                        subscriptions
                    };
                    for &wire in wires {
                        let event = scoped(wire, guild);
                        let outcome = if expected(id) && !subscriptions.is_empty() {
                            Expected::Subscribed
                        } else {
                            Expected::Excluded
                        };
                        exercise(&config, id, &event, guild, outcome);
                    }
                }
            }
        }
    }
}
