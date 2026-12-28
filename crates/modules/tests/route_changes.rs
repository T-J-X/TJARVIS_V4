//! Synthetic addresses only. Current scope cannot establish who sent a
//! stored copy. Origin, access, retention and copy ownership remain external.
use tjarvis_modules::translations::{
    mapped_changes::{ChangeKind, MessageChange},
    single_route::{
        changes::{plan_route_change, RouteCopyTarget},
        preview_single_routes, DisplayMode, RouteMapping, RouteSkip, RouteSnapshot, SingleRoute,
    },
    MessageCreate, MessageMapping,
};
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId, WebhookAliasScope};

const MODULE: &str = "translations-and-language-mesh";
const GUILD: &str = "east";
const ALIAS: &str = "relay";
const CHANGE: MessageChange<'static> = MessageChange {
    guild_id: GUILD,
    channel_id: "in",
    message_id: "original",
    kind: ChangeKind::Update,
};
const FR: SingleRoute<'static> = SingleRoute {
    guild_id: GUILD,
    route_id: "route-fr",
    source_channel_id: CHANGE.channel_id,
    target_channel_id: "out-fr",
    source_language: Some("en"),
    target_language: "fr",
    display: DisplayMode::WebhookNative { alias_id: ALIAS },
    enabled: true,
};
const ES: SingleRoute<'static> = SingleRoute {
    route_id: "route-es",
    target_channel_id: "out-es",
    target_language: "es",
    ..FR
};

const REPLACEMENT: SingleRoute<'static> = SingleRoute {
    route_id: "new-fr",
    ..FR
};

fn snapshot() -> RouteSnapshot<'static> {
    let mapped = |route: SingleRoute<'static>, target_message_id: &'static str| RouteMapping {
        route_id: Some(route.route_id),
        mapping: MessageMapping {
            guild_id: GUILD,
            mesh_id: None,
            source_channel_id: CHANGE.channel_id,
            source_message_id: CHANGE.message_id,
            target_channel_id: route.target_channel_id,
            target_message_id,
        },
    };
    let french = mapped(FR, "copy-fr");
    let mesh = RouteMapping {
        route_id: None,
        mapping: MessageMapping {
            mesh_id: Some("mesh"),
            target_message_id: "mesh-fr",
            ..french.mapping
        },
    };
    // Only the neighboring original has a copy on the replacement route.
    let mut neighbor = mapped(REPLACEMENT, "copy-fr-2");
    neighbor.mapping.source_message_id = "original-2";
    RouteSnapshot::new(GUILD, &[neighbor, french, mesh, mapped(ES, "copy-es")]).unwrap()
}

fn relay() -> WebhookAlias {
    // Both destinations pass discovery. Only one is the alias's actual target.
    let mut scope = WebhookAliasScope::with_module_and_channel(MODULE, FR.target_channel_id);
    scope.channel_scope.insert(ES.target_channel_id.into());
    WebhookAlias::new(
        WebhookAliasId::new(ALIAS),
        GUILD,
        "Synthetic relay",
        "fixture-ref",
        FR.target_channel_id,
        scope,
        true,
    )
}

#[test]
fn a_denied_native_route_does_not_hide_a_different_recorded_copy() {
    let current = snapshot();
    let alias = relay();
    for kind in [ChangeKind::Update, ChangeKind::Delete] {
        let mut expected = [ES.target_channel_id, FR.target_channel_id].into_iter();
        let targets = plan_route_change(
            GUILD,
            true,
            MessageChange { kind, ..CHANGE },
            &[FR, ES],
            Some(&current),
            |guild, id, module, channel| {
                assert_eq!((guild, id, module), (GUILD, ALIAS, MODULE));
                assert_eq!(expected.next(), Some(channel));
                alias.matches_delivery_scope(guild, id, module, channel)
            },
        )
        .unwrap();
        assert!(expected.next().is_none());
        assert_eq!(
            targets,
            [RouteCopyTarget {
                guild_id: GUILD,
                route_id: FR.route_id,
                source_channel_id: CHANGE.channel_id,
                source_message_id: CHANGE.message_id,
                target_channel_id: FR.target_channel_id,
                target_message_id: "copy-fr",
                kind,
            }]
        );
    }
}

#[test]
fn a_recorded_address_never_replaces_a_unique_current_alias_check() {
    let current = snapshot();
    let select = |rows: &[&WebhookAlias]| {
        let mut calls = 0;
        let result = plan_route_change(
            GUILD,
            true,
            CHANGE,
            &[FR],
            Some(&current),
            |guild, id, module, channel| {
                calls += 1;
                // Complete exact lookup, before discarding disabled rows.
                let [alias] = rows else { return false };
                alias.matches_delivery_scope(guild, id, module, channel)
            },
        );
        assert_eq!(calls, 1);
        result.map(|copies| copies.len())
    };
    let valid = relay();
    let disabled = WebhookAlias {
        enabled: false,
        ..relay()
    };
    assert_eq!(select(&[&valid]), Ok(1));
    let denied = Err(RouteSkip::NoTargets);
    assert_eq!(select(&[]), denied);
    assert_eq!(select(&[&valid, &disabled]), denied);
    for alias in [
        disabled,
        WebhookAlias {
            id: WebhookAliasId::new("reassigned"),
            ..relay()
        },
        WebhookAlias {
            guild_id: "west".into(),
            ..relay()
        },
        WebhookAlias {
            target_channel_id: ES.target_channel_id.into(),
            ..relay()
        },
        WebhookAlias {
            scope: WebhookAliasScope::with_module("events"),
            ..relay()
        },
        WebhookAlias {
            scope: WebhookAliasScope::with_channel(ES.target_channel_id),
            ..relay()
        },
    ] {
        assert_eq!(select(&[&alias]), denied);
    }
    assert_eq!(select(&[&valid]), Ok(1));
}

#[test]
fn replacing_a_route_can_preview_a_create_but_cannot_adopt_old_copies() {
    let current = snapshot();
    let source = MessageCreate {
        guild_id: GUILD,
        channel_id: CHANGE.channel_id,
        message_id: CHANGE.message_id,
    };
    let alias = relay();
    let available = preview_single_routes(
        GUILD,
        true,
        source,
        &[REPLACEMENT],
        Some(&current),
        |guild, id, module, channel| alias.matches_delivery_scope(guild, id, module, channel),
    )
    .unwrap();
    assert_eq!(available.len(), 1);
    assert_eq!(available[0].route().route_id, REPLACEMENT.route_id);

    let neighbor = MessageChange {
        message_id: "original-2",
        ..CHANGE
    };
    let recorded = plan_route_change(
        GUILD,
        true,
        neighbor,
        &[REPLACEMENT],
        Some(&current),
        |guild, id, module, channel| alias.matches_delivery_scope(guild, id, module, channel),
    )
    .unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].target_message_id, "copy-fr-2");

    let skip = |change, routes: &[SingleRoute<'_>]| {
        plan_route_change(GUILD, true, change, routes, Some(&current), |_, _, _, _| {
            panic!("ineligible copy reached alias lookup")
        })
        .err()
    };
    assert_eq!(skip(CHANGE, &[REPLACEMENT]), Some(RouteSkip::NoTargets));
    let foreign = MessageChange {
        guild_id: "west",
        ..CHANGE
    };
    assert_eq!(skip(foreign, &[FR]), Some(RouteSkip::ScopeMismatch));
    let moved = SingleRoute {
        target_channel_id: "moved",
        ..FR
    };
    assert_eq!(
        skip(CHANGE, &[ES, moved]),
        Some(RouteSkip::AmbiguousMapping)
    );
    for message_id in ["copy-fr", "mesh-fr"] {
        let echo = MessageChange {
            channel_id: FR.target_channel_id,
            message_id,
            ..CHANGE
        };
        assert_eq!(skip(echo, &[FR]), Some(RouteSkip::MappedEcho));
    }
}
