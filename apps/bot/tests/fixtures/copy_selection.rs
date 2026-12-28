//! Synthetic metadata only. Assume an independently verified original and
//! supply intent and mapping evidence separately. Dispatch records a probe
//! call, with no delivery rights, reservations or side effects.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::translations::{
    mapped_changes::{plan_mesh_change, ChangeKind, CopyTarget, MappedCopies, MessageChange},
    plan_mesh_create, MappingSnapshot, MeshNode, MeshSkip, MessageCreate, MessageMapping,
};

const MODULE: &str = "translations-and-language-mesh";
const MESH: &str = "mesh";
const CURRENT: Option<&[MessageMapping<'static>]> = Some(&[MessageMapping {
    guild_id: "a",
    mesh_id: Some(MESH),
    source_channel_id: "origin",
    source_message_id: "original",
    target_channel_id: "mapped",
    target_message_id: "copy",
}]);

#[derive(Debug, PartialEq, Eq)]
enum Selection {
    UnmappedDestination,
    Existing(Vec<CopyTarget<'static>>),
}

struct Probe<'a> {
    current: Option<&'a [MessageMapping<'static>]>,
    intent: bool,
    seen: Cell<Option<Result<Selection, MeshSkip>>>,
}

impl Probe<'_> {
    fn select(&self, event: &Event, guild: &str) -> Result<Selection, MeshSkip> {
        let guild_id = event.guild_id.as_deref().unwrap();
        let channel_id = event.payload["channel_id"].as_str().unwrap();
        let message_id = event.payload["id"].as_str().unwrap();
        let kind = match event.event_type.as_str() {
            "MESSAGE_UPDATE" => ChangeKind::Update,
            "MESSAGE_DELETE" => ChangeKind::Delete,
            "MESSAGE_CREATE" => {
                let mappings = self
                    .current
                    .map(|rows| MappingSnapshot::new("a", rows))
                    .transpose()?;
                let nodes = [("origin", "en"), ("mapped", "fr"), ("new", "de")].map(
                    |(channel_id, language)| MeshNode {
                        guild_id: "a",
                        mesh_id: MESH,
                        channel_id,
                        language,
                        enabled: true,
                    },
                );
                let source = MessageCreate {
                    guild_id,
                    channel_id,
                    message_id,
                };
                let targets =
                    plan_mesh_create(guild, MESH, self.intent, source, &nodes, mappings.as_ref())?;
                assert!(targets.len() == 1 && targets[0].target_channel_id == "new");
                return Ok(Selection::UnmappedDestination);
            }
            _ => panic!("unexpected translation route"),
        };
        let copies = self
            .current
            .map(|rows| MappedCopies::new("a", rows))
            .transpose()?;
        let change = MessageChange {
            guild_id,
            channel_id,
            message_id,
            kind,
        };
        plan_mesh_change(guild, MESH, self.intent, change, copies.as_ref()).map(Selection::Existing)
    }
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // Metadata probe only.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let selected = self.select(event, context.guild_id.as_deref().unwrap());
        assert!(self.seen.replace(Some(selected)).is_none());
        DispatchResult::Dispatched
    }
}

fn observe(
    config: &CompiledRuntimeConfig,
    wire: &str,
    intent: bool,
    current: Option<&[MessageMapping<'static>]>,
) -> Option<Result<Selection, MeshSkip>> {
    let event = frame(
        wire,
        json!({"guild_id":config.guild_id,"channel_id":"origin","id":"original"}),
    );
    let probe = Probe {
        current,
        intent,
        seen: Cell::new(None),
    };
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let result = dispatch_compiled(config, &probe, &event, &context);
    let observation = probe.seen.take();
    assert!(matches!(
        (&observation, result),
        (Some(_), DispatchResult::Dispatched) | (None, DispatchResult::Ignored)
    ));
    observation
}

#[test]
fn a_recorded_copy_is_never_an_original_and_unsubscribed_wires_never_reach_the_probe() {
    let a = plan(rows("a", 1, "live", &["active"]));
    // An unrelated translation route recorded the incoming message as a copy.
    let route = [MessageMapping {
        guild_id: "a",
        mesh_id: None,
        source_channel_id: "other",
        source_message_id: "earlier",
        target_channel_id: "origin",
        target_message_id: "original",
    }];
    for wire in ["MESSAGE_CREATE", "MESSAGE_UPDATE", "MESSAGE_DELETE"] {
        assert_eq!(
            observe(&a, wire, true, Some(&route)),
            Some(Err(MeshSkip::MappedEcho))
        );
    }
    for wire in [
        "MESSAGE_DELETE_BULK",
        "MESSAGE_REACTION_ADD",
        "INTERACTION_CREATE",
    ] {
        assert_eq!(observe(&a, wire, true, CURRENT), None);
    }
}

#[test]
fn create_fills_a_gap_while_changes_only_select_the_recorded_copy() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    assert_eq!(
        observe(&a, "MESSAGE_CREATE", true, CURRENT),
        Some(Ok(Selection::UnmappedDestination))
    );
    for (wire, kind) in [
        ("MESSAGE_UPDATE", ChangeKind::Update),
        ("MESSAGE_DELETE", ChangeKind::Delete),
    ] {
        let expected = CopyTarget {
            guild_id: "a",
            mesh_id: MESH,
            source_channel_id: "origin",
            source_message_id: "original",
            target_channel_id: "mapped",
            target_message_id: "copy",
            kind,
        };
        assert_eq!(
            observe(&a, wire, true, CURRENT),
            Some(Ok(Selection::Existing(vec![expected])))
        );
        // A routed guild B frame with identical local IDs cannot reuse A's map.
        assert_eq!(
            observe(&b, wire, true, CURRENT),
            Some(Err(MeshSkip::ScopeMismatch))
        );
        assert_eq!(
            observe(&a, wire, false, CURRENT),
            Some(Err(MeshSkip::MessageContentRequired))
        );
        assert_eq!(
            observe(&a, wire, true, None),
            Some(Err(MeshSkip::MappingsUnavailable))
        );
        // A refreshed empty map must not send the change down the create path.
        assert_eq!(
            observe(&a, wire, true, Some(&[])),
            Some(Err(MeshSkip::NoTargets))
        );
    }
}

#[test]
fn an_existing_copy_cannot_bypass_a_removed_route_or_grant() {
    let mut without_delete = rows("a", 2, "live", &["active"]);
    without_delete
        .module_settings
        .retain(|s| s.module_id != MODULE || s.setting_key != "route:MESSAGE_DELETE");
    let edits = plan(without_delete);
    assert_eq!(observe(&edits, "MESSAGE_DELETE", true, CURRENT), None);
    assert!(matches!(
        observe(&edits, "MESSAGE_UPDATE", true, CURRENT),
        Some(Ok(Selection::Existing(_)))
    ));
    let mut without_grant = rows("a", 3, "live", &["active"]);
    without_grant.entitlements.retain(|g| g.module_id != MODULE);
    let locked = plan(without_grant);
    for wire in ["MESSAGE_CREATE", "MESSAGE_UPDATE", "MESSAGE_DELETE"] {
        assert_eq!(observe(&locked, wire, true, CURRENT), None);
    }
}
