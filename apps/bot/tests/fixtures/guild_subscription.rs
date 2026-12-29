//! Offline bridge from synthetic receipts to a freshly compiled guild plan.
//! Nothing here grants user authority or authenticates billing input.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, json, Cell, CompiledRuntimeConfig, DispatchContext, DispatchResult,
    EntitlementRow, Inputs, NormalizedGatewayEvent, PlanOnly, RawGatewayEvent, Recorder,
    RuntimeConfigCompilerService, RuntimeConfigInputError, RuntimeConfigInputRepository,
    RuntimeConfigInputs, MODULES, TRANSLATIONS,
};
use tjarvis_billing::guild_receipts::{
    normalize_translations, GuildReceipt, ReceiptState, TranslationSku,
};
use tjarvis_worker::runtime_config_compiler::RuntimeConfigWorkerError;

#[path = "receipt_changes.rs"]
mod receipt_changes;
#[path = "receipt_route.rs"]
mod receipt_route;
#[path = "sku_mesh.rs"]
mod sku_mesh;

const SKU: TranslationSku<'static> = TranslationSku {
    application_id: "synthetic-application",
    sku_id: "synthetic-sku",
};
const A: &str = "guild-a";
const B: &str = "guild-b";
const WIRE: &str = "MESSAGE_CREATE";

fn at(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

fn receipt(id: &'static str, start: u64, end: u64) -> GuildReceipt<'static> {
    GuildReceipt {
        id,
        guild_id: Some(A),
        application_id: SKU.application_id,
        sku_id: SKU.sku_id,
        state: ReceiptState::Active,
        starts_at: at(start),
        ends_at: at(end),
    }
}

struct Resolved<'a>(&'a RuntimeConfigInputs);

impl RuntimeConfigInputRepository for Resolved<'_> {
    fn load_inputs(&self, guild: &str) -> Result<RuntimeConfigInputs, RuntimeConfigInputError> {
        assert_eq!(guild, self.0.guild_id);
        Ok(self.0.clone())
    }
}

fn projected(guild: &str, receipts: &[GuildReceipt<'_>], now: SystemTime) -> RuntimeConfigInputs {
    let mut rows = Inputs {
        version: 1,
        grants_for_a: &[],
    }
    .load_inputs(guild)
    .unwrap();
    // Preserve the grant's own tenant and module through worker validation.
    if let Some(grant) = normalize_translations(SKU, guild, receipts, now) {
        assert!(grant.valid_until() > now);
        rows.entitlements.push(EntitlementRow {
            guild_id: grant.guild_id().into(),
            module_id: grant.module_id().into(),
            entitlement_type: "fixture".into(),
            state: "active".into(),
        });
    }
    rows
}

fn dispatch(rows: &RuntimeConfigInputs, allowed: bool) {
    let guild = rows.guild_id.as_str();
    let plan = RuntimeConfigCompilerService::new(Resolved(rows), PlanOnly)
        .plan(guild)
        .unwrap();
    // Compare the entire serialized plan to the existing opaque grant fixture.
    // This also catches extra fields that deserialization would silently ignore.
    let baseline = Inputs {
        version: 1,
        grants_for_a: if allowed { &["active"] } else { &[] },
    };
    let expected = RuntimeConfigCompilerService::new(baseline, PlanOnly)
        .plan(guild)
        .unwrap();
    assert!(plan == expected, "unexpected runtime plan for {guild}");
    for private in [
        "synthetic-",
        "receipt_id",
        "application_id",
        "sku_id",
        "starts_at",
        "ends_at",
        "valid_until",
        "entitlement_type",
    ] {
        assert!(!plan.compiled_config.contains(private));
    }
    let config: CompiledRuntimeConfig = serde_json::from_str(&plan.compiled_config).unwrap();
    let frame = json!({"op":0,"s":1,"t":WIRE,"d":{"guild_id":guild}});
    let raw = RawGatewayEvent::from_json_str(&frame.to_string()).unwrap();
    let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
    let context = DispatchContext {
        guild_id: Some(guild.into()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    for id in MODULES {
        let enabled = id == "utilities" || (id == TRANSLATIONS && allowed);
        let entry = config
            .compiled_modules
            .iter()
            .find(|m| m.module_id == id)
            .unwrap();
        assert_eq!(entry.enabled, enabled);
        assert_eq!(entry.locked_by_entitlement, !enabled);
        let recorder = Recorder(id, Cell::new(0));
        let result = dispatch_compiled(&config, &recorder, &event, &context);
        assert_eq!(recorder.1.get(), usize::from(enabled), "{guild}/{id}");
        assert!(matches!(
            (enabled, result),
            (true, DispatchResult::Dispatched) | (false, DispatchResult::Ignored)
        ));
    }
}

#[track_caller]
fn check(receipts: &[GuildReceipt<'_>], now: u64, allow_a: bool) {
    // Give both tenants the same evidence. Only A can own these receipts.
    for guild in [A, B] {
        let rows = projected(guild, receipts, at(now));
        let allowed = guild == A && allow_a;
        assert_eq!(rows.entitlements.len(), 1 + usize::from(allowed));
        dispatch(&rows, allowed);
    }
}

#[test]
fn fresh_plans_keep_one_subscription_until_the_last_receipt_ends() {
    let first = receipt("synthetic-first", 10, 30);
    let second = receipt("synthetic-second", 20, 40);
    for _ in 0..2 {
        check(&[first], 15, true);
    }
    for snapshot in [[first, second], [second, first]] {
        check(&snapshot, 25, true);
        check(&snapshot, 30, true);
        check(&snapshot, 39, true);
        check(&snapshot, 40, false);
    }
}

#[test]
fn missing_inactive_misbound_or_duplicate_receipts_never_route_translations() {
    let active = receipt("synthetic-original", 10, 30);
    check(&[], 15, false);
    check(&[active], 9, false);
    let foreign = GuildReceipt {
        guild_id: Some(B),
        ..active
    };
    dispatch(&projected(A, &[foreign], at(15)), false);
    for state in [
        ReceiptState::Pending,
        ReceiptState::Expired,
        ReceiptState::Deleted,
        ReceiptState::Unknown,
    ] {
        check(&[GuildReceipt { state, ..active }], 15, false);
    }
    for wrong in [
        GuildReceipt {
            guild_id: None,
            ..active
        },
        GuildReceipt {
            application_id: "synthetic-other-app",
            ..active
        },
        GuildReceipt {
            sku_id: "synthetic-other-sku",
            ..active
        },
    ] {
        check(&[wrong], 15, false);
    }
    let deleted = GuildReceipt {
        state: ReceiptState::Deleted,
        ..active
    };
    for duplicate in [[active, active], [active, deleted], [deleted, active]] {
        check(&duplicate, 15, false);
    }
}

#[test]
fn normalization_cannot_bypass_worker_scope_or_compiler_duplicate_checks() {
    let mut rows = projected(A, &[receipt("synthetic-bridge", 10, 30)], at(15));
    let index = rows
        .entitlements
        .iter()
        .position(|row| row.module_id == TRANSLATIONS)
        .unwrap();
    let mut duplicate = rows.clone();
    duplicate
        .entitlements
        .push(rows.entitlements[index].clone());
    dispatch(&duplicate, false);

    // Move just one resolved row to the other guild before the worker drops
    // row-level guild IDs. The worker must refuse to produce a plan.
    rows.entitlements[index].guild_id = B.into();
    let service = RuntimeConfigCompilerService::new(Resolved(&rows), PlanOnly);
    assert!(matches!(
        service.plan(A),
        Err(RuntimeConfigWorkerError::Input(
            RuntimeConfigInputError::Internal(_)
        ))
    ));
}
