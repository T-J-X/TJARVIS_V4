//! Synthetic create planning only. Current mapping snapshots are supplied by
//! the test. No message bodies, provider calls, persistence or delivery.
//! The fixture supplies origin separately. Gateway fields cannot authenticate
//! a sender. This mock neither verifies origin nor sets production policy.
use std::cell::RefCell;

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::translations::{
    plan_mesh_create, MappingSnapshot, MeshNode, MessageCreate, MessageMapping,
};

const MODULE: &str = "translations-and-language-mesh";
const GUILD: &str = "guild-a";
const MESH: &str = "mesh-a";
const CREATE: &str = "MESSAGE_CREATE";

#[derive(Clone, Copy)]
enum Origin {
    AssumedOriginal,
    Unknown,
    Webhook,
    Bot,
}

struct Sample {
    event: Event,
    origin: Origin,
}

fn message(wire: &str, guild: &str, channel: &str, id: &str) -> Sample {
    Sample {
        event: frame(
            wire,
            json!({"guild_id": guild, "channel_id": channel, "id": id}),
        ),
        origin: Origin::AssumedOriginal,
    }
}

struct Planner<'a> {
    origin: Origin,
    intent: bool,
    mappings: Option<MappingSnapshot<'a>>,
    calls: Cell<usize>,
    channels: RefCell<Vec<String>>,
}

impl Dispatcher for Planner<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        // Like selective_dispatch, this metadata probe requests no Discord action.
        &[]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        self.calls.set(self.calls.get() + 1);
        if event.event_type.as_str() != CREATE || !matches!(self.origin, Origin::AssumedOriginal) {
            return DispatchResult::Ignored;
        }
        let (Some(guild_id), Some(channel_id), Some(message_id)) = (
            event.guild_id.as_deref(),
            event.payload["channel_id"].as_str(),
            event.payload["id"].as_str(),
        ) else {
            return DispatchResult::Ignored;
        };
        let languages = [("a", "en"), ("b", "fr"), ("c", "de")];
        let nodes = languages.map(|(channel_id, language)| MeshNode {
            guild_id: GUILD,
            mesh_id: MESH,
            channel_id,
            language,
            enabled: true,
        });
        let source = MessageCreate {
            guild_id,
            channel_id,
            message_id,
        };
        let Ok(targets) = plan_mesh_create(
            context.guild_id.as_deref().unwrap(),
            MESH,
            self.intent,
            source,
            &nodes,
            self.mappings.as_ref(),
        ) else {
            return DispatchResult::Ignored;
        };
        if targets.is_empty() {
            return DispatchResult::Ignored;
        }
        for target in targets {
            assert_eq!(target.guild_id, GUILD);
            assert_eq!(target.mesh_id, MESH);
            assert_eq!(target.source_channel_id, channel_id);
            assert_eq!(target.source_message_id, message_id);
            assert!(languages.contains(&(channel_id, target.source_language)));
            assert!(languages.contains(&(target.target_channel_id, target.target_language)));
            self.channels
                .borrow_mut()
                .push(target.target_channel_id.into());
        }
        DispatchResult::Dispatched
    }
}

fn check(
    config: &CompiledRuntimeConfig,
    sample: &Sample,
    intent: bool,
    mappings: Option<&[MessageMapping<'_>]>,
    calls: usize,
    expected: &[&str],
) {
    let event = &sample.event;
    let probe = Planner {
        origin: sample.origin,
        intent,
        mappings: mappings.map(|rows| MappingSnapshot::new(GUILD, rows).unwrap()),
        calls: Cell::new(0),
        channels: RefCell::default(),
    };
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let result = dispatch_compiled(config, &probe, event, &context);
    assert_eq!(probe.calls.get(), calls);
    let mut channels = probe.channels.into_inner();
    channels.sort_unstable();
    assert!(channels
        .iter()
        .map(String::as_str)
        .eq(expected.iter().copied()));
    if event.guild_id != context.guild_id {
        assert!(matches!(result, DispatchResult::Error(_)));
    } else if expected.is_empty() {
        assert!(matches!(result, DispatchResult::Ignored));
    } else {
        assert!(matches!(result, DispatchResult::Dispatched));
    }
}

#[test]
fn unmapped_copies_and_unknown_origins_stop_before_mesh_planning() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    // Identical metadata and a confirmed empty map isolate the origin gate.
    let mut sample = message(CREATE, GUILD, "b", "unmapped");
    check(&active, &sample, true, Some(&[]), 1, &["a", "c"]);
    for origin in [Origin::Unknown, Origin::Webhook, Origin::Bot] {
        sample.origin = origin;
        check(&active, &sample, true, Some(&[]), 1, &[]);
    }
}

#[test]
fn other_grants_wrong_guild_or_unconfirmed_inputs_cannot_plan_a_create() {
    let mut input = rows(GUILD, 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    assert!(locked.event_routes[CREATE]
        .iter()
        .any(|id| id == "utilities"));
    let source = message(CREATE, GUILD, "a", "original");
    let foreign = message(CREATE, "guild-b", "a", "original");
    check(&locked, &source, true, Some(&[]), 0, &[]);
    check(&active, &foreign, true, Some(&[]), 0, &[]);
    // Even a correctly routed guild B frame cannot use guild A's mesh.
    let other = plan(rows("guild-b", 1, "live", &["active"]));
    check(&other, &foreign, true, Some(&[]), 1, &[]);
    check(&active, &source, false, Some(&[]), 1, &[]);
    check(&active, &source, true, None, 1, &[]);
}

#[test]
fn mapped_creates_never_fan_out_again_but_new_reverse_traffic_can() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let source = message(CREATE, GUILD, "a", "original");
    check(&active, &source, true, Some(&[]), 1, &["b", "c"]);

    // Complete snapshots taken when first one, then both copies exist.
    let copies = [("b", "copy-b"), ("c", "copy-c")].map(|(channel, id)| MessageMapping {
        guild_id: GUILD,
        mesh_id: Some(MESH),
        source_channel_id: "a",
        source_message_id: "original",
        target_channel_id: channel,
        target_message_id: id,
    });
    check(&active, &source, true, Some(&copies[..1]), 1, &["c"]);
    check(&active, &source, true, Some(&copies), 1, &[]);
    // Deliberately misclassify these copies as originals to exercise the
    // independent mapping check even when the mock origin gate is passed.
    for copy in &copies {
        let echo = message(
            CREATE,
            GUILD,
            copy.target_channel_id,
            copy.target_message_id,
        );
        check(&active, &echo, true, Some(&copies), 1, &[]);
    }
    let reverse = message(CREATE, GUILD, "b", "new-source");
    check(&active, &reverse, true, Some(&copies), 1, &["a", "c"]);
    for wire in ["MESSAGE_UPDATE", "MESSAGE_DELETE"] {
        // An unmapped ID would fan out if passed through the create path.
        let other = message(wire, GUILD, "b", "new-source");
        check(&active, &other, true, Some(&copies), 1, &[]);
    }
}
