//! Ensure the dashboard rehearses the actual Rust planner in all 12
//! synthetic cases. The fixture has no message bodies or real identifiers.
use serde_json::{json, Value};
use std::time::UNIX_EPOCH;
use tjarvis_modules::translations::{
    channel_preview::{
        preview_mesh_channels, ChannelInventory, ChannelRead, MeshRead, NodeState, PreviewIssue,
    },
    single_route::{RouteMapping, RouteSnapshot},
    MeshNode, MeshSkip, MessageCreate, MessageMapping,
};

const GUILD: &str = "guild-1111";
const MODULE: &str = "translations-and-language-mesh";
const MESH: &str = "sample-mesh";
const CHANNELS: [(&str, &str); 4] = [
    ("c-1", "en"),
    ("c-2", "fr"),
    ("c-3", "de"),
    ("removed-example", "es"),
];

fn inspect(index: usize, retry: bool, echo: bool, intent: bool) -> Value {
    let now = UNIX_EPOCH;
    let nodes = CHANNELS.map(|(channel_id, language)| MeshNode {
        guild_id: GUILD,
        mesh_id: MESH,
        channel_id,
        language,
        enabled: true,
    });
    let mut visible = nodes[..3]
        .iter()
        .map(|node| ChannelRead {
            guild_id: GUILD,
            channel_id: node.channel_id,
            as_of: now,
            visible: Some(true),
        })
        .collect::<Vec<_>>();
    // The sync order must have no effect on the graph or route cards.
    visible.reverse();
    let selected = nodes[index].channel_id;
    let next = nodes[(index + 1) % visible.len()].channel_id;
    let mapping = RouteMapping {
        route_id: None,
        mapping: MessageMapping {
            guild_id: GUILD,
            mesh_id: Some(MESH),
            source_channel_id: if echo { next } else { selected },
            source_message_id: "original",
            target_channel_id: if echo { selected } else { next },
            target_message_id: "copy",
        },
    };
    let copies = [mapping];
    let snapshot = RouteSnapshot::new(GUILD, if retry || echo { &copies } else { &[] }).unwrap();
    let message = MessageCreate {
        guild_id: GUILD,
        channel_id: selected,
        message_id: if echo { "copy" } else { "original" },
    };
    let plan = preview_mesh_channels(
        GUILD,
        now,
        message,
        intent,
        Some(MeshRead {
            mesh_id: MESH,
            nodes: &nodes,
            mappings: &snapshot,
            as_of: now,
        }),
        Some(ChannelInventory {
            guild_id: GUILD,
            channels: &visible,
            as_of: now,
        }),
    );
    match plan {
        Err(PreviewIssue::Planning(MeshSkip::MappedEcho)) if echo => json!("mapped_echo"),
        Err(PreviewIssue::Planning(MeshSkip::MessageContentRequired)) if !intent => {
            json!("message_content_required")
        }
        Ok(states) if !echo && intent => {
            assert_eq!(states.len(), nodes.len());
            assert_eq!(states[index], NodeState::Source);
            assert_eq!(states[3], NodeState::Missing);
            assert_eq!(
                states
                    .iter()
                    .filter(|&&item| item == NodeState::Candidate)
                    .count(),
                if retry { 1 } else { 2 }
            );
            json!(states
                .into_iter()
                .map(|state| match state {
                    NodeState::Source => "source",
                    NodeState::Candidate => "candidate",
                    NodeState::AlreadyMapped => "recorded",
                    NodeState::Missing => "missing",
                    _ => panic!("unexpected state in the read-only example"),
                })
                .collect::<Vec<_>>())
        }
        _ => panic!("unexpected mesh selection"),
    }
}

#[test]
fn the_three_sample_sources_match_rust_for_new_retry_echo_and_missing_intent() {
    let nodes = CHANNELS
        .map(|(channel_id, language)| json!({ "channel_id": channel_id, "language": language }));
    let sources = (0..3)
        .map(|index| {
            json!({
                "channel_id": CHANNELS[index].0,
                "original": inspect(index, false, false, true),
                "retry": inspect(index, true, false, true),
                "echo": inspect(index, false, true, true),
                "no_intent": inspect(index, false, false, false),
            })
        })
        .collect::<Vec<_>>();
    let expected =
        json!({ "guild_id": GUILD, "module_id": MODULE, "nodes": nodes, "sources": sources });
    let supplied: Value = serde_json::from_str(include_str!(
        "../../dashboard/app/lib/translation-mesh.sample.json"
    ))
    .unwrap();
    assert_eq!(supplied, expected);
}
