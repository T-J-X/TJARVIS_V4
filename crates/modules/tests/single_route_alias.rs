//! Synthetic metadata only. A scope match selects a preview and grants no send.
use tjarvis_modules::translations::{
    single_route::{preview_single_routes, DisplayMode, RouteSkip, RouteSnapshot, SingleRoute},
    MessageCreate,
};
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId, WebhookAliasScope};

const MODULE: &str = "translations-and-language-mesh";
const GUILD: &str = "guild-east";
const ALIAS: &str = "alias-relay";
const TARGET: &str = "channel-fr";
const SOURCE: MessageCreate<'static> = MessageCreate {
    guild_id: GUILD,
    channel_id: "channel-en",
    message_id: "original",
};
const FRENCH: SingleRoute<'static> = SingleRoute {
    guild_id: GUILD,
    route_id: "route-fr",
    source_channel_id: SOURCE.channel_id,
    target_channel_id: TARGET,
    source_language: Some("en"),
    target_language: "fr",
    display: DisplayMode::WebhookNative { alias_id: ALIAS },
    enabled: true,
};

fn relay() -> WebhookAlias {
    WebhookAlias::new(
        WebhookAliasId::new(ALIAS),
        GUILD,
        "Synthetic relay",
        "fixture-ref",
        TARGET,
        WebhookAliasScope::with_module_and_channel(MODULE, TARGET),
        true,
    )
}

// Rows represent the complete result of the caller's exact alias lookup.
// Check uniqueness before filtering so a disabled duplicate cannot be hidden.
#[track_caller]
fn check(
    routes: &[SingleRoute<'_>],
    rows: &[&WebhookAlias],
    intent: bool,
    expected: Result<(), RouteSkip>,
) {
    let current = RouteSnapshot::new(GUILD, &[]).unwrap();
    let mut requests = Vec::new();
    let result = preview_single_routes(
        GUILD,
        intent,
        SOURCE,
        routes,
        Some(&current),
        |guild, alias_id, module, channel| {
            assert_eq!((guild, alias_id, module), (GUILD, ALIAS, MODULE));
            requests.push(channel.to_owned());
            let [alias] = rows else {
                return false;
            };
            alias.matches_delivery_scope(guild, alias_id, module, channel)
        },
    );
    // Each fixture route is enabled, unmapped and native. Intent gates lookup.
    let mut targets: Vec<_> = routes.iter().map(|r| r.target_channel_id).collect();
    targets.sort_unstable();
    requests.sort_unstable();
    if intent {
        assert_eq!(requests, targets);
    } else {
        assert!(requests.is_empty());
    }
    let observed = result.map(|previews| {
        assert_eq!(previews.len(), 1);
        let preview = &previews[0];
        let route = preview.route();
        assert_eq!(route.guild_id, GUILD);
        assert_eq!(route.route_id, FRENCH.route_id);
        assert_eq!(route.target_channel_id, TARGET);
        assert_eq!(route.target_language, "fr");
        assert!(matches!(
            route.display,
            DisplayMode::WebhookNative { alias_id: ALIAS }
        ));
        assert!(preview.delivery_key() == "translation:deliver:original:channel-fr:route-fr");
    });
    assert_eq!(observed, expected);
}

#[test]
fn native_preview_requires_intent_and_one_current_enabled_alias() {
    let current = relay();
    let disabled = WebhookAlias {
        enabled: false,
        ..relay()
    };
    check(
        &[FRENCH],
        &[&current],
        false,
        Err(RouteSkip::MessageContentRequired),
    );
    check(&[FRENCH], &[&current], true, Ok(()));
    let lookups: &[&[&WebhookAlias]] = &[
        &[],
        &[&disabled],
        &[&current, &current],
        &[&current, &disabled],
        &[&disabled, &current],
    ];
    for &rows in lookups {
        check(&[FRENCH], rows, true, Err(RouteSkip::NoTargets));
    }
}

#[test]
fn mismatched_or_malformed_scope_never_falls_back_to_embedded() {
    for alias in [
        WebhookAlias {
            id: WebhookAliasId::new("alias-other"),
            ..relay()
        },
        WebhookAlias {
            guild_id: "guild-west".into(),
            ..relay()
        },
        WebhookAlias {
            target_channel_id: "channel-es".into(),
            ..relay()
        },
        WebhookAlias {
            scope: WebhookAliasScope::with_module_and_channel("events", TARGET),
            ..relay()
        },
        WebhookAlias {
            scope: WebhookAliasScope::with_module_and_channel(MODULE, SOURCE.channel_id),
            ..relay()
        },
        WebhookAlias {
            scope: WebhookAliasScope::as_rule(vec![MODULE.into(), "*".into()], vec![TARGET.into()]),
            ..relay()
        },
        WebhookAlias {
            scope: WebhookAliasScope::as_rule(
                vec![MODULE.into()],
                vec![TARGET.into(), " bad".into()],
            ),
            ..relay()
        },
    ] {
        check(&[FRENCH], &[&alias], true, Err(RouteSkip::NoTargets));
    }
}

#[test]
fn a_shared_alias_must_match_each_native_destination() {
    const SPANISH: SingleRoute<'static> = SingleRoute {
        route_id: "route-es",
        target_channel_id: "channel-es",
        target_language: "es",
        ..FRENCH
    };
    // The allowlist names both channels. The resolved alias targets only French.
    let mut alias = relay();
    alias.scope.channel_scope.insert("channel-es".into());
    check(&[SPANISH, FRENCH], &[&alias], true, Ok(()));
    check(&[FRENCH, SPANISH], &[&alias], true, Ok(()));
}
