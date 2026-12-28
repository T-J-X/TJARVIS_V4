use crate::gateway::capability::Capability;
use crate::gateway::event::{
    valid_key, NormalizedGatewayEvent, NormalizedGatewayEventType as Kind,
};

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

/// Check tenant consistency before consulting a module. The caller must still
/// select a subscribed, enabled handler and supply this guild's capabilities.
pub fn dispatch_with_noop(
    dispatcher: &dyn Dispatcher,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
) -> DispatchResult {
    dispatch_if_subscribed(dispatcher, event, context, |_| true)
}

/// Evaluate the caller's subscription only for a dispatch frame with a
/// consistent tenant and no conflicting shard or sequence observations.
/// A rejected subscription must not invoke module capability checks.
pub fn dispatch_if_subscribed(
    dispatcher: &dyn Dispatcher,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
    subscribed: impl FnOnce(&dyn Dispatcher) -> bool,
) -> DispatchResult {
    if event.source_op != 0 || event.event_type == Kind::Ready {
        return DispatchResult::Ignored;
    }
    if !context
        .guild_id
        .as_deref()
        .is_some_and(|guild| event.matches_guild(guild))
    {
        return DispatchResult::Error("invalid guild event scope".into());
    }

    // An omitted observation doesn't establish a source. Compare only the
    // values reported by both sides, without defaulting absence to zero.
    if event
        .source_shard
        .zip(context.shard_id)
        .is_some_and(|(source, supplied)| source != supplied)
        || event
            .sequence
            .zip(context.event_sequence)
            .is_some_and(|(source, supplied)| source != supplied)
    {
        return DispatchResult::Error("conflicting gateway metadata".into());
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
