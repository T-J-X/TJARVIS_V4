//! Exercise the serialized worker plan with one explicit entitlement row per module.
//! These rows are compiler inputs, independent of a module's commercial tier.

use tjarvis_core::CompiledRuntimeConfig;
use tjarvis_db::runtime_config::{
    EntitlementRow, GuildModuleRow, ModuleSettingRow, PublishPlan, PublishResult,
    RuntimeConfigInputError, RuntimeConfigInputRepository, RuntimeConfigInputs,
    RuntimeConfigPublishError, RuntimeConfigPublishRepository,
};
use tjarvis_worker::runtime_config_compiler::{
    RuntimeConfigCompilerService, RuntimeConfigWorkerError,
};

#[path = "../../../tests/fixtures/catalogue.rs"]
mod catalogue;

struct Inputs(Vec<RuntimeConfigInputs>);

impl RuntimeConfigInputRepository for Inputs {
    fn load_inputs(&self, guild_id: &str) -> Result<RuntimeConfigInputs, RuntimeConfigInputError> {
        self.0
            .iter()
            .find(|rows| rows.guild_id == guild_id)
            .cloned()
            .ok_or(RuntimeConfigInputError::NotFound)
    }
}

struct PlanOnly;

impl RuntimeConfigPublishRepository for PlanOnly {
    fn publish(&self, _: &PublishPlan) -> Result<PublishResult, RuntimeConfigPublishError> {
        panic!("planning attempted publication")
    }

    fn publish_invalidation_marker(&self) {
        panic!("planning attempted cache invalidation")
    }
}

fn inputs(guild: &str, deployment: &str, entitlement: &str) -> RuntimeConfigInputs {
    let mut rows = RuntimeConfigInputs {
        guild_id: guild.into(),
        guild_modules: vec![],
        module_settings: vec![],
        entitlements: vec![],
        current_runtime_config_version: Some(5),
    };
    for id in catalogue::LAUNCH {
        rows.guild_modules.push(GuildModuleRow {
            guild_id: guild.into(),
            module_id: id.into(),
            state: deployment.into(),
        });
        rows.entitlements.push(EntitlementRow {
            guild_id: guild.into(),
            module_id: id.into(),
            entitlement_type: "premium".into(),
            state: entitlement.into(),
        });
        for (event, value) in [
            ("FIXTURE", "true"),
            ("FIXTURE", "true"),
            ("OFF", "false"),
            ("MALFORMED", "yes"),
        ] {
            rows.module_settings.push(ModuleSettingRow {
                guild_id: guild.into(),
                module_id: id.into(),
                setting_key: format!("route:{event}"),
                setting_value: value.into(),
            });
        }
    }
    rows
}

fn compiled(plan: PublishPlan, guild: &str) -> CompiledRuntimeConfig {
    assert_eq!(plan.guild_id, guild);
    assert_eq!(plan.module_count, catalogue::LAUNCH.len());
    let config: CompiledRuntimeConfig = serde_json::from_str(&plan.compiled_config).unwrap();
    assert_eq!(config.guild_id, guild);
    assert_eq!(config.version, 6);
    assert_eq!(config.compiled_modules.len(), plan.module_count);
    config
}

fn routes(config: &CompiledRuntimeConfig) -> &[String] {
    config
        .event_routes
        .get("FIXTURE")
        .map(Vec::as_slice)
        .unwrap_or_default()
}

#[test]
fn only_live_modules_with_an_allowing_explicit_state_receive_the_route_once() {
    let mut ids = catalogue::LAUNCH;
    ids.sort_unstable();
    for (deployment, live) in [
        ("live", true),
        ("draft", false),
        ("disabled", false),
        ("needs_setup", false),
        ("error", false),
        ("unknown", false),
    ] {
        for (entitlement, allows) in [
            ("active", true),
            ("trial", true),
            ("expired", false),
            ("revoked", false),
            ("unknown", false),
            ("", false),
        ] {
            let rows = inputs("guild-a", deployment, entitlement);
            let service = RuntimeConfigCompilerService::new(Inputs(vec![rows]), PlanOnly);
            let config = compiled(service.plan("guild-a").unwrap(), "guild-a");
            assert!(config.event_routes.keys().all(|key| key == "FIXTURE"));
            let enabled = live && allows;
            let expected: &[&str] = if enabled { &ids } else { &[] };
            let disabled: &[&str] = if live { &[] } else { &ids };
            let locked: &[&str] = if allows { &[] } else { &ids };
            assert_eq!(routes(&config), expected, "{deployment}/{entitlement:?}");
            assert_eq!(config.enabled_modules, expected);
            assert_eq!(config.disabled_modules, disabled);
            assert_eq!(config.entitlement_locked_modules, locked);
            for (module, id) in config.compiled_modules.iter().zip(ids) {
                assert_eq!(module.module_id, id);
                assert_eq!(module.enabled, enabled, "{id}/{deployment}/{entitlement:?}");
                assert_eq!(
                    module.locked_by_entitlement, !allows,
                    "{id}/{entitlement:?}"
                );
            }
        }
    }
}

#[test]
fn grants_follow_module_and_guild_keys_across_reordered_inputs() {
    let mut a = inputs("guild-a", "live", "revoked");
    let mut b = inputs("guild-b", "live", "expired");
    a.entitlements[0].state = "active".into();
    b.entitlements[1].state = "trial".into();
    let original = RuntimeConfigCompilerService::new(Inputs(vec![a.clone(), b.clone()]), PlanOnly);
    for rows in [&mut a, &mut b] {
        rows.entitlements.reverse();
        rows.guild_modules.rotate_left(2);
        rows.module_settings.reverse();
    }
    let reordered = RuntimeConfigCompilerService::new(Inputs(vec![b, a]), PlanOnly);
    for (guild, id) in [
        ("guild-a", catalogue::LAUNCH[0]),
        ("guild-b", catalogue::LAUNCH[1]),
    ] {
        let plan = reordered.plan(guild).unwrap();
        assert_eq!(plan, original.plan(guild).unwrap());
        let config = compiled(plan, guild);
        assert_eq!(routes(&config), [id]);
        assert_eq!(config.enabled_modules, [id]);
    }
}

#[test]
fn each_route_has_only_its_live_unlocked_subscribers() {
    let mut rows = inputs("guild-a", "disabled", "active");
    rows.module_settings.clear();
    let [first, second, idle, draft, revoked, disabled, ..] = catalogue::LAUNCH;
    for row in &mut rows.guild_modules {
        if [first, second, idle, revoked].contains(&row.module_id.as_str()) {
            row.state = "live".into();
        } else if row.module_id == draft {
            row.state = "draft".into();
        }
    }
    rows.entitlements
        .iter_mut()
        .find(|r| r.module_id == revoked)
        .unwrap()
        .state = "revoked".into();
    for (id, event) in [
        (first, "X"),
        (second, "Y"),
        (draft, "X"),
        (disabled, "Y"),
        (revoked, "X"),
    ] {
        rows.module_settings.push(ModuleSettingRow {
            guild_id: "guild-a".into(),
            module_id: id.into(),
            setting_key: format!("route:{event}"),
            setting_value: "true".into(),
        });
    }
    let mut reordered = rows.clone();
    reordered.guild_modules.reverse();
    reordered.entitlements.rotate_right(1);
    reordered.module_settings.reverse();
    let mut enabled = [first, second, idle];
    enabled.sort_unstable();
    for input in [rows, reordered] {
        let service = RuntimeConfigCompilerService::new(Inputs(vec![input]), PlanOnly);
        let config = compiled(service.plan("guild-a").unwrap(), "guild-a");
        assert_eq!(config.enabled_modules, enabled);
        assert_eq!(config.entitlement_locked_modules, [revoked]);
        assert_eq!(config.event_routes.len(), 2);
        assert_eq!(config.event_routes["X"], [first]);
        assert_eq!(config.event_routes["Y"], [second]);
    }
}

#[test]
fn a_foreign_grant_in_an_otherwise_valid_batch_rejects_the_whole_plan() {
    let mut rows = inputs("guild-a", "live", "active");
    rows.entitlements.last_mut().unwrap().guild_id = "guild-b".into();
    let service = RuntimeConfigCompilerService::new(Inputs(vec![rows]), PlanOnly);
    assert!(matches!(
        service.plan("guild-a"),
        Err(RuntimeConfigWorkerError::Input(
            RuntimeConfigInputError::Internal(_)
        ))
    ));
}
