use std::cell::RefCell;
use std::rc::Rc;

#[path = "../src/runtime_config_compiler.rs"]
mod runtime_config_compiler;

use runtime_config_compiler::{RuntimeConfigCompilerService, RuntimeConfigWorkerError};
use tjarvis_db::runtime_config::{
    EntitlementRow, GuildModuleRow, ModuleSettingRow, PublishPlan, PublishResult,
    RuntimeConfigInputError, RuntimeConfigInputRepository, RuntimeConfigInputs,
    RuntimeConfigPublishError, RuntimeConfigPublishRepository,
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
