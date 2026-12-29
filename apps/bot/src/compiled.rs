//! Checks shared by compiled bot reads and the gateway. This establishes
//! module activation only. Caller-specific authorization remains mandatory.
use tjarvis_core::{CompiledModuleEntry, CompiledRuntimeConfig};
use tjarvis_modules::{module_definition, LaunchStatus, ModuleDefinition};

pub(crate) fn contains_once(values: &[String], key: &str) -> bool {
    values.iter().filter(|value| *value == key).take(2).count() == 1
}

pub(crate) fn active_entry<'a>(
    config: &'a CompiledRuntimeConfig,
    id: &str,
) -> Option<(&'static ModuleDefinition, &'a CompiledModuleEntry)> {
    let module = module_definition(id)?;
    let mut entries = config.compiled_modules.iter().filter(|m| m.module_id == id);
    let entry = entries.next()?;
    if module.launch_status != LaunchStatus::Launch
        || entries.next().is_some()
        || !entry.enabled
        || entry.locked_by_entitlement
        || !contains_once(&config.enabled_modules, id)
        || config.disabled_modules.iter().any(|m| m == id)
        || config.entitlement_locked_modules.iter().any(|m| m == id)
    {
        return None;
    }
    Some((module, entry))
}
