//! Synthetic originals and retained copy addresses only.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::translations::{
    channel_preview::{ChannelInventory, ChannelRead, MeshRead},
    language_check::{CheckContext, LanguageCheck, LanguageInventory, ReportedDirection},
    replies::{preview_mesh_reply, MeshReplyRead, ReplyObservation},
    single_route::{DisplayMode, RouteMapping, RouteSnapshot},
    MeshNode, MeshTarget, MessageCreate, MessageMapping,
};

const GUILD: &str = "guild-a";
const MESH: &str = "mesh-a";
const REPLY: MessageCreate<'static> = MessageCreate {
    guild_id: GUILD,
    channel_id: "english",
    message_id: "reply",
};
const PARENT: MessageCreate<'static> = MessageCreate {
    message_id: "original",
    ..REPLY
};
const COPY: MessageMapping<'static> = MessageMapping {
    guild_id: GUILD,
    mesh_id: Some(MESH),
    source_channel_id: PARENT.channel_id,
    source_message_id: PARENT.message_id,
    target_channel_id: "french",
    target_message_id: "copy-fr",
};
const SIBLING: MessageMapping<'static> = MessageMapping {
    target_channel_id: "german",
    target_message_id: "copy-de",
    ..COPY
};

fn nodes() -> [MeshNode<'static>; 3] {
    [("english", "en"), ("french", "fr"), ("german", "de")].map(|(channel_id, language)| MeshNode {
        guild_id: GUILD,
        mesh_id: MESH,
        channel_id,
        language,
        enabled: true,
    })
}

fn channels() -> [ChannelRead<'static>; 3] {
    nodes().map(|node| ChannelRead {
        guild_id: GUILD,
        channel_id: node.channel_id,
        as_of: UNIX_EPOCH,
        visible: Some(true),
    })
}

fn inventory<'a>(channels: &'a [ChannelRead<'a>]) -> ChannelInventory<'a> {
    ChannelInventory {
        guild_id: GUILD,
        as_of: UNIX_EPOCH,
        channels,
    }
}

fn mesh(mapping: MessageMapping<'static>) -> RouteMapping<'static> {
    RouteMapping {
        route_id: None,
        mapping,
    }
}

fn route(id: &'static str, mapping: MessageMapping<'static>) -> RouteMapping<'static> {
    RouteMapping {
        route_id: Some(id),
        mapping: MessageMapping {
            mesh_id: None,
            ..mapping
        },
    }
}

fn observation(destination: &str) -> ReplyObservation<'static> {
    let candidate = RouteSnapshot::new(GUILD, &[mesh(COPY)])
        .unwrap()
        .plan_mesh_create(GUILD, MESH, true, REPLY, &nodes())
        .unwrap()
        .into_iter()
        .find(|target| target.target_channel_id == destination)
        .unwrap();
    ReplyObservation {
        as_of: UNIX_EPOCH,
        candidate,
        parent: PARENT,
        origins_confirmed: true,
        authorized: true,
    }
}

fn available(
    selected: MeshTarget<'static>,
    evidence: Option<&[ReplyObservation<'static>]>,
    rows: &[RouteMapping<'static>],
) -> bool {
    let nodes = nodes();
    let read = MeshReplyRead::new(GUILD, MESH, UNIX_EPOCH, &nodes, rows).unwrap();
    preview_mesh_reply(
        GUILD,
        UNIX_EPOCH,
        selected,
        true,
        evidence,
        Some(&read),
        Some(inventory(&channels())),
    )
    .is_some()
}

#[test]
fn display_comparison_rechecks_the_message_and_instant_before_alias_lookup() {
    let nodes = nodes();
    let rows = [mesh(COPY), mesh(SIBLING)];
    let mappings = RouteSnapshot::new(GUILD, &rows).unwrap();
    let proof = observation("french");
    let read = MeshReplyRead::new(GUILD, MESH, UNIX_EPOCH, &nodes, &rows).unwrap();
    let french = preview_mesh_reply(
        GUILD,
        UNIX_EPOCH,
        proof.candidate,
        true,
        Some(&[proof]),
        Some(&read),
        Some(inventory(&channels())),
    )
    .unwrap();
    let native = DisplayMode::WebhookNative { alias_id: "fr" };
    for (as_of, message) in [
        (UNIX_EPOCH, REPLY),
        (UNIX_EPOCH + Duration::from_secs(1), REPLY),
        (
            UNIX_EPOCH,
            MessageCreate {
                message_id: "different",
                ..REPLY
            },
        ),
    ] {
        let current = CheckContext {
            guild_id: GUILD,
            provider_ref: "fixture",
            draft_ref: "draft",
            as_of,
        };
        let channel_rows = channels().map(|row| ChannelRead { as_of, ..row });
        let checks = LanguageCheck::for_mesh(
            current,
            message,
            true,
            Some(MeshRead {
                mesh_id: MESH,
                as_of,
                nodes: &nodes,
                mappings: &mappings,
            }),
            Some(ChannelInventory {
                guild_id: GUILD,
                as_of,
                channels: &channel_rows,
            }),
        )
        .unwrap();
        let directions = ["fr", "de"].map(|target| ReportedDirection {
            context: current,
            source: "en",
            target,
        });
        let languages = LanguageInventory::from_complete(current, &directions).unwrap();
        let withheld = |candidate: LanguageCheck<'_>| {
            candidate.compare_mesh_reply(
                current,
                Some(&languages),
                native,
                &french,
                COPY,
                |_, _, _, _| panic!("withheld reply reached alias lookup"),
            )
        };
        let selected = checks[1].unwrap();
        assert_eq!(withheld(checks[2].unwrap()), None);
        if as_of != UNIX_EPOCH || message.message_id != REPLY.message_id {
            assert_eq!(withheld(selected), None);
            continue;
        }
        let embedded = DisplayMode::Embedded;
        let formatted = selected
            .with_mesh_display(
                current,
                Some(&languages),
                embedded,
                |_, _, _, _| unreachable!(),
            )
            .unwrap();
        assert_eq!(withheld(formatted), None);
        assert_eq!(
            selected.compare_mesh_reply(
                current,
                None,
                native,
                &french,
                COPY,
                |_, _, _, _| unreachable!()
            ),
            None
        );
        let changed = CheckContext {
            draft_ref: "edited",
            ..current
        };
        assert_eq!(
            selected.compare_mesh_reply(
                changed,
                Some(&languages),
                native,
                &french,
                COPY,
                |_, _, _, _| unreachable!()
            ),
            None
        );
        for (address, expected) in [(COPY, true), (SIBLING, false)] {
            assert_eq!(
                selected.compare_mesh_reply(
                    current,
                    Some(&languages),
                    embedded,
                    &french,
                    address,
                    |_, _, _, _| unreachable!()
                ),
                Some(expected)
            );
            for granted in [true, false] {
                assert_eq!(
                    selected.compare_mesh_reply(
                        current,
                        Some(&languages),
                        native,
                        &french,
                        address,
                        |guild, alias, module, channel| {
                            assert_eq!(
                                (guild, alias, module, channel),
                                (GUILD, "fr", "translations-and-language-mesh", "french")
                            );
                            granted
                        }
                    ),
                    granted.then_some(expected)
                );
            }
        }
    }
}

#[test]
fn each_destination_matches_only_its_own_parent_copy_in_either_order() {
    let other = MessageMapping {
        source_message_id: "neighbor",
        target_message_id: "neighbor-fr",
        ..COPY
    };
    let rows = [
        mesh(COPY),
        mesh(SIBLING),
        mesh(other),
        mesh(MessageMapping {
            mesh_id: Some("other-mesh"),
            target_message_id: "other-fr",
            ..COPY
        }),
        route(
            "direct",
            MessageMapping {
                target_message_id: "direct-fr",
                ..COPY
            },
        ),
    ];
    let nodes = nodes();
    let mut reversed = rows;
    reversed.reverse();
    for rows in [rows, reversed] {
        let read = MeshReplyRead::new(GUILD, MESH, UNIX_EPOCH, &nodes, &rows).unwrap();
        assert_eq!(format!("{read:?}"), "MeshReplyRead([redacted])");
        for (expected, wrong) in [(COPY, SIBLING), (SIBLING, COPY)] {
            let proof = observation(expected.target_channel_id);
            let selected = proof.candidate;
            let result = preview_mesh_reply(
                GUILD,
                UNIX_EPOCH,
                selected,
                true,
                Some(&[proof]),
                Some(&read),
                Some(inventory(&channels())),
            )
            .unwrap();
            assert!(result.matches(selected, expected));
            assert!(!result.matches(selected, wrong));
            assert!(!result.matches(
                selected,
                MessageMapping {
                    target_message_id: wrong.target_message_id,
                    ..expected
                }
            ));
            assert!(!result.matches(observation(wrong.target_channel_id).candidate, expected));
            assert_eq!(format!("{result:?}"), "ReplyPreview([redacted])");
        }
    }
}

#[test]
fn refreshing_a_replaced_copy_requires_a_new_reply_observation() {
    let earlier = observation("french");
    let selected = earlier.candidate;
    let now = UNIX_EPOCH + Duration::from_secs(30);
    let replacement = MessageMapping {
        target_message_id: "new-fr",
        ..COPY
    };
    let nodes = nodes();
    let read = MeshReplyRead::new(
        GUILD,
        MESH,
        now,
        &nodes,
        &[mesh(replacement), mesh(SIBLING)],
    )
    .unwrap();
    let visible = channels().map(|channel| ChannelRead {
        as_of: now,
        ..channel
    });
    let retry = |relationship| {
        preview_mesh_reply(
            GUILD,
            now,
            selected,
            true,
            Some(&[relationship]),
            Some(&read),
            Some(ChannelInventory {
                as_of: now,
                ..inventory(&visible)
            }),
        )
    };
    assert!(retry(earlier).is_none());
    let result = retry(ReplyObservation {
        as_of: now,
        ..earlier
    })
    .unwrap();
    assert!(result.matches(selected, replacement));
    assert!(!result.matches(selected, COPY));
    assert!(!result.matches(selected, SIBLING));
}

#[test]
fn no_substitution_for_an_absent_or_misbound_copy_and_no_replay() {
    let proof = observation("french");
    let inspect = |rows: &[RouteMapping<'static>]| available(proof.candidate, Some(&[proof]), rows);
    assert!(!inspect(&[]));
    for row in [
        mesh(MessageMapping {
            target_channel_id: "german",
            ..COPY
        }),
        mesh(MessageMapping {
            source_channel_id: "german",
            ..COPY
        }),
        mesh(MessageMapping {
            source_message_id: "another",
            ..COPY
        }),
        mesh(MessageMapping {
            mesh_id: Some("another"),
            ..COPY
        }),
        route(MESH, COPY),
    ] {
        assert!(!inspect(&[row]));
    }
    let delivered = MessageMapping {
        source_message_id: REPLY.message_id,
        target_message_id: "sent",
        ..COPY
    };
    assert!(!inspect(&[mesh(COPY), mesh(delivered)]));
    // A replay on a different destination does not consume this candidate.
    let partial = MessageMapping {
        target_channel_id: SIBLING.target_channel_id,
        ..delivered
    };
    assert!(inspect(&[mesh(COPY), mesh(SIBLING), mesh(partial)]));
    let echo = MessageMapping {
        source_channel_id: "german",
        source_message_id: "another",
        target_channel_id: REPLY.channel_id,
        target_message_id: REPLY.message_id,
        ..COPY
    };
    assert!(!inspect(&[mesh(COPY), route("direct", echo)]));
}

#[test]
fn one_current_authorized_relationship_is_required_for_this_exact_candidate() {
    let proof = observation("french");
    let inspect = |input: Option<&[ReplyObservation<'static>]>| {
        available(proof.candidate, input, &[mesh(COPY)])
    };
    assert!(!inspect(None));
    assert!(!inspect(Some(&[])));
    assert!(!inspect(Some(&[proof, proof])));
    assert!(!inspect(Some(&[proof, observation("german")])));
    for invalid in [
        ReplyObservation {
            authorized: false,
            ..proof
        },
        ReplyObservation {
            origins_confirmed: false,
            ..proof
        },
        ReplyObservation {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..proof
        },
        observation("german"),
        ReplyObservation {
            parent: REPLY,
            ..proof
        },
        ReplyObservation {
            parent: MessageCreate {
                guild_id: "foreign",
                ..PARENT
            },
            ..proof
        },
        ReplyObservation {
            parent: MessageCreate {
                channel_id: "german",
                ..PARENT
            },
            ..proof
        },
    ] {
        assert!(!inspect(Some(&[invalid])));
    }
}

#[test]
fn recheck_intent_visibility_and_current_nodes_without_falling_back_to_a_sibling() {
    let proof = observation("french");
    let nodes = nodes();
    let rows = [mesh(COPY), mesh(SIBLING)];
    let read = MeshReplyRead::new(GUILD, MESH, UNIX_EPOCH, &nodes, &rows).unwrap();
    let sync = channels();
    let inspect = |guild: &str,
                   intent,
                   mesh: Option<&MeshReplyRead<'_>>,
                   inventory: Option<ChannelInventory<'_>>| {
        preview_mesh_reply(
            guild,
            UNIX_EPOCH,
            proof.candidate,
            intent,
            Some(&[proof]),
            mesh,
            inventory,
        )
        .is_some()
    };
    assert!(!inspect(
        "foreign",
        true,
        Some(&read),
        Some(inventory(&sync))
    ));
    assert!(!inspect(GUILD, false, Some(&read), Some(inventory(&sync))));
    assert!(!inspect(GUILD, true, None, Some(inventory(&sync))));
    assert!(!inspect(GUILD, true, Some(&read), None));
    let stale = UNIX_EPOCH + Duration::from_secs(1);
    let old = MeshReplyRead::new(GUILD, MESH, stale, &nodes, &rows).unwrap();
    assert!(!inspect(GUILD, true, Some(&old), Some(inventory(&sync))));
    let mut changed = sync;
    changed[1].as_of = stale;
    assert!(!inspect(
        GUILD,
        true,
        Some(&read),
        Some(inventory(&changed))
    ));
    for index in [0, 1] {
        let mut hidden = sync;
        hidden[index].visible = Some(false);
        assert!(!inspect(GUILD, true, Some(&read), Some(inventory(&hidden))));
        let mut updated = nodes;
        updated[index].enabled = false;
        let disabled = MeshReplyRead::new(GUILD, MESH, UNIX_EPOCH, &updated, &rows).unwrap();
        assert!(!inspect(
            GUILD,
            true,
            Some(&disabled),
            Some(inventory(&sync))
        ));
    }
    let mut updated = nodes;
    updated[1].language = "es";
    let changed = MeshReplyRead::new(GUILD, MESH, UNIX_EPOCH, &updated, &rows).unwrap();
    assert!(!inspect(
        GUILD,
        true,
        Some(&changed),
        Some(inventory(&sync))
    ));
}

#[test]
fn foreign_claims_ambiguity_and_replies_to_chained_copies_invalidate_the_read() {
    let another = MessageMapping {
        target_message_id: "duplicate",
        ..COPY
    };
    let chain = MessageMapping {
        source_channel_id: "german",
        source_message_id: "another",
        target_channel_id: PARENT.channel_id,
        target_message_id: PARENT.message_id,
        ..COPY
    };
    for conflict in [
        mesh(MessageMapping {
            guild_id: "foreign",
            ..SIBLING
        }),
        mesh(another),
        route(MESH, another),
        route("direct", chain),
    ] {
        for rows in [[mesh(COPY), conflict], [conflict, mesh(COPY)]] {
            assert!(MeshReplyRead::new(GUILD, MESH, UNIX_EPOCH, &nodes(), &rows).is_err());
        }
    }
}
