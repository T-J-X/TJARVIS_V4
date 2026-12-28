use std::cell::Cell;

use serde_json::json;
use tjarvis_bot::gateway::dispatch_compiled;
use tjarvis_core::CompiledRuntimeConfig;
use tjarvis_db::runtime_config::{
    EntitlementRow, GuildModuleRow, ModuleSettingRow, PublishPlan, PublishResult,
    RuntimeConfigInputError, RuntimeConfigInputRepository, RuntimeConfigInputs,
    RuntimeConfigPublishError, RuntimeConfigPublishRepository,
};
use tjarvis_discord::gateway::{
    event::RawGatewayEvent, Capability, DispatchContext, DispatchResult, Dispatcher,
    NormalizedGatewayEvent,
};
use tjarvis_worker::runtime_config_compiler::RuntimeConfigCompilerService;

#[path = "fixtures/compiled_keys.rs"]
mod compiled_keys;
#[path = "fixtures/guild_subscription.rs"]
mod guild_subscription;

const TRANSLATIONS: &str = "translations-and-language-mesh";
const MODULES: [&str; 3] = ["utilities", TRANSLATIONS, "auto-responder-and-triggers"];

struct Inputs<'a> {
    version: i64,
    grants_for_a: &'a [&'a str],
}

impl RuntimeConfigInputRepository for Inputs<'_> {
    fn load_inputs(&self, guild: &str) -> Result<RuntimeConfigInputs, RuntimeConfigInputError> {
        let grant = |id: &str, state: &str| EntitlementRow {
            guild_id: guild.into(),
            module_id: id.into(),
            entitlement_type: "fixture".into(),
            state: state.into(),
        };
        let mut entitlements = vec![grant("utilities", "active")];
        if guild == "guild-a" {
            entitlements.extend(self.grants_for_a.iter().map(|s| grant(TRANSLATIONS, s)));
        }
        let mut rows = RuntimeConfigInputs {
            guild_id: guild.into(),
            current_runtime_config_version: Some(self.version),
            guild_modules: vec![],
            module_settings: vec![],
            entitlements,
        };
        for id in MODULES {
            rows.guild_modules.push(GuildModuleRow {
                guild_id: guild.into(),
                module_id: id.into(),
                state: "live".into(),
            });
            for key in ["route:MESSAGE_CREATE", "fixture_flag"] {
                rows.module_settings.push(ModuleSettingRow {
                    guild_id: guild.into(),
                    module_id: id.into(),
                    setting_key: key.into(),
                    setting_value: "true".into(),
                });
            }
        }
        Ok(rows)
    }
}

struct PlanOnly;

impl RuntimeConfigPublishRepository for PlanOnly {
    fn publish(&self, _: &PublishPlan) -> Result<PublishResult, RuntimeConfigPublishError> {
        panic!("unexpected publication")
    }

    fn publish_invalidation_marker(&self) {
        panic!("unexpected cache invalidation")
    }
}

struct Recorder(&'static str, Cell<usize>);

impl Dispatcher for Recorder {
    fn module_id(&self) -> &'static str {
        self.0
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[]
    }

    fn dispatch(&self, _: &NormalizedGatewayEvent, _: &DispatchContext) -> DispatchResult {
        self.1.set(self.1.get() + 1);
        DispatchResult::Dispatched
    }
}

#[test]
fn translation_grants_change_only_their_own_guild_and_module() {
    let changes: &[(&[&str], bool)] = &[
        (&[], false),
        (&["active"], true),
        (&["expired"], false),
        (&["trial"], true),
        (&["revoked"], false),
        (&["revoked", "active"], false),
    ];
    for (version, &(grants_for_a, allowed)) in (1..).zip(changes) {
        let inputs = Inputs {
            version,
            grants_for_a,
        };
        let service = RuntimeConfigCompilerService::new(inputs, PlanOnly);
        for guild in ["guild-a", "guild-b"] {
            let plan = service.plan(guild).unwrap();
            let config: CompiledRuntimeConfig =
                serde_json::from_str(&plan.compiled_config).unwrap();
            assert_eq!(config.guild_id, guild);
            let frame =
                json!({"op": 0, "t": "MESSAGE_CREATE", "s": version, "d": {"guild_id": guild}});
            let raw = RawGatewayEvent::from_json_str(&frame.to_string()).unwrap();
            let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
            let context = DispatchContext {
                guild_id: Some(guild.into()),
                shard_id: event.source_shard,
                event_sequence: event.sequence,
                capabilities: vec![],
            };
            let routes = &config.event_routes["MESSAGE_CREATE"];
            let expected = [true, guild == "guild-a" && allowed, false];
            for (id, enabled) in MODULES.into_iter().zip(expected) {
                let recorder = Recorder(id, Cell::new(0));
                let result = dispatch_compiled(&config, &recorder, &event, &context);
                assert_eq!(
                    recorder.1.get(),
                    usize::from(enabled),
                    "{guild}/{version}/{id}"
                );
                assert_eq!(matches!(result, DispatchResult::Dispatched), enabled);
                let entry = config
                    .compiled_modules
                    .iter()
                    .find(|m| m.module_id == id)
                    .unwrap();
                assert_eq!(entry.enabled, enabled);
                assert_eq!(routes.iter().any(|m| m == id), enabled);
                if !enabled {
                    assert!(entry.event_routes.is_empty() && entry.feature_flags.is_empty());
                    let prefix = format!("{id}.");
                    assert!(!config.feature_flags.keys().any(|k| k.starts_with(&prefix)));
                }
            }
        }
    }
}
