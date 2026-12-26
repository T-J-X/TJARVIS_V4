use std::cell::RefCell;
use std::rc::Rc;

use tjarvis_db::runtime_config::{
    EntitlementRow, GuildModuleRow, ModuleSettingRow, PublishPlan, PublishResult,
    RuntimeConfigInputError, RuntimeConfigInputRepository, RuntimeConfigInputs,
    RuntimeConfigPublishError, RuntimeConfigPublishRepository,
};
use tjarvis_worker::runtime_config_compiler::{
    RuntimeConfigCompilerService, RuntimeConfigWorkerError,
};

struct StubInputRepository {
    next: RuntimeConfigInputs,
}

impl RuntimeConfigInputRepository for StubInputRepository {
    fn load_inputs(&self, guild_id: &str) -> Result<RuntimeConfigInputs, RuntimeConfigInputError> {
        if self.next.guild_id != guild_id {
            return Err(RuntimeConfigInputError::NotFound);
        }
        Ok(self.next.clone())
    }
}

#[derive(Clone)]
struct StubPublishRepository {
    published: Rc<RefCell<Vec<PublishPlan>>>,
}

impl RuntimeConfigPublishRepository for StubPublishRepository {
    fn publish(&self, plan: &PublishPlan) -> Result<PublishResult, RuntimeConfigPublishError> {
        self.published.borrow_mut().push(plan.clone());
        Ok(PublishResult {
            runtime_config_id: plan.runtime_config_id.clone(),
            guild_id: plan.guild_id.clone(),
            version: plan.version,
            published: true,
        })
    }
}

#[test]
fn compile_and_publish_builds_publish_plan() {
    let repository = StubInputRepository {
        next: RuntimeConfigInputs {
            guild_id: "guild-1".to_string(),
            guild_modules: vec![
                GuildModuleRow {
                    guild_id: "guild-1".to_string(),
                    module_id: "server-management-and-automation".to_string(),
                    state: "live".to_string(),
                },
                GuildModuleRow {
                    guild_id: "guild-1".to_string(),
                    module_id: "events".to_string(),
                    state: "draft".to_string(),
                },
            ],
            module_settings: vec![ModuleSettingRow {
                guild_id: "guild-1".to_string(),
                module_id: "server-management-and-automation".to_string(),
                setting_key: "route:MESSAGE_CREATE".to_string(),
                setting_value: "true".to_string(),
            }],
            entitlements: vec![EntitlementRow {
                guild_id: "guild-1".to_string(),
                module_id: "server-management-and-automation".to_string(),
                entitlement_type: "premium".to_string(),
                state: "active".to_string(),
            }],
            current_runtime_config_version: Some(7),
        },
    };
    let published = Rc::new(RefCell::new(Vec::new()));
    let publisher = StubPublishRepository {
        published: published.clone(),
    };
    let service = RuntimeConfigCompilerService::new(repository, publisher.clone());

    let result = service
        .compile_and_publish("guild-1")
        .expect("publish succeeds");
    let published_plans = published.borrow();
    assert_eq!(published_plans.len(), 1);
    assert_eq!(published_plans[0].version, 8);
    assert_eq!(result.version, 8);
    assert!(result.published);
}

#[test]
fn compile_plan_bubbles_missing_input() {
    let repository = StubInputRepository {
        next: RuntimeConfigInputs {
            guild_id: "guild-2".to_string(),
            guild_modules: vec![],
            module_settings: vec![],
            entitlements: vec![],
            current_runtime_config_version: None,
        },
    };
    let publisher = StubPublishRepository {
        published: Rc::new(RefCell::new(Vec::new())),
    };
    let service = RuntimeConfigCompilerService::new(repository, publisher);

    let result = service.compile_and_publish("guild-1");
    assert!(matches!(
        result,
        Err(RuntimeConfigWorkerError::Input(
            RuntimeConfigInputError::NotFound
        ))
    ));
}

#[test]
fn compile_uses_version_one_for_missing_or_invalid_previous_version() {
    let repository = StubInputRepository {
        next: RuntimeConfigInputs {
            guild_id: "guild-1".to_string(),
            guild_modules: vec![],
            module_settings: vec![],
            entitlements: vec![],
            current_runtime_config_version: Some(-5),
        },
    };
    let publisher = StubPublishRepository {
        published: Rc::new(RefCell::new(Vec::new())),
    };
    let service = RuntimeConfigCompilerService::new(repository, publisher);

    let plan = service.plan("guild-1").expect("plan should succeed");
    assert_eq!(plan.version, 1);
}

// Deliberately return what the fixture supplies so the service cannot rely
// on a cooperative repository to enforce the request's tenant.
struct UncheckedInput(RuntimeConfigInputs);

impl RuntimeConfigInputRepository for UncheckedInput {
    fn load_inputs(&self, guild_id: &str) -> Result<RuntimeConfigInputs, RuntimeConfigInputError> {
        assert!(!guild_id.trim().is_empty(), "invalid scope reached storage");
        Ok(self.0.clone())
    }
}

struct RejectSideEffects;

impl RuntimeConfigPublishRepository for RejectSideEffects {
    fn publish(&self, _: &PublishPlan) -> Result<PublishResult, RuntimeConfigPublishError> {
        panic!("invalid inputs reached publication");
    }

    fn publish_invalidation_marker(&self) {
        panic!("invalid inputs reached invalidation");
    }
}

fn fixture_inputs() -> RuntimeConfigInputs {
    RuntimeConfigInputs {
        guild_id: "fixture-a".into(),
        guild_modules: vec![GuildModuleRow {
            guild_id: "fixture-a".into(),
            module_id: "events".into(),
            state: "live".into(),
        }],
        module_settings: vec![ModuleSettingRow {
            guild_id: "fixture-a".into(),
            module_id: "events".into(),
            setting_key: "route:TEST".into(),
            setting_value: "true".into(),
        }],
        entitlements: vec![EntitlementRow {
            guild_id: "fixture-a".into(),
            module_id: "events".into(),
            entitlement_type: "trial".into(),
            state: "active".into(),
        }],
        current_runtime_config_version: Some(4),
    }
}

#[test]
fn blank_requests_fail_before_loading_inputs() {
    let service =
        RuntimeConfigCompilerService::new(UncheckedInput(fixture_inputs()), RejectSideEffects);
    for id in ["", "  ", "\t\n"] {
        assert!(matches!(
            service.compile_and_publish(id),
            Err(RuntimeConfigWorkerError::Input(
                RuntimeConfigInputError::MissingGuildId
            ))
        ));
    }
}

#[test]
fn every_foreign_tenant_input_is_rejected_before_publish_or_invalidation() {
    for field in 0..4 {
        let mut inputs = fixture_inputs();
        let foreign = "fixture-b".to_owned();
        match field {
            0 => inputs.guild_id = foreign,
            1 => inputs.guild_modules[0].guild_id = foreign,
            2 => inputs.module_settings[0].guild_id = foreign,
            _ => inputs.entitlements[0].guild_id = foreign,
        }
        let service = RuntimeConfigCompilerService::new(UncheckedInput(inputs), RejectSideEffects);
        let error = service.compile_and_publish("fixture-a").unwrap_err();
        assert!(matches!(error, RuntimeConfigWorkerError::Input(_)));
        assert!(!error.to_string().contains("fixture-b"));
    }
}

#[test]
fn exhausted_database_version_cannot_wrap_or_reuse_version_one() {
    let mut inputs = fixture_inputs();
    inputs.current_runtime_config_version = Some(i64::MAX);
    let service = RuntimeConfigCompilerService::new(UncheckedInput(inputs), RejectSideEffects);
    assert!(matches!(
        service.compile_and_publish("fixture-a"),
        Err(RuntimeConfigWorkerError::Compile(
            tjarvis_core::RuntimeConfigError::InvalidVersion
        ))
    ));
}

#[test]
fn next_database_version_preserves_documented_start_and_upper_boundary() {
    for (previous, expected) in [
        (None, 1),
        (Some(0), 1),
        (Some(-5), 1),
        (Some(i64::MAX - 1), i64::MAX),
    ] {
        let mut inputs = fixture_inputs();
        inputs.current_runtime_config_version = previous;
        let service = RuntimeConfigCompilerService::new(UncheckedInput(inputs), RejectSideEffects);
        let plan = service.plan("fixture-a").unwrap();
        assert_eq!(plan.version, expected);
        assert_eq!(plan.guild_id, "fixture-a");
        let payload: serde_json::Value = serde_json::from_str(&plan.compiled_config).unwrap();
        assert_eq!(payload["guild_id"], "fixture-a");
        assert_eq!(payload["version"], expected);
    }
}
