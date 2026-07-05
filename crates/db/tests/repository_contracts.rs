use async_trait::async_trait;
use std::env;

use tjarvis_db::{
    connect, wait_connection, AuditLogRepository, DbConfig, DbConfigError, EntitlementRepository,
    GuildRepository, ModuleRepository, NewAuditLogRow, RepositoryError, RuntimeConfigRepository,
    SetupRepository,
};
use tjarvis_db::{
    AuditLogRow, GuildRow, ModuleRow, RuntimeConfigInputs, RuntimeConfigRow,
    RuntimeConfigVersionRow,
};

#[derive(Clone, Default)]
struct ContractRepo;

#[async_trait]
impl GuildRepository for ContractRepo {
    async fn get_guild(&self, guild_id: &str) -> Result<GuildRow, RepositoryError> {
        if guild_id.is_empty() {
            Err(RepositoryError::MissingGuildId)
        } else {
            Err(RepositoryError::NotFound { resource: "guild" })
        }
    }

    async fn list_guilds(&self) -> Result<Vec<GuildRow>, RepositoryError> {
        Err(RepositoryError::DbUnavailable)
    }
}

#[async_trait]
impl ModuleRepository for ContractRepo {
    async fn get_guild_modules(
        &self,
        guild_id: &str,
    ) -> Result<Vec<tjarvis_db::GuildModuleRow>, RepositoryError> {
        if guild_id.is_empty() {
            Err(RepositoryError::MissingGuildId)
        } else {
            Err(RepositoryError::NotFound {
                resource: "module set",
            })
        }
    }

    async fn get_module_settings(
        &self,
        guild_id: &str,
    ) -> Result<Vec<tjarvis_db::ModuleSettingRow>, RepositoryError> {
        if guild_id.is_empty() {
            Err(RepositoryError::MissingGuildId)
        } else {
            Err(RepositoryError::NotFound {
                resource: "module settings",
            })
        }
    }

    async fn get_module_state(
        &self,
        guild_id: &str,
        module_id: &str,
    ) -> Result<ModuleRow, RepositoryError> {
        if guild_id.is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        if module_id.is_empty() {
            return Err(RepositoryError::MissingModuleId);
        }
        Err(RepositoryError::NotFound {
            resource: "module state",
        })
    }

    async fn set_module_state(
        &self,
        guild_id: &str,
        module_id: &str,
        state: &str,
    ) -> Result<ModuleRow, RepositoryError> {
        if guild_id.is_empty() || module_id.is_empty() || state.is_empty() {
            return Err(RepositoryError::InvalidInput {
                field: "module_state",
            });
        }
        Err(RepositoryError::ConstraintViolation)
    }
}

#[async_trait]
impl RuntimeConfigRepository for ContractRepo {
    async fn get_runtime_inputs(
        &self,
        guild_id: &str,
    ) -> Result<RuntimeConfigInputs, RepositoryError> {
        if guild_id.is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        Err(RepositoryError::NotFound {
            resource: "runtime inputs",
        })
    }

    async fn get_runtime_config(
        &self,
        guild_id: &str,
    ) -> Result<RuntimeConfigRow, RepositoryError> {
        if guild_id.is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        Err(RepositoryError::NotFound {
            resource: "runtime config",
        })
    }

    async fn save_runtime_config(
        &self,
        plan: &RuntimeConfigVersionRow,
    ) -> Result<RuntimeConfigVersionRow, RepositoryError> {
        if plan.guild_id.is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        Err(RepositoryError::Internal)
    }

    async fn get_runtime_config_by_id(
        &self,
        runtime_config_id: &str,
    ) -> Result<RuntimeConfigRow, RepositoryError> {
        if runtime_config_id.is_empty() {
            return Err(RepositoryError::InvalidInput {
                field: "runtime_config_id",
            });
        }
        Err(RepositoryError::NotFound {
            resource: "runtime config version",
        })
    }
}

#[async_trait]
impl EntitlementRepository for ContractRepo {
    async fn get_entitlements(
        &self,
        guild_id: &str,
    ) -> Result<Vec<tjarvis_db::EntitlementRow>, RepositoryError> {
        if guild_id.is_empty() {
            Err(RepositoryError::MissingGuildId)
        } else {
            Err(RepositoryError::NotFound {
                resource: "entitlements",
            })
        }
    }
}

#[async_trait]
impl AuditLogRepository for ContractRepo {
    async fn append_audit_log(
        &self,
        entry: &NewAuditLogRow,
    ) -> Result<AuditLogRow, RepositoryError> {
        if entry.guild_id.is_empty() || entry.action.is_empty() {
            Err(RepositoryError::InvalidInput { field: "audit_log" })
        } else {
            Err(RepositoryError::Internal)
        }
    }

    async fn list_audit_log(&self, guild_id: &str) -> Result<Vec<AuditLogRow>, RepositoryError> {
        if guild_id.is_empty() {
            Err(RepositoryError::MissingGuildId)
        } else {
            Err(RepositoryError::DbUnavailable)
        }
    }
}

#[async_trait]
impl SetupRepository for ContractRepo {
    async fn get_setup_state(
        &self,
        guild_id: &str,
    ) -> Result<tjarvis_db::SetupStateRow, RepositoryError> {
        if guild_id.is_empty() {
            Err(RepositoryError::MissingGuildId)
        } else {
            Err(RepositoryError::NotFound {
                resource: "setup state",
            })
        }
    }

    async fn set_setup_state(
        &self,
        state: &tjarvis_db::SetupStateRow,
    ) -> Result<tjarvis_db::SetupStateRow, RepositoryError> {
        if state.guild_id.is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        if state.state.is_empty() {
            return Err(RepositoryError::InvalidInput {
                field: "setup_state",
            });
        }
        Err(RepositoryError::DbUnavailable)
    }

    async fn get_setup_readiness(
        &self,
        guild_id: &str,
    ) -> Result<tjarvis_db::SetupReadiness, RepositoryError> {
        if guild_id.is_empty() {
            Err(RepositoryError::MissingGuildId)
        } else {
            Err(RepositoryError::NotFound {
                resource: "setup readiness",
            })
        }
    }
}

fn assert_all_repository_traits<T>(repo: &T)
where
    T: GuildRepository
        + ModuleRepository
        + RuntimeConfigRepository
        + EntitlementRepository
        + AuditLogRepository
        + SetupRepository,
{
    let _ = repo;
}

#[test]
fn config_from_env_requires_database_url() {
    env::remove_var("DATABASE_URL");
    assert!(matches!(
        DbConfig::from_env(),
        Err(DbConfigError::MissingDatabaseUrl)
    ));
}

#[test]
fn config_redacts_database_url_in_debug_output() {
    let config = DbConfig::from_url("postgres://app_user:secret@127.0.0.1:5432/tjarvis");

    let debug_text = format!("{:?}", config);
    assert!(debug_text.contains("***@127.0.0.1:5432/tjarvis"));
    assert!(!debug_text.contains("secret"));
    assert!(!debug_text.contains("app_user:secret"));
}

#[test]
fn repository_traits_are_implemented_for_contract_repo() {
    let repo = ContractRepo;
    assert_all_repository_traits(&repo);
}

#[tokio::test]
async fn repository_traits_are_async_for_contract_repo() {
    let repo = ContractRepo;

    assert!(matches!(
        repo.get_guild("x").await,
        Err(RepositoryError::NotFound { .. })
    ));
    assert!(matches!(
        repo.get_guild("").await,
        Err(RepositoryError::MissingGuildId)
    ));
    assert!(matches!(
        repo.list_guilds().await,
        Err(RepositoryError::DbUnavailable)
    ));
    assert!(matches!(
        repo.get_guild_modules("x").await,
        Err(RepositoryError::NotFound { .. })
    ));
    assert!(matches!(
        repo.get_module_settings("x").await,
        Err(RepositoryError::NotFound { .. })
    ));
    assert!(matches!(
        repo.get_module_state("guild", "module").await,
        Err(RepositoryError::NotFound { .. })
    ));
    assert!(matches!(
        repo.set_module_state("g", "m", "s").await,
        Err(RepositoryError::ConstraintViolation)
    ));
    assert!(matches!(
        repo.get_runtime_inputs("x").await,
        Err(RepositoryError::NotFound { .. })
    ));
    assert!(matches!(
        repo.get_runtime_config("x").await,
        Err(RepositoryError::NotFound { .. })
    ));
    assert!(matches!(
        repo.save_runtime_config(&RuntimeConfigVersionRow {
            runtime_config_id: String::new(),
            guild_id: "guild".to_string(),
            version: 1,
            compiled_config: "{}".to_string(),
            config_hash: String::new(),
            active: false,
        })
        .await,
        Err(RepositoryError::Internal)
    ));
    assert!(matches!(
        repo.get_runtime_config_by_id("x").await,
        Err(RepositoryError::NotFound { .. })
    ));
    assert!(matches!(
        repo.get_entitlements("x").await,
        Err(RepositoryError::NotFound { .. })
    ));
    assert!(matches!(
        repo.append_audit_log(&NewAuditLogRow {
            guild_id: "guild".to_string(),
            actor_user_id: "actor".to_string(),
            action: "act".to_string(),
            target: None,
            details: Some("{}".to_string()),
        })
        .await,
        Err(RepositoryError::Internal)
    ));
    assert!(matches!(
        repo.list_audit_log("x").await,
        Err(RepositoryError::DbUnavailable)
    ));
    assert!(matches!(
        repo.get_setup_state("x").await,
        Err(RepositoryError::NotFound { .. })
    ));
    assert!(matches!(
        repo.set_setup_state(&tjarvis_db::SetupStateRow {
            guild_id: "g".to_string(),
            first_run: false,
            state: "ready".to_string(),
            last_ready_step: None,
            observed_at: Some("now".to_string()),
        })
        .await,
        Err(RepositoryError::DbUnavailable)
    ));
    assert!(matches!(
        repo.get_setup_readiness("x").await,
        Err(RepositoryError::NotFound { .. })
    ));
}

#[test]
fn connection_modules_compile() {
    let config = DbConfig::from_url("postgres://user:pass@127.0.0.1:5432/db");

    let _ = connect;
    let _ = wait_connection;
    assert_eq!(config.redacted_url(), "postgres://***@127.0.0.1:5432/db");
}
