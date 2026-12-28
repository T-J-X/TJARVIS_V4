use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use tjarvis_modules::is_launch_module;

fn valid_key(key: &str) -> bool {
    !key.is_empty() && key.trim() == key && !key.chars().any(char::is_control)
}

/// Check opaque guild keys before storage lookup and again on direct compilation.
/// Do not trim a malformed identifier into a different tenant's key.
pub fn is_valid_runtime_guild_id(guild_id: &str) -> bool {
    guild_id != "*" && valid_key(guild_id)
}

#[derive(Default)]
struct IndexedSettings<'a> {
    values: BTreeMap<&'a str, bool>,
    invalid: bool,
}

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
        matches!(self, Self::Lifetime | Self::Trial)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuildFounderAccess {
    pub guild_id: String,
    pub level: FounderAccessLevel,
}

impl GuildFounderAccess {
    pub fn is_lifetime_founder(&self) -> bool {
        is_valid_runtime_guild_id(&self.guild_id)
            && matches!(self.level, FounderAccessLevel::Lifetime)
    }

    pub fn display_label(&self) -> Option<&'static str> {
        if self.is_lifetime_founder() {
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

// Decode the original map entries before a repeated name can overwrite
// an earlier subscription or flag. Each map has its own namespace.
fn unique_compiled_map<'de, D, V>(input: D) -> Result<BTreeMap<String, V>, D::Error>
where
    D: serde::Deserializer<'de>,
    V: Deserialize<'de>,
{
    use serde::de::{Error, MapAccess, Visitor};
    use std::collections::btree_map::Entry;
    use std::marker::PhantomData;

    struct Unique<V>(PhantomData<V>);

    impl<'de, V: Deserialize<'de>> Visitor<'de> for Unique<V> {
        type Value = BTreeMap<String, V>;

        fn expecting(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            out.write_str("a compiled configuration map with unique keys")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut values = BTreeMap::new();
            while let Some(key) = map.next_key::<String>()? {
                let Entry::Vacant(slot) = values.entry(key) else {
                    return Err(M::Error::custom("duplicate compiled configuration key"));
                };
                slot.insert(map.next_value()?);
            }
            Ok(values)
        }
    }

    input.deserialize_map(Unique(PhantomData))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledModuleEntry {
    pub module_id: String,
    pub enabled: bool,
    pub locked_by_entitlement: bool,
    #[serde(deserialize_with = "unique_compiled_map")]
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
    #[serde(deserialize_with = "unique_compiled_map")]
    pub event_routes: BTreeMap<String, Vec<String>>,
    #[serde(deserialize_with = "unique_compiled_map")]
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
        if !is_valid_runtime_guild_id(&input.guild_id) {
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

            let id = module.module_id.as_str();
            // Never infer a grant from a module's presence or pricing.
            let locked_by_entitlement = entitlement_states.get(id) != Some(&true);
            let settings = module_settings_by_module.get(id);
            let deployable = module.state.is_active_for_dispatch()
                && is_launch_module(id)
                && !settings.is_some_and(|settings| settings.invalid);
            let enabled = deployable && !locked_by_entitlement;
            if !deployable {
                disabled_modules.push(module.module_id.clone());
            }
            if locked_by_entitlement {
                entitlement_locked_modules.push(module.module_id.clone());
            }

            let mut module_feature_flags = BTreeMap::new();
            let mut module_routes = Vec::new();

            // Ineligible modules retain diagnostic state only. No consumer
            // should see actionable flags or subscriptions on a locked entry.
            if enabled {
                enabled_modules.push(module.module_id.clone());
                if let Some(settings) = settings {
                    for (&key, &on) in &settings.values {
                        let feature_key = format!("{id}.{key}");
                        module_feature_flags.insert(feature_key.clone(), on);
                        feature_flags.insert(feature_key, on);
                        if let Some(route) = key.strip_prefix("route:").filter(|_| on) {
                            module_routes.push(route.to_owned());
                            event_routes
                                .entry(route.to_owned())
                                .or_default()
                                .push(id.to_owned());
                        }
                    }
                }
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
    ) -> BTreeMap<&str, IndexedSettings<'_>> {
        let mut output: BTreeMap<&str, IndexedSettings<'_>> = BTreeMap::new();
        for setting in settings {
            let key = setting.feature_key.as_str();
            let module = output.entry(&setting.module_id).or_default();
            let route = key.strip_prefix("route:");
            if route.is_some_and(|name| !valid_key(name)) {
                continue;
            }
            if !valid_key(key) {
                module.invalid = true;
                continue;
            }
            // Only route subscriptions have known positive polarity. A
            // malformed flag could be a kill switch, so never coerce it off.
            let on = match setting.feature_value.parse::<bool>() {
                Ok(value) => value,
                Err(_) if route.is_some() => false,
                Err(_) => {
                    module.invalid = true;
                    continue;
                }
            };
            if let Some(previous) = module.values.insert(key, on) {
                module.invalid |= previous != on;
            }
        }
        output
    }

    fn index_entitlements(entitlements: &[EntitlementInput]) -> BTreeMap<&str, bool> {
        let mut output = BTreeMap::new();
        for row in entitlements {
            // This projection has no validity window or subject binding.
            // Multiple rows cannot establish a single resolved module grant.
            output
                .entry(row.module_id.as_str())
                .and_modify(|allowed| *allowed = false)
                .or_insert_with(|| {
                    valid_key(&row.entitlement_type)
                        && EntitlementState::from(row.state.as_str()).allows_module_access()
                });
        }
        output
    }
}
