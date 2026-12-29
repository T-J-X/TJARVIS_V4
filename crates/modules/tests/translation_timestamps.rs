//! The two preview fields and mesh addresses from the shared reset-slots
//! example. No subscription, provider, member timezone or payload is read.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::translations::{
    channel_preview::{ChannelInventory, ChannelRead, MeshRead},
    single_route::{RouteMapping, RouteSnapshot},
    timestamps::{preserves_reset_timestamps, ResetPreview},
    MeshNode, MeshTarget, MessageMapping,
};

const GUILD: &str = "guild-a";

fn examples() -> [ResetPreview<'static>; 2] {
    let a = ResetPreview {
        as_of: UNIX_EPOCH + Duration::from_secs(1_798_934_400),
        target: MeshTarget {
            guild_id: GUILD,
            mesh_id: "mesh-a",
            source_channel_id: "events-a",
            source_message_id: "notice-a",
            source_language: "en",
            target_channel_id: "events-a-fr",
            target_language: "fr",
        },
        event_card: "<t:1798930800:F>",
        reminder: "<t:1798929900:F>",
    };
    let b = ResetPreview {
        target: MeshTarget {
            mesh_id: "mesh-b",
            source_channel_id: "events-b",
            source_message_id: "notice-b",
            target_channel_id: "events-b-fr",
            ..a.target
        },
        event_card: "<t:1798938000:F>",
        reminder: "<t:1798937100:F>",
        ..a
    };
    [a, b]
}

fn check(
    current: ResetPreview<'_>,
    original: ResetPreview<'_>,
    translated: ResetPreview<'_>,
    visible: bool,
    records: &[RouteMapping<'_>],
) -> bool {
    let edge = current.target;
    let nodes = [
        (edge.source_channel_id, "en"),
        (edge.target_channel_id, "fr"),
    ]
    .map(|(channel_id, language)| MeshNode {
        guild_id: GUILD,
        mesh_id: edge.mesh_id,
        channel_id,
        language,
        enabled: true,
    });
    let channels = nodes.map(|node| ChannelRead {
        guild_id: GUILD,
        channel_id: node.channel_id,
        as_of: current.as_of,
        visible: Some(node.channel_id == edge.source_channel_id || visible),
    });
    let snapshot = RouteSnapshot::new(GUILD, records).unwrap();
    preserves_reset_timestamps(
        GUILD,
        current.as_of,
        true,
        original,
        translated,
        Some(MeshRead {
            mesh_id: edge.mesh_id,
            as_of: current.as_of,
            nodes: &nodes,
            mappings: &snapshot,
        }),
        Some(ChannelInventory {
            guild_id: GUILD,
            as_of: current.as_of,
            channels: &channels,
        }),
    )
}

#[test]
fn translated_labels_keep_the_card_and_reminder_for_each_slot_after_an_edit() {
    let [a, b] = examples();
    let edited = ResetPreview {
        event_card: "<t:1798939800:F>",
        reminder: "<t:1798938900:F>",
        ..b
    };
    for (original, other) in [(a, b), (b, a), (edited, b)] {
        let event_card = format!("Début {}.", original.event_card);
        let reminder = format!("Rappel {} avant le début.", original.reminder);
        let translated = ResetPreview {
            event_card: &event_card,
            reminder: &reminder,
            ..original
        };
        let accepts = |candidate| check(original, original, candidate, true, &[]);
        assert!(accepts(translated));
        assert!(!accepts(ResetPreview {
            event_card: other.event_card,
            ..translated
        }));
        assert!(!accepts(ResetPreview {
            reminder: other.reminder,
            ..translated
        }));
        assert!(!accepts(ResetPreview {
            event_card: &reminder,
            reminder: &event_card,
            ..translated
        }));
    }
}

#[test]
fn exactly_one_canonical_full_date_is_required_in_each_plain_view() {
    let [a, _] = examples();
    for invalid in [
        "23:00 UTC",
        "<t:1798930800:R>",
        "<t:1798930800>",
        "<t:1798930800:f>",
        "<t:1798930800:F",
        "<t:01798930800:F>",
        "<t:+1798930800:F>",
        "<t:1798930800.0:F>",
        "<t:1798930800000:F>",
        "<t:1798930800:F><t:1798930800:F>",
        "<t:1798930800:F> <t:broken",
        "`<t:1798930800:F>`",
        "\\<t:1798930800:F>",
    ] {
        let changed = ResetPreview {
            event_card: invalid,
            ..a
        };
        assert!(!check(a, a, changed, true, &[]));
        assert!(!check(a, changed, changed, true, &[]));
    }
    for reminder in ["", "<t:1798929900:R>", "<t:1798929900:F> <t:1798930800:F>"] {
        assert!(!check(a, a, ResetPreview { reminder, ..a }, true, &[]));
    }
}

#[test]
fn unchanged_tokens_cannot_move_to_a_different_or_unavailable_mesh_edge() {
    let [a, b] = examples();
    for target in [
        b.target,
        MeshTarget {
            guild_id: "guild-b",
            ..a.target
        },
        MeshTarget {
            target_channel_id: b.target.target_channel_id,
            ..a.target
        },
        MeshTarget {
            source_message_id: b.target.source_message_id,
            ..a.target
        },
        MeshTarget {
            target_language: "de",
            ..a.target
        },
    ] {
        assert!(!check(a, a, ResetPreview { target, ..a }, true, &[]));
    }
    let stale = ResetPreview {
        as_of: a.as_of - Duration::from_secs(1),
        ..a
    };
    assert!(!check(a, stale, stale, true, &[]));
    assert!(!check(a, a, stale, true, &[]));
    assert!(!check(a, a, a, false, &[]));
    assert!(!check(b, a, a, true, &[]));
    let recorded = RouteMapping {
        route_id: None,
        mapping: MessageMapping {
            guild_id: GUILD,
            mesh_id: Some(a.target.mesh_id),
            source_message_id: a.target.source_message_id,
            source_channel_id: a.target.source_channel_id,
            target_channel_id: a.target.target_channel_id,
            target_message_id: "copy-a",
        },
    };
    assert!(!check(a, a, a, true, &[recorded]));
}
