//! Offline comparison of a route-aware copy index and the current channel sync.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::translations::{
    channel_preview::{
        preview_mesh_channels, ChannelInventory, ChannelRead, MeshRead,
        NodeState::{self, *},
        PreviewIssue::{self, *},
    },
    language_check::{
        CheckContext, DirectionStatus::Listed, LanguageCheck, LanguageInventory, ReportedDirection,
        TestObservation, TestState,
    },
    single_route::{RouteMapping, RouteSnapshot},
    MeshNode, MeshSkip, MessageCreate, MessageMapping,
};

const GUILD: &str = "guild-a";
const MESH: &str = "mesh-a";
const SOURCE: MessageCreate<'static> = MessageCreate {
    guild_id: GUILD,
    channel_id: "one",
    message_id: "original",
};
const COPY: MessageMapping<'static> = MessageMapping {
    guild_id: GUILD,
    mesh_id: Some(MESH),
    source_channel_id: "one",
    source_message_id: "original",
    target_channel_id: "two",
    target_message_id: "copy",
};

fn node(channel_id: &'static str, language: &'static str) -> MeshNode<'static> {
    MeshNode {
        guild_id: GUILD,
        mesh_id: MESH,
        channel_id,
        language,
        enabled: true,
    }
}

fn channel(channel_id: &'static str) -> ChannelRead<'static> {
    ChannelRead {
        guild_id: GUILD,
        as_of: UNIX_EPOCH,
        channel_id,
        visible: Some(true),
    }
}

fn nodes() -> [MeshNode<'static>; 3] {
    // Deliberately different from the plan's channel sort order.
    [node("three", "de"), node("one", "en"), node("two", "fr")]
}

fn channels() -> [ChannelRead<'static>; 3] {
    [channel("one"), channel("two"), channel("three")]
}

fn inventory<'a>(channels: &'a [ChannelRead<'a>]) -> ChannelInventory<'a> {
    ChannelInventory {
        guild_id: GUILD,
        as_of: UNIX_EPOCH,
        channels,
    }
}

fn read<'a>(nodes: &'a [MeshNode<'a>], mappings: &'a RouteSnapshot<'a>) -> MeshRead<'a> {
    MeshRead {
        mesh_id: MESH,
        as_of: UNIX_EPOCH,
        nodes,
        mappings,
    }
}

fn preview(
    source: MessageCreate<'_>,
    nodes: &[MeshNode<'_>],
    sync: &[ChannelRead<'_>],
    copies: &[RouteMapping<'_>],
) -> Result<Vec<NodeState>, PreviewIssue> {
    let mappings = RouteSnapshot::new(GUILD, copies).unwrap();
    preview_mesh_channels(
        GUILD,
        UNIX_EPOCH,
        source,
        true,
        Some(read(nodes, &mappings)),
        Some(inventory(sync)),
    )
}

#[test]
fn saved_order_survives_inventory_reordering_missing_targets_and_partial_visibility() {
    let mut sync = channels();
    let mut mesh = nodes();
    let check =
        |mesh: &[MeshNode<'_>], sync: &[ChannelRead<'_>]| preview(SOURCE, mesh, sync, &[]).unwrap();
    assert_eq!(check(&mesh, &sync), [Candidate, Source, Candidate]);
    sync.reverse();
    assert_eq!(check(&mesh, &sync), [Candidate, Source, Candidate]);
    sync[0] = channel("replacement");
    assert_eq!(check(&mesh, &sync), [Missing, Source, Candidate]);
    sync[0] = channel("Three");
    assert_eq!(check(&mesh, &sync), [Missing, Source, Candidate]);
    sync[0] = channel("three");
    sync[0].visible = None;
    sync[1].visible = Some(false);
    assert_eq!(check(&mesh, &sync), [VisibilityUnknown, Source, NotVisible]);
    mesh[0].enabled = false;
    assert_eq!(check(&mesh, &channels()), [Disabled, Source, Candidate]);
    mesh.reverse();
    assert_eq!(check(&mesh, &channels()), [Candidate, Source, Disabled]);
}

#[test]
fn retry_excludes_only_recorded_copies_and_never_replaces_a_deleted_channel() {
    let copies = [RouteMapping {
        route_id: None,
        mapping: COPY,
    }];
    let mut mesh = nodes();
    let check = |mesh: &[MeshNode<'_>], sync: &[ChannelRead<'_>]| {
        preview(SOURCE, mesh, sync, &copies).unwrap()
    };
    assert_eq!(
        check(&mesh, &channels()),
        [Candidate, Source, AlreadyMapped]
    );
    assert_eq!(
        check(&mesh, &[channel("one"), channel("three")]),
        [Candidate, Source, Missing]
    );
    mesh[0].enabled = false;
    assert_eq!(check(&mesh, &channels()), [Disabled, Source, AlreadyMapped]);
    let echo = MessageCreate {
        channel_id: "two",
        message_id: "copy",
        ..SOURCE
    };
    assert_eq!(
        preview(echo, &mesh, &channels(), &copies),
        Err(Planning(MeshSkip::MappedEcho))
    );

    let single = RouteMapping {
        route_id: Some("one-way"),
        mapping: MessageMapping {
            mesh_id: None,
            ..COPY
        },
    };
    assert_eq!(
        preview(echo, &mesh, &channels(), &[single]),
        Err(Planning(MeshSkip::MappedEcho))
    );
    assert_eq!(
        preview(SOURCE, &mesh, &channels(), &[single]).unwrap(),
        [Disabled, Source, Candidate]
    );
    let conflict = RouteMapping {
        route_id: Some(MESH),
        ..single
    };
    assert_eq!(
        preview(SOURCE, &mesh, &channels(), &[conflict]),
        Err(Planning(MeshSkip::AmbiguousMapping))
    );
}

#[test]
fn no_report_for_unverified_intent_missing_reads_or_mixed_instants() {
    let sync = channels();
    let mesh = nodes();
    let mappings = RouteSnapshot::new(GUILD, &[]).unwrap();
    let now = UNIX_EPOCH;
    let other = now + Duration::from_secs(1);
    let check = |m, c| preview_mesh_channels(GUILD, now, SOURCE, true, m, c);
    assert_eq!(
        preview_mesh_channels(GUILD, now, SOURCE, false, None, None),
        Err(Planning(MeshSkip::MessageContentRequired))
    );
    assert_eq!(check(None, None), Err(RefreshMesh));
    assert_eq!(
        check(Some(read(&mesh, &mappings)), None),
        Err(RefreshChannels)
    );
    assert_eq!(
        check(
            Some(MeshRead {
                as_of: other,
                ..read(&mesh, &mappings)
            }),
            Some(inventory(&sync))
        ),
        Err(RefreshMesh)
    );
    for current in [
        ChannelInventory {
            as_of: other,
            ..inventory(&sync)
        },
        ChannelInventory {
            guild_id: "guild-b",
            ..inventory(&sync)
        },
    ] {
        assert_eq!(
            check(Some(read(&mesh, &mappings)), Some(current)),
            Err(RefreshChannels)
        );
    }
    assert_eq!(
        preview_mesh_channels(
            GUILD,
            other,
            SOURCE,
            true,
            Some(read(&mesh, &mappings)),
            Some(inventory(&sync))
        ),
        Err(RefreshMesh)
    );
}

#[test]
fn one_conflicting_or_stale_row_withholds_the_whole_result() {
    let mut current = channels().to_vec();
    for extra in [
        channel("one"),
        channel("*"),
        channel(""),
        channel("two:three"),
        ChannelRead {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..channel("unused")
        },
        ChannelRead {
            guild_id: "guild-b",
            ..channel("unused")
        },
    ] {
        current.push(extra);
        assert_eq!(
            preview(SOURCE, &nodes(), &current, &[]),
            Err(RefreshChannels)
        );
        current.pop();
    }
    let mut mesh = nodes();
    mesh[2] = mesh[0];
    assert_eq!(
        preview(SOURCE, &mesh, &current, &[]),
        Err(Planning(MeshSkip::DuplicateChannel))
    );
    mesh[2].guild_id = "guild-b";
    assert_eq!(
        preview(SOURCE, &mesh, &current, &[]),
        Err(Planning(MeshSkip::ScopeMismatch))
    );
}

#[test]
fn source_must_be_enabled_and_visible_in_the_same_guild() {
    let mut mesh = nodes();
    let mut sync = channels();
    let unavailable = Err(Planning(MeshSkip::SourceUnavailable));
    assert_eq!(preview(SOURCE, &mesh, &sync[1..], &[]), unavailable);
    for visibility in [None, Some(false)] {
        sync[0].visible = visibility;
        assert_eq!(preview(SOURCE, &mesh, &sync, &[]), unavailable);
    }
    mesh[1].enabled = false;
    assert_eq!(preview(SOURCE, &mesh, &channels(), &[]), unavailable);
    let foreign = MessageCreate {
        guild_id: "guild-b",
        ..SOURCE
    };
    assert_eq!(
        preview(foreign, &nodes(), &channels(), &[]),
        Err(Planning(MeshSkip::ScopeMismatch))
    );
}

#[test]
fn a_missing_or_hidden_source_cannot_disclose_an_echo() {
    let copy = RouteMapping {
        route_id: None,
        mapping: COPY,
    };
    let mappings = RouteSnapshot::new(GUILD, &[copy]).unwrap();
    let echo = MessageCreate {
        channel_id: "two",
        message_id: "copy",
        ..SOURCE
    };
    let plain = MessageCreate {
        message_id: "new",
        ..echo
    };
    let mesh = nodes();
    for source in [echo, plain] {
        let check = |inventory: Option<ChannelInventory<'_>>| {
            preview_mesh_channels(
                GUILD,
                UNIX_EPOCH,
                source,
                true,
                Some(read(&mesh, &mappings)),
                inventory,
            )
        };
        assert_eq!(check(None), Err(RefreshChannels));
        for visibility in [None, Some(false)] {
            let mut sync = channels();
            sync[1].visible = visibility;
            assert_eq!(
                check(Some(inventory(&sync))),
                Err(Planning(MeshSkip::SourceUnavailable))
            );
        }
        let mut stale = channels();
        stale[0].as_of = UNIX_EPOCH + Duration::from_secs(1);
        assert_eq!(check(Some(inventory(&stale))), Err(RefreshChannels));
    }
}

#[test]
fn a_deleted_fourth_node_never_receives_a_replacement_on_retry() {
    let [a, b, c] = nodes();
    let mesh = [a, b, c, node("four", "es")];
    let sync = channels();
    let copies = [RouteMapping {
        route_id: None,
        mapping: COPY,
    }];
    assert_eq!(
        preview(SOURCE, &mesh, &sync, &[]).unwrap(),
        [Candidate, Source, Candidate, Missing]
    );
    assert_eq!(
        preview(SOURCE, &mesh, &sync, &copies).unwrap(),
        [Candidate, Source, AlreadyMapped, Missing]
    );
    let echo = MessageCreate {
        channel_id: "two",
        message_id: "copy",
        ..SOURCE
    };
    assert_eq!(
        preview(echo, &mesh, &sync, &copies),
        Err(Planning(MeshSkip::MappedEcho))
    );
    let mappings = RouteSnapshot::new(GUILD, &copies).unwrap();
    for message in [SOURCE, echo] {
        assert_eq!(
            preview_mesh_channels(
                GUILD,
                UNIX_EPOCH,
                message,
                false,
                Some(read(&mesh, &mappings)),
                Some(inventory(&sync))
            ),
            Err(Planning(MeshSkip::MessageContentRequired))
        );
    }
}

const REVIEW: CheckContext<'static> = CheckContext {
    guild_id: GUILD,
    provider_ref: "example",
    draft_ref: "draft",
    as_of: UNIX_EPOCH,
};

#[test]
fn language_checks_belong_only_to_visible_candidates_after_loop_and_retry_checks() {
    let mesh = nodes();
    let copies = [RouteMapping {
        route_id: None,
        mapping: COPY,
    }];
    let snapshot = RouteSnapshot::new(GUILD, &copies).unwrap();
    let check = |sync: &[ChannelRead<'_>], source, intent| {
        LanguageCheck::for_mesh(
            REVIEW,
            source,
            intent,
            Some(read(&mesh, &snapshot)),
            Some(inventory(sync)),
        )
    };
    assert!(matches!(
        check(&channels(), SOURCE, false),
        Err(Planning(MeshSkip::MessageContentRequired))
    ));
    let echo = MessageCreate {
        channel_id: "two",
        message_id: "copy",
        ..SOURCE
    };
    assert!(matches!(
        check(&channels(), echo, true),
        Err(Planning(MeshSkip::MappedEcho))
    ));
    let mut sync = channels();
    let selected = check(&sync, SOURCE, true).unwrap();
    assert!(selected[0].is_some());
    assert_eq!(selected[1..], [None, None]);
    for visible in [Some(false), None] {
        sync[2].visible = visible;
        assert_eq!(check(&sync, SOURCE, true).unwrap(), [None, None, None]);
    }
    assert_eq!(check(&sync[..2], SOURCE, true).unwrap(), [None, None, None]);
    sync[0].visible = None;
    assert!(matches!(
        check(&sync, SOURCE, true),
        Err(Planning(MeshSkip::SourceUnavailable))
    ));
    let mut disabled = nodes();
    disabled[0].enabled = false;
    let check = LanguageCheck::for_mesh(
        REVIEW,
        SOURCE,
        true,
        Some(read(&disabled, &snapshot)),
        Some(inventory(&channels())),
    )
    .unwrap();
    assert_eq!(check, [None, None, None]);
}

#[test]
fn a_language_test_for_one_mesh_destination_does_not_apply_to_its_sibling() {
    let mut mesh = nodes();
    // Two routes can target the same language but different channels.
    mesh[0].language = "fr";
    let sync = channels();
    let snapshot = RouteSnapshot::new(GUILD, &[]).unwrap();
    let selected = LanguageCheck::for_mesh(
        REVIEW,
        SOURCE,
        true,
        Some(read(&mesh, &snapshot)),
        Some(inventory(&sync)),
    )
    .unwrap();
    let report = LanguageInventory::from_complete(
        REVIEW,
        &[ReportedDirection {
            context: REVIEW,
            source: "en",
            target: "fr",
        }],
    );
    let first = selected[0].unwrap();
    let evidence = [TestObservation {
        check: first,
        passed: true,
    }];
    assert_eq!(
        first.diagnose(REVIEW, report.as_ref(), Some(&evidence)),
        Listed(TestState::Passed)
    );
    assert_eq!(
        selected[2]
            .unwrap()
            .diagnose(REVIEW, report.as_ref(), Some(&evidence)),
        Listed(TestState::Refresh)
    );
}
