use tjarvis_core::{
    is_valid_runtime_guild_id, GuildModuleInput, ModuleDeploymentState, ModuleSettingInput,
    RawCompilerInput, RuntimeConfigCompiler, RuntimeConfigError,
};
use tjarvis_db::runtime_config::{
    PublishPlan, PublishResult, RuntimeConfigInputError, RuntimeConfigInputRepository,
    RuntimeConfigPublishError, RuntimeConfigPublishRepository,
};

#[derive(Debug)]
pub enum RuntimeConfigWorkerError {
    Input(RuntimeConfigInputError),
    Compile(RuntimeConfigError),
    Publish(RuntimeConfigPublishError),
}

impl From<RuntimeConfigInputError> for RuntimeConfigWorkerError {
    fn from(value: RuntimeConfigInputError) -> Self {
        Self::Input(value)
    }
}

impl From<RuntimeConfigError> for RuntimeConfigWorkerError {
    fn from(value: RuntimeConfigError) -> Self {
        Self::Compile(value)
    }
}

impl From<RuntimeConfigPublishError> for RuntimeConfigWorkerError {
    fn from(value: RuntimeConfigPublishError) -> Self {
        Self::Publish(value)
    }
}

impl std::fmt::Display for RuntimeConfigWorkerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Input(err) => write!(f, "input error: {err}"),
            Self::Compile(err) => write!(f, "compile error: {err:?}"),
            Self::Publish(err) => write!(f, "publish error: {err:?}"),
        }
    }
}

impl std::error::Error for RuntimeConfigWorkerError {}

pub struct RuntimeConfigCompilerService<I, P> {
    input_repo: I,
    publish_repo: P,
    compiler: RuntimeConfigCompiler,
}

impl<I, P> RuntimeConfigCompilerService<I, P>
where
    I: RuntimeConfigInputRepository,
    P: RuntimeConfigPublishRepository,
{
    pub fn new(input_repo: I, publish_repo: P) -> Self {
        Self {
            input_repo,
            publish_repo,
            compiler: RuntimeConfigCompiler,
        }
    }

    pub fn plan(&self, guild_id: &str) -> Result<PublishPlan, RuntimeConfigWorkerError> {
        if !is_valid_runtime_guild_id(guild_id) {
            return Err(RuntimeConfigInputError::MissingGuildId.into());
        }
        let inputs = self.input_repo.load_inputs(guild_id)?;
        // The compiler indexes settings and entitlements by module alone.
        // Verify their tenant while these rows still carry the guild key.
        if inputs.guild_id != guild_id
            || inputs
                .guild_modules
                .iter()
                .any(|row| row.guild_id != guild_id)
            || inputs
                .module_settings
                .iter()
                .any(|row| row.guild_id != guild_id)
            || inputs
                .entitlements
                .iter()
                .any(|row| row.guild_id != guild_id)
        {
            return Err(RuntimeConfigInputError::Internal(
                "inconsistent runtime input scope".into(),
            )
            .into());
        }

        let compiler_input = to_raw_input(inputs)?;
        let compiled = self.compiler.compile(compiler_input)?;

        let version =
            i64::try_from(compiled.version).map_err(|_| RuntimeConfigError::InvalidVersion)?;
        let serialized = serde_json::to_string_pretty(&compiled).map_err(|err| {
            RuntimeConfigWorkerError::Publish(RuntimeConfigPublishError::Internal(err.to_string()))
        })?;

        Ok(PublishPlan {
            guild_id: compiled.guild_id,
            runtime_config_id: format!("runtime-config-{version}"),
            version,
            module_count: compiled.compiled_modules.len(),
            compiled_config: serialized,
        })
    }

    pub fn compile_and_publish(
        &self,
        guild_id: &str,
    ) -> Result<PublishResult, RuntimeConfigWorkerError> {
        let plan = self.plan(guild_id)?;
        let result = self.publish_repo.publish(&plan)?;

        // Configuration IDs and version numbers alone do not identify a guild.
        if result.guild_id != plan.guild_id
            || result.runtime_config_id != plan.runtime_config_id
            || result.version != plan.version
        {
            return Err(RuntimeConfigPublishError::Internal(
                "inconsistent runtime publication result".into(),
            )
            .into());
        }

        if result.published {
            self.publish_repo.publish_invalidation_marker();
        }
        Ok(result)
    }
}

fn to_raw_input(
    inputs: tjarvis_db::runtime_config::RuntimeConfigInputs,
) -> Result<RawCompilerInput, RuntimeConfigWorkerError> {
    if !is_valid_runtime_guild_id(&inputs.guild_id) {
        return Err(RuntimeConfigWorkerError::Input(
            RuntimeConfigInputError::MissingGuildId,
        ));
    }

    let mut guild_modules: Vec<GuildModuleInput> = Vec::with_capacity(inputs.guild_modules.len());
    for module in inputs.guild_modules {
        guild_modules.push(GuildModuleInput {
            guild_id: module.guild_id,
            module_id: module.module_id,
            state: ModuleDeploymentState::from(module.state.as_str()),
        });
    }

    let mut module_settings = Vec::with_capacity(inputs.module_settings.len());
    for setting in inputs.module_settings {
        module_settings.push(ModuleSettingInput {
            module_id: setting.module_id,
            feature_key: setting.setting_key,
            feature_value: setting.setting_value,
        });
    }

    let entitlements = inputs
        .entitlements
        .into_iter()
        .map(|row| tjarvis_core::EntitlementInput {
            module_id: row.module_id,
            entitlement_type: row.entitlement_type,
            state: row.state,
        })
        .collect();

    let version = inputs
        .current_runtime_config_version
        .unwrap_or(0)
        .max(0)
        .checked_add(1)
        .ok_or(RuntimeConfigError::InvalidVersion)?;
    let version = u64::try_from(version).map_err(|_| RuntimeConfigError::InvalidVersion)?;

    Ok(RawCompilerInput {
        guild_id: inputs.guild_id,
        version,
        guild_modules,
        module_settings,
        entitlements,
    })
}
