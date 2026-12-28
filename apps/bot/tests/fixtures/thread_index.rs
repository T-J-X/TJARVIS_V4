//! One synthetic index slot. The caller supplies visibility and ordering
//! independently. A change cannot authorize a Discord action or a write.
use super::{
    dispatch_compiled, frame, json, plan, rows, scoped, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent, Value,
};
use tjarvis_bot::threads::{observe_thread, ThreadScope, ThreadState};
use ThreadState::{Absent, Archived, Deleted, Live};

const MODULE: &str = "thread-management";
const SCOPE: ThreadScope<'static> = ThreadScope {
    guild_id: "guild-a",
    thread_id: "thread",
    parent_id: "parent",
    parent_access_current: true,
    thread_access_current: true,
    thread_intent: true,
    ordered_sequence: Some(17),
};

struct Index {
    scope: ThreadScope<'static>,
    known: Cell<ThreadState>,
    changes: Cell<usize>,
    called: Cell<bool>,
}

impl Dispatcher for Index {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // Read-only observation with separately resolved visibility.
    }

    fn dispatch(&self, event: &Event, _: &DispatchContext) -> DispatchResult {
        assert!(!self.called.replace(true));
        if let Some(next) = observe_thread(event, self.scope, self.known.get()) {
            self.known.set(next);
            self.changes.set(self.changes.get() + 1);
        }
        DispatchResult::Dispatched
    }
}

impl Index {
    fn new(known: ThreadState) -> Self {
        Self {
            scope: SCOPE,
            known: Cell::new(known),
            changes: Cell::new(0),
            called: Cell::new(false),
        }
    }

    fn run(&self, config: &CompiledRuntimeConfig, event: &Event) -> DispatchResult {
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        let result = dispatch_compiled(config, self, event, &context);
        assert_eq!(
            self.called.replace(false),
            matches!(result, DispatchResult::Dispatched)
        );
        result
    }

    #[track_caller]
    fn check(
        &self,
        config: &CompiledRuntimeConfig,
        event: &Event,
        state: ThreadState,
        changes: usize,
    ) {
        assert!(matches!(
            self.run(config, event),
            DispatchResult::Dispatched
        ));
        assert_eq!((self.known.get(), self.changes.get()), (state, changes));
    }
}

fn payload() -> Value {
    json!({"guild_id":"guild-a", "id":"thread", "parent_id":"parent"})
}

fn thread_frame(sequence: u64, wire: &str, archived: Option<bool>) -> Event {
    let mut data = payload();
    if let Some(value) = archived {
        data["thread_metadata"] = json!({"archived":value});
    }
    let raw = json!({"op":0, "t":wire, "s":sequence, "shard":[1, 2], "d":data});
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

#[test]
fn refreshed_index_observes_each_thread_change_once_on_replay() {
    let active = plan(rows("guild-a", 1, "live", &["active"]));
    let mut index = Index::new(Absent);
    for (sequence, wire, archived, state, changes) in [
        (17, "THREAD_CREATE", Some(false), Live, 1),
        (18, "THREAD_UPDATE", Some(true), Archived, 2),
        (19, "THREAD_UPDATE", Some(false), Live, 3),
        (20, "THREAD_UPDATE", Some(true), Archived, 4),
        (21, "THREAD_DELETE", None, Deleted, 5),
    ] {
        let event = thread_frame(sequence, wire, archived);
        index.scope.ordered_sequence = Some(sequence);
        index.check(&active, &event, state, changes);
        index.check(&active, &event, state, changes);
    }
}

#[test]
fn late_updates_and_new_guild_evidence_cannot_restore_a_deleted_entry() {
    let a = plan(rows("guild-a", 1, "live", &["active"]));
    let b = plan(rows("guild-b", 1, "live", &["active"]));
    let mut index = Index::new(Live);
    let mut archive = payload();
    archive["thread_metadata"] = json!({"archived":true});
    let change = frame("THREAD_UPDATE", archive.clone());
    index.scope.ordered_sequence = Some(18);
    index.check(&a, &change, Live, 0);
    index.scope = SCOPE;
    index.check(&a, &frame("THREAD_DELETE", payload()), Deleted, 1);
    index.check(&a, &change, Deleted, 1);
    index.check(&a, &frame("THREAD_CREATE", archive.clone()), Deleted, 1);

    archive["guild_id"] = json!("guild-b");
    let other = frame("THREAD_UPDATE", archive);
    let mut second = Index::new(Live);
    second.check(&b, &other, Live, 0);
    second.scope.guild_id = "guild-b";
    second.check(&b, &other, Archived, 1);
    assert_eq!(index.known.get(), Deleted);
}

#[test]
fn unknown_archive_state_and_stale_or_foreign_access_leave_the_index_untouched() {
    let active = plan(rows("guild-a", 1, "live", &["active"]));
    let mut index = Index::new(Archived);
    for metadata in [
        None,
        Some(json!({})),
        Some(json!({"archived":null})),
        Some(json!({"archived":"false"})),
    ] {
        let mut data = payload();
        if let Some(value) = metadata {
            data["thread_metadata"] = value;
        }
        index.check(&active, &frame("THREAD_UPDATE", data), Archived, 0);
    }
    let delete = frame("THREAD_DELETE", payload());
    let mut denied = |alter: fn(&mut ThreadScope<'static>)| {
        index.scope = SCOPE;
        alter(&mut index.scope);
        index.check(&active, &delete, Archived, 0);
    };
    denied(|s| s.guild_id = "guild-b");
    denied(|s| s.parent_id = "other");
    denied(|s| s.thread_id = "other");
    denied(|s| s.parent_access_current = false);
    denied(|s| s.thread_access_current = false);
    denied(|s| s.thread_intent = false);
    denied(|s| s.ordered_sequence = None);
    denied(|s| s.ordered_sequence = Some(16));
    index.scope = SCOPE;
    index.check(&active, &delete, Deleted, 1);
}

#[test]
fn losing_the_thread_route_or_receiving_parent_deletion_never_calls_the_index() {
    use DispatchResult::{Error, Ignored};
    let mut input = rows("guild-a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows("guild-a", 1, "disabled", &["active"]));
    let foreign = plan(rows("guild-b", 1, "live", &["active"]));
    let index = Index::new(Live);
    let delete = frame("THREAD_DELETE", payload());
    for config in [&locked, &disabled] {
        assert!(matches!(index.run(config, &delete), Ignored));
    }
    assert!(matches!(index.run(&foreign, &delete), Error(_)));
    let parent = frame(
        "CHANNEL_DELETE",
        json!({"guild_id":"guild-a","id":"parent"}),
    );
    assert!(matches!(index.run(&active, &parent), Ignored));
    for wire in [
        "THREAD_LIST_SYNC",
        "THREAD_MEMBERS_UPDATE",
        "MESSAGE_CREATE",
        "INTERACTION_CREATE",
    ] {
        assert!(matches!(
            index.run(&active, &scoped(wire, "guild-a")),
            Ignored
        ));
    }
    assert_eq!((index.known.get(), index.changes.get()), (Live, 0));
}

#[test]
fn routed_thread_visibility_requires_current_access_and_a_reconciled_slot() {
    use tjarvis_bot::threads::{visible_thread_state, ThreadIndexEntry, ThreadStream};
    use tjarvis_discord::gateway::SyncState::{Healthy, RequiresSync};

    let active = plan(rows("guild-a", 1, "live", &["active"]));
    let create = thread_frame(17, "THREAD_CREATE", Some(false));
    let archive = thread_frame(18, "THREAD_UPDATE", Some(true));
    let delete = thread_frame(19, "THREAD_DELETE", None);
    let stream = ThreadStream {
        shard_id: 1,
        gateway_epoch: "verified-stream",
    };
    for event in [&create, &archive, &delete] {
        assert_eq!(event.source_shard, Some(stream.shard_id));
    }
    // The slot and its verified position are supplied independently of the read.
    let snapshot = |index: &Index, through| ThreadIndexEntry {
        guild_id: "guild-a",
        parent_id: "parent",
        thread_id: "thread",
        state: index.known.get(),
        stream,
        reconciled_through: Some(through),
    };
    let read =
        |scope, slot: &ThreadIndexEntry<'_>| visible_thread_state(scope, slot, stream, &Healthy);

    for (parent_access_current, thread_access_current) in [(false, true), (true, false)] {
        let mut index = Index::new(Absent);
        index.check(&active, &create, Live, 1);
        let live = snapshot(&index, 17);
        assert_eq!(read(SCOPE, &live), Some(Live));

        // Revocation hides the retained entry even before another dispatch.
        let revoked = ThreadScope {
            parent_access_current,
            thread_access_current,
            ..SCOPE
        };
        assert_eq!(read(revoked, &live), None);
        index.scope = ThreadScope {
            ordered_sequence: Some(18),
            ..revoked
        };
        index.check(&active, &archive, Live, 1);

        let restored = ThreadScope {
            ordered_sequence: Some(18),
            ..SCOPE
        };
        assert_eq!(read(restored, &live), None);
        // The fixture independently confirms ordering before replay. Updating
        // the index alone cannot mark the reader's sync healthy.
        index.scope = restored;
        index.check(&active, &archive, Archived, 2);
        let archived = snapshot(&index, 18);
        assert_eq!(
            visible_thread_state(restored, &archived, stream, &RequiresSync),
            None
        );
        let restarted = ThreadStream {
            gateway_epoch: "new-stream",
            ..stream
        };
        assert_eq!(
            visible_thread_state(restored, &archived, restarted, &Healthy),
            None
        );
        for foreign in [
            ThreadScope {
                guild_id: "guild-b",
                ..restored
            },
            ThreadScope {
                parent_id: "other",
                ..restored
            },
            ThreadScope {
                thread_id: "other",
                ..restored
            },
        ] {
            assert_eq!(read(foreign, &archived), None);
        }
        assert_eq!(read(restored, &archived), Some(Archived));

        let current = ThreadScope {
            ordered_sequence: Some(19),
            ..SCOPE
        };
        index.scope = current;
        index.check(&active, &delete, Deleted, 3);
        assert_eq!(read(current, &archived), None);
        assert_eq!(read(current, &snapshot(&index, 19)), None);
    }
}
