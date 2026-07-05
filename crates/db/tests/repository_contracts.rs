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

impl GuildRepository for ContractRepo {
    fn get_guild(&self, guild_id: &str) -> Result<GuildRow, RepositoryError> {
        if guild_id.is_empty() {
            Err(RepositoryError::MissingGuildId)
        } else {
            Err(RepositoryError::NotFound { resource: "guild" })
        }
    }

    fn list_guilds(&self) -> Result<Vec<GuildRow>, RepositoryError> {
        Err(RepositoryError::DbUnavailable)
    }
}

impl ModuleRepository for ContractRepo {
    fn get_guild_modules(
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

    fn get_module_settings(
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

    fn get_module_state(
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

    fn set_module_state(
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

impl RuntimeConfigRepository for ContractRepo {
    fn get_runtime_inputs(&self, guild_id: &str) -> Result<RuntimeConfigInputs, RepositoryError> {
        if guild_id.is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        Err(RepositoryError::NotFound {
            resource: "runtime inputs",
        })
    }

    fn get_runtime_config(&self, guild_id: &str) -> Result<RuntimeConfigRow, RepositoryError> {
        if guild_id.is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        Err(RepositoryError::NotFound {
            resource: "runtime config",
        })
    }

    fn save_runtime_config(
        &self,
        plan: &RuntimeConfigVersionRow,
    ) -> Result<RuntimeConfigVersionRow, RepositoryError> {
        if plan.guild_id.is_empty() {
            return Err(RepositoryError::MissingGuildId);
        }
        Err(RepositoryError::Internal)
    }

    fn get_runtime_config_by_id(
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

impl EntitlementRepository for ContractRepo {
    fn get_entitlements(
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

impl AuditLogRepository for ContractRepo {
    fn append_audit_log(&self, entry: &NewAuditLogRow) -> Result<AuditLogRow, RepositoryError> {
        if entry.guild_id.is_empty() || entry.action.is_empty() {
            Err(RepositoryError::InvalidInput { field: "audit_log" })
        } else {
            Err(RepositoryError::Internal)
        }
    }

    fn list_audit_log(&self, guild_id: &str) -> Result<Vec<AuditLogRow>, RepositoryError> {
        if guild_id.is_empty() {
            Err(RepositoryError::MissingGuildId)
        } else {
            Err(RepositoryError::DbUnavailable)
        }
    }
}

impl SetupRepository for ContractRepo {
    fn get_setup_state(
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

    fn set_setup_state(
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

    fn get_setup_readiness(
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

#[test]
fn connection_modules_compile() {
    let config = DbConfig::from_url("postgres://user:pass@127.0.0.1:5432/db");

    let _ = connect;
    let _ = wait_connection;
    assert_eq!(config.redacted_url(), "postgres://***@127.0.0.1:5432/db");
}
