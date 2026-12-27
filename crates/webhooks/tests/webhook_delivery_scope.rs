//! Scope matching only. These fixtures do not authorize or perform a send.
use tjarvis_webhooks::{
    AliasScopeFilter, WebhookAlias, WebhookAliasId, WebhookAliasScope, WebhookAliasScopeRule,
};

const GUILD: &str = "guild-east";
const ALIAS: &str = "alias-primary";
const MODULE: &str = "events";
const CHANNEL: &str = "channel-one";
const TRANSLATIONS: &str = "translations-and-language-mesh";
const OTHER_CHANNEL: &str = "channel-two";
const INVALID: [&str; 9] = [
    "",
    " ",
    "*",
    " padded",
    "padded ",
    "bad\0id",
    "bad\nid",
    "bad\u{85}id",
    "\u{a0}id",
];

fn fixture(scope: WebhookAliasScope) -> WebhookAlias {
    WebhookAlias::new(
        WebhookAliasId::new(ALIAS),
        GUILD,
        "Fixture",
        "fixture-ref",
        CHANNEL,
        scope,
        true,
    )
}

#[test]
fn global_scope_still_binds_enabled_alias_to_one_guild_and_target() {
    let mut alias = fixture(WebhookAliasScope::global());
    for enabled in [true, false] {
        alias.enabled = enabled;
        for guild in [GUILD, "guild-west", "GUILD-EAST"] {
            for id in [ALIAS, "alias-secondary", "ALIAS-PRIMARY"] {
                for channel in [CHANNEL, OTHER_CHANNEL, "CHANNEL-ONE"] {
                    assert_eq!(
                        alias.matches_delivery_scope(guild, id, MODULE, channel),
                        enabled && guild == GUILD && id == ALIAS && channel == CHANNEL,
                        "{enabled} {guild} {id} {channel}"
                    );
                }
            }
        }
    }
}

#[test]
fn both_allowlists_apply_and_an_empty_list_relaxes_only_its_own_dimension() {
    for (modules, module_match) in [
        (vec![], true),
        (vec![MODULE.into()], true),
        (vec![TRANSLATIONS.into(), MODULE.into()], true),
        (vec![TRANSLATIONS.into()], false),
        (vec!["EVENTS".into()], false),
    ] {
        for (channels, channel_match) in [
            (vec![], true),
            (vec![CHANNEL.into()], true),
            (vec![OTHER_CHANNEL.into(), CHANNEL.into()], true),
            (vec![OTHER_CHANNEL.into()], false),
            (vec!["CHANNEL-ONE".into()], false),
        ] {
            let alias = fixture(WebhookAliasScope::as_rule(modules.clone(), channels));
            assert_eq!(
                alias.matches_delivery_scope(GUILD, ALIAS, MODULE, CHANNEL),
                module_match && channel_match,
                "{:?}",
                alias.scope
            );
            assert!(!alias.matches_delivery_scope(GUILD, ALIAS, MODULE, OTHER_CHANNEL));
        }
    }
}

#[test]
fn discovery_can_match_partial_filters_or_a_different_target() {
    let rule = WebhookAliasScopeRule::for_module_and_channel(MODULE, OTHER_CHANNEL);
    let alias = fixture(rule.allowed.clone());
    for (module, channel) in [
        (None, None),
        (Some(MODULE), None),
        (None, Some(OTHER_CHANNEL)),
        (Some(MODULE), Some(OTHER_CHANNEL)),
    ] {
        assert!(rule.is_match(module, channel));
        assert!(alias.matches_filter(&AliasScopeFilter::new(module, channel)));
    }
    assert!(!alias.matches_delivery_scope(GUILD, ALIAS, MODULE, OTHER_CHANNEL));
    assert!(!alias.matches_delivery_scope(GUILD, ALIAS, MODULE, CHANNEL));
}

#[test]
fn matching_invalid_identifiers_never_establish_a_delivery_target() {
    for invalid in INVALID {
        let mut alias = fixture(WebhookAliasScope::global());
        assert!(!alias.matches_delivery_scope(GUILD, ALIAS, invalid, CHANNEL));
        alias.guild_id = invalid.into();
        assert!(!alias.matches_delivery_scope(invalid, ALIAS, MODULE, CHANNEL));

        let mut alias = fixture(WebhookAliasScope::global());
        alias.id = WebhookAliasId::new(invalid);
        assert!(!alias.matches_delivery_scope(GUILD, invalid, MODULE, CHANNEL));

        let mut alias = fixture(WebhookAliasScope::global());
        alias.target_channel_id = invalid.into();
        assert!(!alias.matches_delivery_scope(GUILD, ALIAS, MODULE, invalid));
    }
}

#[test]
fn a_malformed_allowlist_cannot_be_treated_as_empty_or_partially_valid() {
    for invalid in INVALID {
        for scope in [
            WebhookAliasScope::with_module(invalid),
            WebhookAliasScope::with_channel(invalid),
            WebhookAliasScope::as_rule(vec![MODULE.into(), invalid.into()], vec![CHANNEL.into()]),
            WebhookAliasScope::as_rule(vec![MODULE.into()], vec![CHANNEL.into(), invalid.into()]),
        ] {
            let alias = fixture(scope);
            assert!(
                !alias.matches_delivery_scope(GUILD, ALIAS, MODULE, CHANNEL),
                "{:?}",
                alias.scope
            );
        }
    }
}

#[test]
fn translations_rechecks_the_selected_destination_after_alias_changes() {
    let mut alias = WebhookAlias::new(
        WebhookAliasId::new("alias-translations"),
        "guild-east",
        "Translation relay",
        "fixture-provider",
        "channel-fr",
        WebhookAliasScope::as_rule(
            vec![TRANSLATIONS.into()],
            vec!["channel-fr".into(), "channel-es".into()],
        ),
        true,
    );
    let selected = alias.to_public();
    let matches = |current: &WebhookAlias, target: &str| {
        current.matches_delivery_scope(
            &selected.guild_id,
            selected.id.as_str(),
            TRANSLATIONS,
            target,
        )
    };
    assert!(matches(&alias, &selected.target_channel_id));
    assert!(!alias.matches_delivery_scope(
        &selected.guild_id,
        selected.id.as_str(),
        MODULE,
        &selected.target_channel_id
    ));
    assert!(!matches(&alias, "channel-es"));

    // A saved route still points at French after the alias is moved to Spanish.
    alias.target_channel_id = "channel-es".into();
    assert!(
        alias.matches_filter(&AliasScopeFilter::for_module_and_channel(
            TRANSLATIONS,
            selected.target_channel_id.as_str()
        ))
    );
    assert!(!matches(&alias, &selected.target_channel_id));
    assert!(matches(&alias, "channel-es"));
    alias.enabled = false;
    assert!(!matches(&alias, "channel-es"));
}
