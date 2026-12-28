use tjarvis_core::CompiledRuntimeConfig;
use tjarvis_discord::gateway::{
    dispatch::dispatch_if_subscribed, DispatchContext, DispatchResult, Dispatcher,
    NormalizedGatewayEvent,
};
use tjarvis_modules::{module_definition, LaunchStatus};

// Exact Discord dispatch names represented in the current module manifests.
// Internal timers and names without a confirmed wire mapping stay out.
fn supported_wire_event(name: &str) -> bool {
    matches!(
        name,
        "GUILD_MEMBER_ADD"
            | "GUILD_MEMBER_REMOVE"
            | "GUILD_MEMBER_UPDATE"
            | "GUILD_UPDATE"
            | "GUILD_SCHEDULED_EVENT_CREATE"
            | "GUILD_SCHEDULED_EVENT_UPDATE"
            | "INTERACTION_CREATE"
            | "MESSAGE_CREATE"
            | "MESSAGE_DELETE"
            | "MESSAGE_REACTION_ADD"
            | "MESSAGE_UPDATE"
            | "THREAD_CREATE"
            | "THREAD_DELETE"
            | "THREAD_UPDATE"
            | "VOICE_STATE_UPDATE"
    )
}

fn contains_once(values: &[String], key: &str) -> bool {
    values.iter().filter(|value| *value == key).take(2).count() == 1
}

fn subscribed(config: &CompiledRuntimeConfig, id: &str, wire: &str) -> bool {
    let Some(receivers) = config.event_routes.get(wire) else {
        return false;
    };
    if !contains_once(receivers, id) {
        return false;
    }
    let Some(module) = module_definition(id) else {
        return false;
    };
    // Only the registry uses lowercase labels. Never case-fold a wire name,
    // runtime subscription or module ID into a different routing key.
    if module.launch_status != LaunchStatus::Launch
        || !module
            .events_consumed
            .iter()
            .any(|name| name.eq_ignore_ascii_case(wire))
    {
        return false;
    }

    // A deserialized plan carries both per-module and aggregate views. All
    // authorization signals for this subscription must agree.
    let mut entries = config.compiled_modules.iter().filter(|m| m.module_id == id);
    let Some(entry) = entries.next() else {
        return false;
    };
    if entries.next().is_some()
        || !entry.enabled
        || entry.locked_by_entitlement
        || !contains_once(&config.enabled_modules, id)
        || config.disabled_modules.iter().any(|m| m == id)
        || config.entitlement_locked_modules.iter().any(|m| m == id)
        || !contains_once(&entry.event_routes, wire)
    {
        return false;
    }
    let key = format!("{id}.route:{wire}");
    entry.feature_flags.get(&key) == Some(&true) && config.feature_flags.get(&key) == Some(&true)
}

/// Route one handler using a trusted current worker plan and the guild's
/// resolved capabilities. No lookup, publication or session startup occurs.
pub fn dispatch_compiled(
    config: &CompiledRuntimeConfig,
    dispatcher: &dyn Dispatcher,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
) -> DispatchResult {
    let wire = event.event_type.as_str();
    if event.source_op != 0 || !supported_wire_event(wire) {
        return DispatchResult::Ignored;
    }
    // The shared JSON type also represents values beyond the worker's
    // signed database version. Those values cannot identify a worker plan.
    if config.version == 0
        || i64::try_from(config.version).is_err()
        || event.guild_id.as_deref() != Some(&config.guild_id)
    {
        return DispatchResult::Error("invalid runtime configuration scope".into());
    }
    dispatch_if_subscribed(dispatcher, event, context, |handler| {
        subscribed(config, handler.module_id(), wire)
    })
}
