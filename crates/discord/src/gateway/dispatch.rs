use crate::gateway::capability::Capability;
use crate::gateway::event::NormalizedGatewayEvent;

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

pub fn dispatch_with_noop(
    dispatcher: &dyn Dispatcher,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
) -> DispatchResult {
    let required = dispatcher.required_capabilities();
    let can_dispatch = required
        .iter()
        .all(|capability| context.capabilities.contains(capability));

    if !can_dispatch {
        return DispatchResult::BlockedByCapability;
    }

    dispatcher.dispatch(event, context)
}
