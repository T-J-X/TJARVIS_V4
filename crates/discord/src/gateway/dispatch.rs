use crate::gateway::capability::Capability;
use crate::gateway::event::{NormalizedGatewayEvent, NormalizedGatewayEventType as Kind};

#[derive(Debug)]
pub struct DispatchContext {
    pub shard_id: Option<u32>,
    pub event_sequence: Option<u64>,
    pub guild_id: Option<String>,
    pub capabilities: Vec<Capability>,
}

#[derive(Debug)]
pub enum DispatchResult {
    Dispatched,
    Ignored,
    BlockedByCapability,
    Error(String),
}

pub trait Dispatcher {
    fn module_id(&self) -> &'static str;
    fn required_capabilities(&self) -> &[Capability];
    fn dispatch(&self, event: &NormalizedGatewayEvent, context: &DispatchContext)
        -> DispatchResult;
}

pub struct NoopDispatcher;

impl Dispatcher for NoopDispatcher {
    fn module_id(&self) -> &'static str {
        "noop"
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[]
    }

    fn dispatch(
        &self,
        _event: &NormalizedGatewayEvent,
        _context: &DispatchContext,
    ) -> DispatchResult {
        DispatchResult::Ignored
    }
}

fn valid_key(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}

fn has_matching_guild(event: &NormalizedGatewayEvent, context: &DispatchContext) -> bool {
    let Some(guild) = event.guild_id.as_deref() else {
        return false;
    };
    if !valid_key(guild) || context.guild_id.as_deref() != Some(guild) {
        return false;
    }

    // A normalized event can also be constructed directly. Recheck the payload
    // without treating a channel, message or role ID as a tenant identifier.
    let guild_id = event.payload.get("guild_id");
    match &event.event_type {
        Kind::GuildCreate | Kind::GuildUpdate | Kind::GuildDelete => {
            let id = event.payload.get("id");
            (id.is_some() || guild_id.is_some())
                && [id, guild_id]
                    .into_iter()
                    .flatten()
                    .all(|value| value.as_str() == Some(guild))
        }
        Kind::Unknown(name)
            if name == "none" || !valid_key(name) || Kind::known(name).is_some() =>
        {
            false
        }
        _ => guild_id.and_then(serde_json::Value::as_str) == Some(guild),
    }
}

/// Check tenant consistency before consulting a module. The caller must still
/// select a subscribed, enabled handler and supply this guild's capabilities.
pub fn dispatch_with_noop(
    dispatcher: &dyn Dispatcher,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
) -> DispatchResult {
    dispatch_if_subscribed(dispatcher, event, context, |_| true)
}

/// Evaluate the caller's subscription check only after validating the frame's
/// tenant. A rejected subscription must not invoke module capability checks.
pub fn dispatch_if_subscribed(
    dispatcher: &dyn Dispatcher,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
    subscribed: impl FnOnce(&dyn Dispatcher) -> bool,
) -> DispatchResult {
    if event.event_type == Kind::Ready {
        return DispatchResult::Ignored;
    }
    if !has_matching_guild(event, context) {
        return DispatchResult::Error("invalid guild event scope".into());
    }

    if !subscribed(dispatcher) {
        return DispatchResult::Ignored;
    }

    let required = dispatcher.required_capabilities();
    let can_dispatch = required.iter().all(|capability| {
        !matches!(capability, Capability::Custom(key) if !valid_key(key))
            && context.capabilities.contains(capability)
    });

    if !can_dispatch {
        return DispatchResult::BlockedByCapability;
    }

    dispatcher.dispatch(event, context)
}
