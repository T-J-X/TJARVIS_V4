use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntitlementState {
    Active,
    Trial,
    Expired,
    Revoked,
    Unknown(String),
}

impl From<&str> for EntitlementState {
    fn from(value: &str) -> Self {
        match value.to_ascii_lowercase().as_str() {
            "active" => Self::Active,
            "trial" => Self::Trial,
            "expired" => Self::Expired,
            "revoked" => Self::Revoked,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl EntitlementState {
    pub fn allows_module_access(&self) -> bool {
        matches!(self, Self::Active | Self::Trial)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntitlementDescriptor {
    pub module_id: String,
    pub entitlement_type: String,
    pub state: EntitlementState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleSettingInput {
    pub module_id: String,
    pub feature_key: String,
    pub feature_value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntitlementInput {
    pub module_id: String,
    pub entitlement_type: String,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FounderAccessLevel {
    Lifetime,
    Trial,
    None,
    Unknown(String),
}

impl FounderAccessLevel {
    pub fn is_active(&self) -> bool {
        !matches!(self, Self::None)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildFounderAccess {
    pub guild_id: String,
    pub level: FounderAccessLevel,
}

impl GuildFounderAccess {
    pub fn is_lifetime_founder(&self) -> bool {
        matches!(self.level, FounderAccessLevel::Lifetime)
    }

    pub fn display_label(&self) -> Option<&'static str> {
        if matches!(self.level, FounderAccessLevel::Lifetime) {
            Some("◆ Founder · Lifetime")
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildModuleInput {
    pub guild_id: String,
    pub module_id: String,
    pub state: ModuleDeploymentState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModuleDeploymentState {
    Live,
    Draft,
    Disabled,
    Unknown(String),
}

impl From<&str> for ModuleDeploymentState {
    fn from(value: &str) -> Self {
        match value.to_ascii_lowercase().as_str() {
            "live" => Self::Live,
            "draft" => Self::Draft,
            "disabled" => Self::Disabled,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl ModuleDeploymentState {
    pub fn is_active_for_dispatch(&self) -> bool {
        matches!(self, Self::Live)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawCompilerInput {
    pub guild_id: String,
    pub version: u64,
    pub guild_modules: Vec<GuildModuleInput>,
    pub module_settings: Vec<ModuleSettingInput>,
    pub entitlements: Vec<EntitlementInput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledModuleEntry {
    pub module_id: String,
    pub enabled: bool,
    pub locked_by_entitlement: bool,
    pub feature_flags: BTreeMap<String, bool>,
    pub event_routes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledRuntimeConfig {
    pub guild_id: String,
    pub version: u64,
    pub compiled_modules: Vec<CompiledModuleEntry>,
    pub enabled_modules: Vec<String>,
    pub disabled_modules: Vec<String>,
    pub entitlement_locked_modules: Vec<String>,
    pub event_routes: BTreeMap<String, Vec<String>>,
    pub feature_flags: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleSummary {
    pub guild_id: String,
    pub version: u64,
    pub enabled_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeConfigError {
    MissingGuildId,
    GuildMismatch,
    DuplicateModule(String),
    InvalidVersion,
}

pub struct RuntimeConfigCompiler;

impl RuntimeConfigCompiler {
    pub fn compile(
        &self,
        input: RawCompilerInput,
    ) -> Result<CompiledRuntimeConfig, RuntimeConfigError> {
        if input.guild_id.trim().is_empty() {
            return Err(RuntimeConfigError::MissingGuildId);
        }
        if input.version == 0 {
            return Err(RuntimeConfigError::InvalidVersion);
        }

        if input
            .guild_modules
            .iter()
            .any(|row| row.guild_id != input.guild_id)
        {
            return Err(RuntimeConfigError::GuildMismatch);
        }

        let mut seen_modules = BTreeSet::new();
        let mut modules = input.guild_modules.clone();
        modules.sort_by(|left, right| left.module_id.cmp(&right.module_id));

        let module_settings_by_module = Self::index_module_settings(&input.module_settings);
        let entitlement_states = Self::index_entitlements(&input.entitlements);

        let mut compiled_modules = Vec::new();
        let mut enabled_modules = Vec::new();
        let mut disabled_modules = Vec::new();
        let mut entitlement_locked_modules = Vec::new();
        let mut event_routes = BTreeMap::<String, Vec<String>>::new();
        let mut feature_flags = BTreeMap::new();

        for module in modules {
            if !seen_modules.insert(module.module_id.clone()) {
                return Err(RuntimeConfigError::DuplicateModule(module.module_id));
            }

            let settings = module_settings_by_module
                .get(&module.module_id)
                .cloned()
                .unwrap_or_default();

            let module_entitlement_active = entitlement_states
                .get(&module.module_id)
                .copied()
                .unwrap_or(true);
            let locked_by_entitlement = !module_entitlement_active;

            let mut enabled = module.state.is_active_for_dispatch() && !locked_by_entitlement;
            if !module.state.is_active_for_dispatch() {
                disabled_modules.push(module.module_id.clone());
                enabled = false;
            }
            if locked_by_entitlement {
                entitlement_locked_modules.push(module.module_id.clone());
            }

            let mut module_feature_flags = BTreeMap::new();
            let mut module_routes = Vec::new();

            for setting in settings {
                let parsed = setting.feature_value.parse::<bool>().unwrap_or(false);
                let feature_key = format!("{}.{}", module.module_id, setting.feature_key);
                module_feature_flags.insert(feature_key.clone(), parsed);
                feature_flags.insert(feature_key, parsed);

                if let Some(route_name) = setting.feature_key.strip_prefix("route:") {
                    if parsed {
                        module_routes.push(route_name.to_string());
                    }
                }
            }

            module_routes.sort_unstable();
            module_routes.dedup();

            for route_name in &module_routes {
                let entry = event_routes.entry(route_name.clone()).or_default();
                if enabled {
                    entry.push(module.module_id.clone());
                }
            }

            if enabled {
                enabled_modules.push(module.module_id.clone());
            }

            compiled_modules.push(CompiledModuleEntry {
                module_id: module.module_id,
                enabled,
                locked_by_entitlement,
                feature_flags: module_feature_flags,
                event_routes: module_routes,
            });
        }

        for routes in event_routes.values_mut() {
            routes.sort_unstable();
            routes.dedup();
        }

        enabled_modules.sort_unstable();
        disabled_modules.sort_unstable();
        entitlement_locked_modules.sort_unstable();

        Ok(CompiledRuntimeConfig {
            guild_id: input.guild_id,
            version: input.version,
            compiled_modules,
            enabled_modules,
            disabled_modules,
            entitlement_locked_modules,
            event_routes,
            feature_flags,
        })
    }

    pub fn summarize(compiled: &CompiledRuntimeConfig) -> ModuleSummary {
        ModuleSummary {
            guild_id: compiled.guild_id.clone(),
            version: compiled.version,
            enabled_count: compiled.enabled_modules.len(),
        }
    }

    fn index_module_settings(
        settings: &[ModuleSettingInput],
    ) -> BTreeMap<String, Vec<ModuleSettingInput>> {
        let mut output: BTreeMap<String, Vec<ModuleSettingInput>> = BTreeMap::new();
        for setting in settings {
            output
                .entry(setting.module_id.clone())
                .or_default()
                .push(setting.clone());
        }

        for module_settings in output.values_mut() {
            module_settings.sort_by(|left, right| left.feature_key.cmp(&right.feature_key));
        }

        output
    }

    fn index_entitlements(entitlements: &[EntitlementInput]) -> BTreeMap<String, bool> {
        let mut output = BTreeMap::new();
        for entitlement in entitlements {
            let active = EntitlementState::from(entitlement.state.as_str()).allows_module_access();
            output.insert(entitlement.module_id.clone(), active);
        }
        output
    }
}
