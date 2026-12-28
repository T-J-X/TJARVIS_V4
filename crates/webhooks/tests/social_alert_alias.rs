//! Synthetic Social Alerts attempts. Only the scope check and public projection
//! belong to the alias manager. A match conveys no authority to send.
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId, WebhookAliasScope};

const MODULE: &str = "social-alerts";

// The caller pins this selection independently of the alias returned on retry.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Subscription {
    id: &'static str,
    guild: &'static str,
    alias: &'static str,
    channel: &'static str,
    provider_ref: &'static str,
}

const PINNED: Subscription = Subscription {
    id: "subscription-01",
    guild: "guild-east",
    alias: "alias-03",
    channel: "updates",
    provider_ref: "ref-07",
};

fn feed_alias() -> WebhookAlias {
    WebhookAlias::new(
        WebhookAliasId::new("alias-03"),
        "guild-east",
        "Social Feed",
        "ref-07",
        "updates",
        WebhookAliasScope::as_rule(
            vec![MODULE.into()],
            vec!["updates".into(), "announcements".into()],
        ),
        true,
    )
}

impl Subscription {
    // Each attempt supplies a fresh subscription and all results of its exact
    // alias lookup. Reject ambiguity before filtering out unsuitable rows.
    fn still_matches(self, current: Option<Self>, rows: &[&WebhookAlias]) -> bool {
        let [alias] = rows else {
            return false;
        };
        current == Some(self)
            && alias.matches_delivery_scope(self.guild, self.alias, MODULE, self.channel)
            && alias.provider_ref_id == self.provider_ref
    }
}

#[test]
fn retry_keeps_the_original_subscription_and_destination() {
    let mut alias = feed_alias();
    assert!(PINNED.still_matches(Some(PINNED), &[&alias]));
    assert!(!PINNED.still_matches(None, &[&alias]));

    let replacement = Subscription {
        id: "subscription-02",
        ..PINNED
    };
    assert!(!PINNED.still_matches(Some(replacement), &[&alias]));

    // Both targets are on the allowlist. Even a consistent move of both
    // records cannot redirect the earlier attempt to the new destination.
    let moved = Subscription {
        channel: "announcements",
        ..PINNED
    };
    alias.target_channel_id = moved.channel.into();
    assert!(!PINNED.still_matches(Some(PINNED), &[&alias]));
    assert!(!PINNED.still_matches(Some(moved), &[&alias]));
    assert!(moved.still_matches(Some(moved), &[&alias]));
}

#[test]
fn a_public_provider_ref_can_change_while_delivery_scope_still_matches() {
    let mut alias = feed_alias();
    let original = alias.to_public();
    assert_eq!(original.provider_ref_id, PINNED.provider_ref);
    assert!(!original.has_secret_ref && !original.has_token_ref);
    assert!(PINNED.still_matches(Some(PINNED), &[&alias]));

    // These opaque public labels provide no evidence of provider identity.
    alias.provider_ref_id = "ref-08".into();
    assert_eq!(alias.to_public().provider_ref_id, "ref-08");
    assert!(alias.matches_delivery_scope(PINNED.guild, PINNED.alias, MODULE, PINNED.channel));
    assert!(!PINNED.still_matches(Some(PINNED), &[&alias]));
}

#[test]
fn revoked_or_ambiguous_aliases_cannot_reuse_a_previous_match() {
    let original = feed_alias();
    let retry = |rows: &[&WebhookAlias]| PINNED.still_matches(Some(PINNED), rows);
    assert!(retry(&[&original]));
    assert!(!retry(&[]));
    assert!(!retry(&[&original, &original]));

    let mut disabled = original.clone();
    disabled.enabled = false;
    assert!(!retry(&[&disabled]));
    assert!(!retry(&[&original, &disabled]));
    assert!(!retry(&[&disabled, &original]));

    // A matching brand and provider reference cannot substitute for the pin.
    let mut changed = original.clone();
    changed.guild_id = "guild-west".into();
    assert!(!retry(&[&changed]));
    let mut changed = original.clone();
    changed.id = WebhookAliasId::new("alias-04");
    assert!(!retry(&[&changed]));
    let mut changed = original.clone();
    changed.scope = WebhookAliasScope::with_module_and_channel("events", PINNED.channel);
    assert!(!retry(&[&changed]));
}
