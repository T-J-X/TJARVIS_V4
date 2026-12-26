use tjarvis_webhooks::alias::{
    AliasScopeFilter, SecretRef, WebhookAlias, WebhookAliasId, WebhookAliasPublic,
    WebhookAliasScope, WebhookTokenRef,
};
use tjarvis_webhooks::audit::{WebhookAuditEvent, WebhookAuditEventKind, WEBHOOK_ALIAS_CREATED};

#[test]
fn public_projection_never_exposes_raw_secret_refs() {
    let alias = WebhookAlias::new(
        WebhookAliasId::new("alias-1"),
        "guild-1",
        "Primary Events",
        "provider-evt",
        "channel-events",
        WebhookAliasScope::with_module("events"),
        true,
    )
    .with_secret_ref(SecretRef::new("secret://super-secret-token-value"))
    .with_token_ref(WebhookTokenRef::new("token://ultra-secret-webhook-token"));

    let public_alias = alias.to_public();
    let public_projection = format!("{:?}", public_alias);
    let internal_projection = format!("{:?}", alias);

    assert!(public_alias.has_secret_ref);
    assert!(public_alias.has_token_ref);
    assert!(!public_projection.contains("super-secret-token-value"));
    assert!(!public_projection.contains("ultra-secret-webhook-token"));
    assert!(!internal_projection.contains("super-secret-token-value"));
    assert!(!internal_projection.contains("ultra-secret-webhook-token"));
    assert_eq!(alias.secret_ref.as_ref().unwrap().to_string(), "[redacted]");
    assert_eq!(alias.token_ref.as_ref().unwrap().to_string(), "[redacted]");
}

#[test]
fn public_projection_reports_each_reference_independently() {
    let mut alias = WebhookAlias::new(
        WebhookAliasId::new("alias-2"),
        "guild-2",
        "Ticket Updates",
        "provider-2",
        "channel-2",
        WebhookAliasScope::with_module_and_channel("tickets", "channel-2"),
        false,
    );
    // Presence checks string length only. They do not validate a reference.
    let cases = [
        (None, false),
        (Some(""), false),
        (Some(" "), true),
        (Some("synthetic-reference"), true),
    ];
    for (secret, has_secret_ref) in cases {
        alias.secret_ref = secret.map(SecretRef::new);
        for (token, has_token_ref) in cases {
            alias.token_ref = token.map(WebhookTokenRef::new);
            assert_eq!(
                alias.to_public(),
                WebhookAliasPublic {
                    id: alias.id.clone(),
                    guild_id: alias.guild_id.clone(),
                    alias_name: alias.alias_name.clone(),
                    provider_ref_id: alias.provider_ref_id.clone(),
                    target_channel_id: alias.target_channel_id.clone(),
                    scope: alias.scope.clone(),
                    enabled: alias.enabled,
                    has_secret_ref,
                    has_token_ref,
                }
            );
        }
    }
}

#[test]
fn alias_scope_filtering_is_strict_by_module_and_channel() {
    let global_alias = WebhookAlias::new(
        WebhookAliasId::new("alias-global"),
        "guild-1",
        "Global Alias",
        "provider-global",
        "channel-default",
        WebhookAliasScope::global(),
        true,
    );

    assert!(global_alias.matches_filter(&AliasScopeFilter::for_module("events")));
    assert!(global_alias.matches_filter(&AliasScopeFilter::for_channel("c-events")));
    assert!(
        global_alias.matches_filter(&AliasScopeFilter::for_module_and_channel(
            "events", "c-events"
        ))
    );

    let module_alias = WebhookAlias::new(
        WebhookAliasId::new("alias-events"),
        "guild-1",
        "Events Alias",
        "provider-events",
        "channel-events",
        WebhookAliasScope::with_module("events"),
        true,
    );
    assert!(module_alias.matches_filter(&AliasScopeFilter::for_module("events")));
    assert!(!module_alias.matches_filter(&AliasScopeFilter::for_module("tickets")));

    let channel_alias = WebhookAlias::new(
        WebhookAliasId::new("alias-channel"),
        "guild-1",
        "Channel Alias",
        "provider-channel",
        "channel-mentions",
        WebhookAliasScope::with_channel("c-mentions"),
        true,
    );
    assert!(channel_alias.matches_filter(&AliasScopeFilter::for_channel("c-mentions")));
    assert!(!channel_alias.matches_filter(&AliasScopeFilter::for_channel("c-audit")));

    let scoped_alias = WebhookAlias::new(
        WebhookAliasId::new("alias-both"),
        "guild-1",
        "Scoped Alias",
        "provider-both",
        "channel-events",
        WebhookAliasScope::with_module_and_channel("events", "c-events"),
        true,
    );
    assert!(
        scoped_alias.matches_filter(&AliasScopeFilter::for_module_and_channel(
            "events", "c-events"
        ))
    );
    assert!(
        !scoped_alias.matches_filter(&AliasScopeFilter::for_module_and_channel(
            "events",
            "c-general"
        ))
    );
    assert!(
        !scoped_alias.matches_filter(&AliasScopeFilter::for_module_and_channel(
            "tickets", "c-events"
        ))
    );
}

#[test]
fn audit_event_names_come_from_contract_constants() {
    let audit_event = WebhookAuditEvent::new(
        WebhookAuditEventKind::AliasCreated,
        "guild-1",
        WebhookAliasId::new("alias-1"),
    );
    assert_eq!(audit_event.event_name(), WEBHOOK_ALIAS_CREATED);
}
