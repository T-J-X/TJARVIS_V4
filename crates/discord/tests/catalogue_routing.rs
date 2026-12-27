use std::cell::Cell;

use tjarvis_discord::gateway::{
    dispatch_with_noop, event::RawGatewayEvent, Capability, DispatchContext, DispatchResult,
    Dispatcher, NoopDispatcher, NormalizedGatewayEvent,
};

struct Recorder<'a> {
    required: &'a [Capability],
    calls: Cell<usize>,
}

impl Dispatcher for Recorder<'_> {
    fn module_id(&self) -> &'static str {
        "fixture"
    }

    fn required_capabilities(&self) -> &[Capability] {
        self.required
    }

    fn dispatch(
        &self,
        event: &NormalizedGatewayEvent,
        context: &DispatchContext,
    ) -> DispatchResult {
        self.calls.set(self.calls.get() + 1);
        assert_eq!(event.guild_id.as_deref(), Some("guild-a"));
        assert_eq!(event.guild_id, context.guild_id);
        assert_eq!(event.source_shard, context.shard_id);
        assert_eq!(event.sequence, context.event_sequence);
        DispatchResult::Dispatched
    }
}

fn fixture() -> (NormalizedGatewayEvent, DispatchContext) {
    let raw = RawGatewayEvent::from_json_str(
        r#"{"op":0,"t":"CHANNEL_UPDATE","s":17,"shard":[1,2],"d":{"id":"channel-a","guild_id":"guild-a"}}"#,
    )
    .unwrap();
    let event = NormalizedGatewayEvent::from_raw(raw).unwrap();
    let context = DispatchContext {
        guild_id: Some("guild-a".into()),
        shard_id: Some(1),
        event_sequence: Some(17),
        capabilities: vec![],
    };
    (event, context)
}

#[test]
fn dispatch_requires_every_capability_for_all_builtin_subsets() {
    let keys = [
        Capability::DiscordEventsCreate,
        Capability::DiscordEventsManage,
        Capability::DiscordRolesManage,
        Capability::DiscordChannelsManage,
        Capability::DiscordWebhooksManage,
        Capability::DiscordMessagesSend,
        Capability::DiscordMessagesManage,
        Capability::DiscordModeration,
    ];
    // Use bit masks as an independent oracle for all 256 x 256 pairs of sets.
    let sets: Vec<Vec<_>> = (0..1usize << keys.len())
        .map(|mask| {
            keys.iter()
                .enumerate()
                .filter(|(index, _)| mask & (1 << index) != 0)
                .map(|(_, key)| key.clone())
                .collect()
        })
        .collect();
    let (event, mut context) = fixture();
    for (available_mask, available) in sets.iter().enumerate() {
        context.capabilities.clone_from(available);
        for (required_mask, required) in sets.iter().enumerate() {
            let handler = Recorder {
                required,
                calls: Cell::new(0),
            };
            let result = dispatch_with_noop(&handler, &event, &context);
            let allowed = required_mask & !available_mask == 0;
            assert!(
                matches!(
                    (allowed, result),
                    (true, DispatchResult::Dispatched)
                        | (false, DispatchResult::BlockedByCapability)
                ),
                "required {required:?}, available {available:?}"
            );
            assert_eq!(
                handler.calls.get(),
                usize::from(allowed),
                "required {required:?}, available {available:?}"
            );
        }
    }
}

#[test]
fn duplicate_or_unrelated_capabilities_cannot_replace_a_required_custom_key() {
    let (event, mut context) = fixture();
    let required = [
        Capability::DiscordChannelsManage,
        Capability::Custom("fixture.a".into()),
    ];
    let handler = Recorder {
        required: &required,
        calls: Cell::new(0),
    };
    context.capabilities = vec![
        required[0].clone(),
        required[0].clone(),
        Capability::Custom("fixture.b".into()),
    ];
    assert!(matches!(
        dispatch_with_noop(&handler, &event, &context),
        DispatchResult::BlockedByCapability
    ));
    assert_eq!(handler.calls.get(), 0);

    context.capabilities.insert(0, required[1].clone());
    assert!(matches!(
        dispatch_with_noop(&handler, &event, &context),
        DispatchResult::Dispatched
    ));
    assert_eq!(handler.calls.get(), 1);
    assert!(matches!(
        dispatch_with_noop(&NoopDispatcher, &event, &context),
        DispatchResult::Ignored
    ));
}
