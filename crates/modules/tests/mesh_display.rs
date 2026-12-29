//! The display preview receives opaque choices and the real alias scope
//! predicate. No message content, credential, provider or send is involved.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::translations::{
    channel_preview::{ChannelInventory, ChannelRead, MeshRead},
    language_check::{
        CheckContext, DirectionStatus::Listed, LanguageCheck, LanguageInventory, ReportedDirection,
        SourceObservation, TestObservation, TestState,
    },
    single_route::{
        preview_single_routes,
        DisplayMode::{self, Embedded, WebhookNative},
        RouteSnapshot, SingleRoute,
    },
    MeshNode, MessageCreate,
};
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId, WebhookAliasScope};

const GUILD: &str = "example";
const MODULE: &str = "translations-and-language-mesh";
const CONTEXT: CheckContext<'static> = CheckContext {
    guild_id: GUILD,
    provider_ref: "fixture",
    draft_ref: "one",
    as_of: UNIX_EPOCH,
};
const SOURCE: MessageCreate<'static> = MessageCreate {
    guild_id: GUILD,
    channel_id: "from",
    message_id: "message",
};
const NATIVE: DisplayMode<'static> = WebhookNative { alias_id: "relay" };
const PAIR: ReportedDirection<'static> = ReportedDirection {
    context: CONTEXT,
    source: "en",
    target: "fr",
};

fn mesh_nodes() -> [MeshNode<'static>; 3] {
    // Exercise two visible destinations with the same language.
    [("from", "en"), ("first", "fr"), ("second", "fr")].map(|(channel_id, language)| MeshNode {
        guild_id: GUILD,
        mesh_id: "group",
        channel_id,
        language,
        enabled: true,
    })
}

fn samples<'a>(
    mapping: &'a RouteSnapshot<'a>,
    nodes: &'a [MeshNode<'a>; 3],
) -> [LanguageCheck<'a>; 2] {
    let current = nodes.map(|node| ChannelRead {
        guild_id: GUILD,
        channel_id: node.channel_id,
        visible: Some(true),
        as_of: UNIX_EPOCH,
    });
    let selected = LanguageCheck::for_mesh(
        CONTEXT,
        SOURCE,
        true,
        Some(MeshRead {
            mesh_id: "group",
            nodes,
            mappings: mapping,
            as_of: UNIX_EPOCH,
        }),
        Some(ChannelInventory {
            guild_id: GUILD,
            as_of: UNIX_EPOCH,
            channels: &current,
        }),
    )
    .unwrap();
    let [None, Some(one), Some(two)] = selected.as_slice() else {
        panic!("unexpected mesh result")
    };
    [*one, *two]
}

fn inventory() -> LanguageInventory<'static> {
    LanguageInventory::from_complete(CONTEXT, &[PAIR]).unwrap()
}
fn relay() -> WebhookAlias {
    WebhookAlias::new(
        WebhookAliasId::new("relay"),
        GUILD,
        "Relay",
        "fixture",
        "first",
        WebhookAliasScope::with_module_and_channel(MODULE, "first"),
        true,
    )
}
fn no_lookup(_: &str, _: &str, _: &str, _: &str) -> bool {
    panic!("ineligible or embedded preview consulted the manager")
}

#[test]
fn unlisted_ambiguous_or_stale_inputs_cannot_reach_alias_lookup() {
    let mapping = RouteSnapshot::new(GUILD, &[]).unwrap();
    let nodes = mesh_nodes();
    let check = samples(&mapping, &nodes)[0];
    let complete = inventory();
    let reverse = LanguageInventory::from_complete(
        CONTEXT,
        &[ReportedDirection {
            source: "fr",
            target: "en",
            ..PAIR
        }],
    )
    .unwrap();
    for index in [None, Some(&reverse)] {
        assert!(check
            .with_mesh_display(CONTEXT, index, NATIVE, no_lookup)
            .is_none());
        assert!(check
            .with_mesh_display(CONTEXT, index, Embedded, no_lookup)
            .is_none());
    }
    for context in [
        CheckContext {
            guild_id: "other",
            ..CONTEXT
        },
        CheckContext {
            draft_ref: "two",
            ..CONTEXT
        },
        CheckContext {
            provider_ref: "other",
            ..CONTEXT
        },
        CheckContext {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..CONTEXT
        },
    ] {
        assert!(check
            .with_mesh_display(context, Some(&complete), NATIVE, no_lookup)
            .is_none());
        let other =
            LanguageInventory::from_complete(context, &[ReportedDirection { context, ..PAIR }])
                .unwrap();
        assert!(check
            .with_mesh_display(CONTEXT, Some(&other), NATIVE, no_lookup)
            .is_none());
    }
    for alias_id in ["", "*", "relay ", "relay:2", "relay\n"] {
        assert!(check
            .with_mesh_display(
                CONTEXT,
                Some(&complete),
                WebhookNative { alias_id },
                no_lookup
            )
            .is_none());
    }
}

#[test]
fn even_a_global_alias_requires_one_enabled_row_for_the_exact_target() {
    let mapping = RouteSnapshot::new(GUILD, &[]).unwrap();
    let nodes = mesh_nodes();
    let [one, two] = samples(&mapping, &nodes);
    let available = |check: LanguageCheck<'_>, rows: &[&WebhookAlias]| {
        check
            .with_mesh_display(
                CONTEXT,
                Some(&inventory()),
                NATIVE,
                |guild, id, module, channel| {
                    assert_eq!((guild, id, module), (GUILD, "relay", MODULE));
                    let [item] = rows else { return false };
                    item.matches_delivery_scope(guild, id, module, channel)
                },
            )
            .is_some()
    };
    let normal = relay();
    let global = WebhookAlias {
        scope: WebhookAliasScope::global(),
        ..relay()
    };
    for alias in [&normal, &global] {
        assert!(available(one, &[alias]));
        assert!(!available(two, &[alias]));
    }
    assert!(!available(one, &[]));
    for denied in [
        WebhookAlias {
            guild_id: "another".into(),
            ..relay()
        },
        WebhookAlias {
            id: WebhookAliasId::new("other"),
            ..relay()
        },
        WebhookAlias {
            enabled: false,
            ..relay()
        },
        WebhookAlias {
            scope: WebhookAliasScope::with_module("events"),
            ..relay()
        },
        WebhookAlias {
            scope: WebhookAliasScope::with_channel("second"),
            ..relay()
        },
        WebhookAlias {
            scope: WebhookAliasScope::global(),
            target_channel_id: "second".into(),
            ..relay()
        },
    ] {
        assert!(!available(one, &[&denied]));
        assert!(!available(one, &[&normal, &denied]));
    }
}

#[test]
fn a_mesh_candidate_cannot_consume_a_source_report_even_with_a_matching_label() {
    let mapping = RouteSnapshot::new(GUILD, &[]).unwrap();
    let nodes = mesh_nodes();
    let inventory = inventory();
    for raw in samples(&mapping, &nodes) {
        let displayed = raw
            .with_mesh_display(CONTEXT, Some(&inventory), Embedded, no_lookup)
            .unwrap();
        for check in [raw, displayed] {
            let report = SourceObservation {
                check,
                source: PAIR.source,
            };
            assert!(check
                .with_detected_source(CONTEXT, Some(&[report]))
                .is_none());
        }
    }
}

#[test]
fn two_embedded_destinations_with_the_same_language_have_separate_results() {
    let inventory = inventory();
    let mapping = RouteSnapshot::new(GUILD, &[]).unwrap();
    let nodes = mesh_nodes();
    let [first, second] = samples(&mapping, &nodes).map(|check| {
        check
            .with_mesh_display(CONTEXT, Some(&inventory), Embedded, no_lookup)
            .unwrap()
    });
    let evidence = [TestObservation {
        check: first,
        passed: true,
    }];
    assert_eq!(
        first.diagnose(CONTEXT, Some(&inventory), Some(&evidence)),
        Listed(TestState::Passed)
    );
    assert_eq!(
        second.diagnose(CONTEXT, Some(&inventory), Some(&evidence)),
        Listed(TestState::Refresh)
    );
}

#[test]
fn a_mesh_test_belongs_to_its_selected_display_and_alias_only() {
    let inventory = inventory();
    let mapping = RouteSnapshot::new(GUILD, &[]).unwrap();
    let nodes = mesh_nodes();
    let [one, two] = samples(&mapping, &nodes);
    let choice = |id| {
        one.with_mesh_display(
            CONTEXT,
            Some(&inventory),
            WebhookNative { alias_id: id },
            |guild, alias, module, channel| {
                let row = WebhookAlias {
                    id: WebhookAliasId::new(id),
                    ..relay()
                };
                row.matches_delivery_scope(guild, alias, module, channel)
            },
        )
        .unwrap()
    };
    let first = choice("relay");
    let evidence = [TestObservation {
        check: first,
        passed: true,
    }];
    let diagnose =
        |check: LanguageCheck<'_>| check.diagnose(CONTEXT, Some(&inventory), Some(&evidence));
    assert_eq!(diagnose(first), Listed(TestState::Passed));
    let embedded = one
        .with_mesh_display(CONTEXT, Some(&inventory), Embedded, no_lookup)
        .unwrap();
    for different in [one, two, embedded, choice("other")] {
        assert_eq!(diagnose(different), Listed(TestState::Refresh));
    }
    assert!(first
        .with_mesh_display(CONTEXT, Some(&inventory), NATIVE, no_lookup)
        .is_none());
    assert_eq!(format!("{first:?}"), "LanguageCheck([redacted])");

    let route = SingleRoute {
        guild_id: GUILD,
        route_id: "group",
        source_channel_id: "from",
        target_channel_id: "first",
        source_language: Some("en"),
        target_language: "fr",
        display: NATIVE,
        enabled: true,
    };
    let selected = preview_single_routes(
        GUILD,
        true,
        SOURCE,
        &[route],
        Some(&RouteSnapshot::new(GUILD, &[]).unwrap()),
        |guild, id, module, channel| relay().matches_delivery_scope(guild, id, module, channel),
    )
    .unwrap();
    let single = LanguageCheck::for_route(CONTEXT, selected[0]).unwrap();
    assert_eq!(diagnose(single), Listed(TestState::Refresh));
    assert!(single
        .with_mesh_display(CONTEXT, Some(&inventory), NATIVE, no_lookup)
        .is_none());
}

#[test]
fn a_mesh_or_conflicting_alias_read_cannot_supply_the_return_route() {
    let mapping = RouteSnapshot::new(GUILD, &[]).unwrap();
    let nodes = mesh_nodes();
    let [one, _] = samples(&mapping, &nodes);
    let languages = inventory();
    let formatted = one
        .with_mesh_display(
            CONTEXT,
            Some(&languages),
            NATIVE,
            |guild, id, module, channel| relay().matches_delivery_scope(guild, id, module, channel),
        )
        .unwrap();

    // Both checks must individually pass the real alias manager. A stale
    // second read may have moved the original alias to another channel.
    let select = |back, alias_id| {
        let (from, to, source, target, route_id, message_id) = if back {
            ("first", "from", "fr", "en", "return", "another")
        } else {
            ("from", "first", "en", "fr", "outward", SOURCE.message_id)
        };
        let alias = WebhookAlias::new(
            WebhookAliasId::new(alias_id),
            GUILD,
            "Test",
            "fixture",
            to,
            WebhookAliasScope::with_module_and_channel(MODULE, to),
            true,
        );
        let route = SingleRoute {
            guild_id: GUILD,
            route_id,
            source_channel_id: from,
            target_channel_id: to,
            source_language: Some(source),
            target_language: target,
            display: WebhookNative { alias_id },
            enabled: true,
        };
        let message = MessageCreate {
            guild_id: GUILD,
            channel_id: from,
            message_id,
        };
        let choice = preview_single_routes(
            GUILD,
            true,
            message,
            &[route],
            Some(&mapping),
            |g, id, m, c| alias.matches_delivery_scope(g, id, m, c),
        )
        .unwrap();
        LanguageCheck::for_route(CONTEXT, choice[0]).unwrap()
    };
    let out = select(false, "relay");
    let back = select(true, "return-relay");
    let moved = select(true, "relay");
    let compare = |a: LanguageCheck<'_>, b| {
        a.compare_return(b, CONTEXT, Some(&languages), Some(&[]), Some(&[]))
    };
    assert!(compare(out, back).is_some());
    assert!(compare(out, moved).is_none());
    assert!(compare(back, formatted).is_none());
    assert!(compare(formatted, back).is_none());
}
