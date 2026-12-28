//! Offline thread index observations for an authenticated, already routed dispatch.

use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::{NormalizedGatewayEvent, SyncState};

/// Independently resolved for one thread and its parent. Never construct this
/// from the event itself. Unknown or stale access and intent must be false.
#[derive(Clone, Copy)]
pub struct ThreadScope<'a> {
    pub guild_id: &'a str,
    pub thread_id: &'a str,
    pub parent_id: &'a str,
    pub parent_access_current: bool,
    /// Includes private thread visibility, even when the parent is visible.
    pub thread_access_current: bool,
    pub thread_intent: bool,
    /// The caller must verify the current shard and session, ordering and
    /// continuity across the full stream. Supply None on any doubt or gap.
    pub ordered_sequence: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThreadState {
    /// Confirmed absent from this index. Never substitute for unknown state.
    Absent,
    Live,
    Archived,
    Deleted,
}

fn valid_resource(id: &str) -> bool {
    !id.is_empty()
        && !id
            .chars()
            .any(|c| matches!(c, '*' | ':') || c.is_control() || c.is_whitespace())
}

fn current_sequence(scope: ThreadScope<'_>) -> Option<u64> {
    if !scope.parent_access_current
        || !scope.thread_access_current
        || !scope.thread_intent
        || !is_valid_runtime_guild_id(scope.guild_id)
        || ![scope.guild_id, scope.thread_id, scope.parent_id]
            .into_iter()
            .all(valid_resource)
        || scope.thread_id == scope.parent_id
        || scope.thread_id == scope.guild_id
    {
        return None;
    }
    scope.ordered_sequence
}

/// Caller-verified shard and nonsecret epoch label. Rotate the label
/// whenever continuity is lost, including after a new identification.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ThreadStream<'a> {
    pub shard_id: u32,
    pub gateway_epoch: &'a str,
}

/// One independently identified index slot, without names or message content.
pub struct ThreadIndexEntry<'a> {
    pub guild_id: &'a str,
    pub parent_id: &'a str,
    pub thread_id: &'a str,
    pub state: ThreadState,
    pub stream: ThreadStream<'a>,
    /// Last verified stream position, including unrelated frames since the
    /// last thread change. Withhold across gaps or an unverified session.
    pub reconciled_through: Option<u64>,
}

/// Recheck a retained entry for an already authorized read. Resolve visibility
/// and sync health for this exact slot on each read, independently of the entry.
/// After revocation, withhold Healthy until reconciled in the current session.
/// A matching sequence alone cannot establish continuity or grant access.
pub fn visible_thread_state(
    scope: ThreadScope<'_>,
    entry: &ThreadIndexEntry<'_>,
    current_stream: ThreadStream<'_>,
    sync_state: &SyncState,
) -> Option<ThreadState> {
    if !matches!(sync_state, SyncState::Healthy)
        || !valid_resource(current_stream.gateway_epoch)
        || current_stream != entry.stream
        || current_sequence(scope)? != entry.reconciled_through?
        || scope.guild_id != entry.guild_id
        || scope.parent_id != entry.parent_id
        || scope.thread_id != entry.thread_id
    {
        return None;
    }
    match entry.state {
        ThreadState::Live | ThreadState::Archived => Some(entry.state),
        ThreadState::Absent | ThreadState::Deleted => None,
    }
}

/// Return only changed observations for a known, current index entry. None
/// leaves it untouched and does not acknowledge a frame or authorize a write.
/// Raw frames must have unambiguous identifiers and archive metadata before
/// normalization. Repeated JSON fields cannot be recovered from a parsed value.
pub fn observe_thread(
    event: &NormalizedGatewayEvent,
    scope: ThreadScope<'_>,
    known: ThreadState,
) -> Option<ThreadState> {
    use ThreadState::*;

    if event.source_op != 0
        || current_sequence(scope)? != event.sequence?
        || event.guild_id.as_deref() != Some(scope.guild_id)
        || event.payload.get("guild_id")?.as_str()? != scope.guild_id
        || event.payload.get("id")?.as_str()? != scope.thread_id
        || event.payload.get("parent_id")?.as_str()? != scope.parent_id
    {
        return None;
    }

    match (event.event_type.as_str(), known) {
        ("THREAD_DELETE", Live | Archived) => Some(Deleted),
        ("THREAD_CREATE", Absent) | ("THREAD_UPDATE", Live | Archived) => {
            let archived = event
                .payload
                .get("thread_metadata")?
                .get("archived")?
                .as_bool()?;
            let observed = if archived { Archived } else { Live };
            (known != observed).then_some(observed)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{ThreadState::*, *};
    use serde_json::json;
    use tjarvis_discord::gateway::event::RawGatewayEvent;

    fn scope() -> ThreadScope<'static> {
        ThreadScope {
            guild_id: "guild",
            thread_id: "thread",
            parent_id: "parent",
            parent_access_current: true,
            thread_access_current: true,
            thread_intent: true,
            ordered_sequence: Some(41),
        }
    }

    fn frame(wire: &str) -> NormalizedGatewayEvent {
        let raw = json!({
            "op": 0, "t": wire, "s": 41,
            "d": {"guild_id": "guild", "id": "thread", "parent_id": "parent"}
        });
        NormalizedGatewayEvent::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap())
            .unwrap()
    }

    const STREAM: ThreadStream<'static> = ThreadStream {
        shard_id: 2,
        gateway_epoch: "stream-a",
    };

    fn entry(state: ThreadState) -> ThreadIndexEntry<'static> {
        ThreadIndexEntry {
            guild_id: "guild",
            parent_id: "parent",
            thread_id: "thread",
            state,
            stream: STREAM,
            reconciled_through: Some(41),
        }
    }

    #[test]
    fn equal_sequences_do_not_make_streams_interchangeable() {
        let mut slot = entry(Live);
        let read = |slot: &ThreadIndexEntry<'_>, stream| {
            visible_thread_state(scope(), slot, stream, &SyncState::Healthy)
        };
        for current in [
            ThreadStream {
                shard_id: 3,
                ..STREAM
            },
            ThreadStream {
                gateway_epoch: "stream-b",
                ..STREAM
            },
        ] {
            slot.stream = STREAM;
            assert_eq!(read(&slot, current), None);
            slot.stream = current;
            assert_eq!(read(&slot, current), Some(Live));
            assert_eq!(read(&slot, STREAM), None);
        }
        for label in ["", "*", " stream-a", "a:b", "a\nb"] {
            slot.stream = ThreadStream {
                gateway_epoch: label,
                ..STREAM
            };
            assert_eq!(read(&slot, slot.stream), None);
        }
    }

    #[test]
    fn restored_visibility_requires_a_reconciled_slot_even_without_a_new_thread_event() {
        for state in [Live, Archived] {
            let mut slot = entry(state);
            let mut current = scope();
            assert_eq!(
                visible_thread_state(current, &slot, STREAM, &SyncState::Healthy),
                Some(state)
            );
            current.thread_access_current = false;
            assert_eq!(
                visible_thread_state(current, &slot, STREAM, &SyncState::Healthy),
                None
            );
            current = scope();
            for health in [
                SyncState::NeverSynced,
                SyncState::Running,
                SyncState::RequiresSync,
                SyncState::Failed,
            ] {
                assert_eq!(visible_thread_state(current, &slot, STREAM, &health), None);
            }
            current.ordered_sequence = Some(47);
            assert_eq!(
                visible_thread_state(current, &slot, STREAM, &SyncState::Healthy),
                None
            );
            slot.reconciled_through = Some(47);
            assert_eq!(
                visible_thread_state(current, &slot, STREAM, &SyncState::Healthy),
                Some(state)
            );
        }
    }

    #[test]
    fn hidden_or_unrelated_slots_disclose_no_state() {
        let read = |scope, entry: &ThreadIndexEntry<'_>| {
            visible_thread_state(scope, entry, STREAM, &SyncState::Healthy)
        };
        for state in [Absent, Deleted] {
            assert_eq!(read(scope(), &entry(state)), None);
        }
        let mut slot = entry(Live);
        let mut current = scope();
        current.parent_access_current = false;
        assert_eq!(read(current, &slot), None);
        current = scope();
        current.thread_intent = false;
        assert_eq!(read(current, &slot), None);
        current = scope();
        current.ordered_sequence = None;
        assert_eq!(read(current, &slot), None);
        slot.reconciled_through = None;
        assert_eq!(read(current, &slot), None);
        assert_eq!(read(scope(), &slot), None);
        for foreign in [
            ThreadIndexEntry {
                guild_id: "other",
                ..entry(Live)
            },
            ThreadIndexEntry {
                parent_id: "other",
                ..entry(Live)
            },
            ThreadIndexEntry {
                thread_id: "other",
                ..entry(Live)
            },
            ThreadIndexEntry {
                reconciled_through: Some(42),
                ..entry(Live)
            },
        ] {
            assert_eq!(read(scope(), &foreign), None);
        }
    }

    #[test]
    fn explicit_archive_and_unarchive_are_distinct_from_creation_and_delete() {
        for (archived, state, other) in [(true, Archived, Live), (false, Live, Archived)] {
            let mut create = frame("THREAD_CREATE");
            create.payload["thread_metadata"] = json!({"archived": archived});
            let mut update = frame("THREAD_UPDATE");
            update.payload = create.payload.clone();
            let delete = frame("THREAD_DELETE");
            assert_eq!(observe_thread(&create, scope(), Absent), Some(state));
            assert_eq!(observe_thread(&update, scope(), other), Some(state));
            assert_eq!(observe_thread(&delete, scope(), state), Some(Deleted));
            for known in [state, other, Deleted] {
                assert_eq!(observe_thread(&create, scope(), known), None);
            }
            for known in [Absent, state, Deleted] {
                assert_eq!(observe_thread(&update, scope(), known), None);
            }
            for known in [Absent, Deleted] {
                assert_eq!(observe_thread(&delete, scope(), known), None);
            }
        }
    }

    #[test]
    fn no_archive_guess_from_partial_payloads() {
        for (wire, known) in [
            ("THREAD_CREATE", Absent),
            ("THREAD_UPDATE", Archived),
            ("THREAD_UPDATE", Live),
        ] {
            let mut event = frame(wire);
            event.payload["archived"] = json!(false);
            assert_eq!(observe_thread(&event, scope(), known), None);
            for metadata in [
                json!(null),
                json!(false),
                json!({}),
                json!({"archived": null}),
                json!({"archived": "false"}),
                json!({"archived": 1}),
            ] {
                event.payload["thread_metadata"] = metadata;
                assert_eq!(observe_thread(&event, scope(), known), None);
            }
        }
    }

    #[test]
    fn access_and_sequence_evidence_are_independent_requirements() {
        for (wire, known) in [
            ("THREAD_CREATE", Absent),
            ("THREAD_UPDATE", Live),
            ("THREAD_DELETE", Archived),
        ] {
            let mut event = frame(wire);
            event.payload["thread_metadata"] = json!({"archived": true});
            let mut evidence = scope();
            assert!(observe_thread(&event, evidence, known).is_some());
            evidence.parent_access_current = false;
            assert_eq!(observe_thread(&event, evidence, known), None);
            evidence = scope();
            evidence.thread_access_current = false;
            assert_eq!(observe_thread(&event, evidence, known), None);
            evidence = scope();
            evidence.thread_intent = false;
            assert_eq!(observe_thread(&event, evidence, known), None);
            evidence = scope();
            for sequence in [Some(40), Some(42), None] {
                evidence.ordered_sequence = sequence;
                assert_eq!(observe_thread(&event, evidence, known), None);
            }
            event.sequence = None;
            assert_eq!(observe_thread(&event, evidence, known), None);
            assert_eq!(observe_thread(&event, scope(), known), None);
        }
    }

    #[test]
    fn only_scoped_dispatches_with_exact_resource_identifiers_are_eligible() {
        for wire in [
            "CHANNEL_DELETE",
            "THREAD_LIST_SYNC",
            "THREAD_MEMBERS_UPDATE",
            "thread_delete",
        ] {
            assert_eq!(observe_thread(&frame(wire), scope(), Live), None);
        }
        let mut event = frame("THREAD_DELETE");
        event.source_op = 1;
        assert_eq!(observe_thread(&event, scope(), Live), None);
        event.source_op = 0;
        event.guild_id = Some("other".into());
        assert_eq!(observe_thread(&event, scope(), Live), None);
        for (wire, known) in [
            ("THREAD_CREATE", Absent),
            ("THREAD_UPDATE", Live),
            ("THREAD_DELETE", Archived),
        ] {
            for key in ["guild_id", "id", "parent_id"] {
                let mut event = frame(wire);
                event.payload["thread_metadata"] = json!({"archived": true});
                event.payload.as_object_mut().unwrap().remove(key);
                assert_eq!(observe_thread(&event, scope(), known), None);
                for value in [json!(null), json!(42), json!("foreign")] {
                    event.payload[key] = value;
                    assert_eq!(observe_thread(&event, scope(), known), None);
                }
            }
        }
    }

    #[test]
    fn matching_malformed_guild_parent_and_thread_ids_are_rejected() {
        for bad in [
            "",
            "*",
            "a*b",
            "a:b",
            " padded",
            "padded ",
            "a b",
            "a\u{2003}b",
            "line\nbreak",
            "a\0b",
        ] {
            for evidence in [
                ThreadScope {
                    guild_id: bad,
                    ..scope()
                },
                ThreadScope {
                    parent_id: bad,
                    ..scope()
                },
                ThreadScope {
                    thread_id: bad,
                    ..scope()
                },
            ] {
                let mut event = frame("THREAD_DELETE");
                event.guild_id = Some(evidence.guild_id.into());
                event.payload = json!({
                    "guild_id": evidence.guild_id,
                    "id": evidence.thread_id,
                    "parent_id": evidence.parent_id,
                });
                assert_eq!(observe_thread(&event, evidence, Archived), None);
            }
        }
    }

    #[test]
    fn thread_cannot_alias_the_guild_or_parent() {
        for bad in ["guild", "parent"] {
            let mut event = frame("THREAD_DELETE");
            let mut evidence = scope();
            evidence.thread_id = bad;
            event.payload["id"] = json!(bad);
            assert_eq!(observe_thread(&event, evidence, Archived), None);
        }
    }
}
