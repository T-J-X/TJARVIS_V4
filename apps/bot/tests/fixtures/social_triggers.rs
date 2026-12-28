//! Synthetic subscriptions only. Neither a membership callback nor a sync
//! plan represents an external feed, provider credential or delivery.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    exercise, frame, json, plan, rows, scoped, Excluded, InvalidScope, ModuleSettingRow,
    RuntimeConfigInputs, Subscribed, Unsupported,
};
use tjarvis_discord::gateway::{incremental_plan, GuildSyncTarget};
use tjarvis_modules::social_alerts::{check_destination, ChannelCheck, FeedDestination};
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId, WebhookAliasScope};

const MODULE: &str = "social-alerts";
const MEMBERSHIP: [&str; 2] = ["GUILD_MEMBER_ADD", "GUILD_MEMBER_REMOVE"];

fn settings(guild: &str, wire: &str) -> ModuleSettingRow {
    ModuleSettingRow {
        guild_id: guild.into(),
        module_id: MODULE.into(),
        setting_key: format!("route:{wire}"),
        setting_value: "true".into(),
    }
}

fn membership(guild: &str) -> RuntimeConfigInputs {
    let mut input = rows(guild, 1, "live", &["active"]);
    input.guild_modules.retain(|row| row.module_id == MODULE);
    input.entitlements.retain(|row| row.module_id == MODULE);
    input.module_settings = MEMBERSHIP.map(|wire| settings(guild, wire)).into();
    input
}

#[test]
fn only_current_local_membership_subscriptions_reach_the_mock() {
    let mut input = membership("a");
    let active = plan(input.clone());
    input.entitlements.clear();
    let locked = plan(input);
    let other = plan(membership("b"));
    for wire in MEMBERSHIP {
        let event = frame(wire, json!({"guild_id":"a","user":{"id":"fixture"}}));
        exercise(&active, MODULE, &event, "a", Subscribed);
        exercise(&locked, MODULE, &event, "a", Excluded);
        exercise(&other, MODULE, &event, "b", InvalidScope);
        let mut drifted = active.clone();
        drifted
            .feature_flags
            .remove(&format!("{MODULE}.route:{wire}"));
        exercise(&drifted, MODULE, &event, "a", Excluded);
    }
}

#[test]
fn matching_route_views_cannot_turn_external_or_setup_signals_into_alerts() {
    use GuildSyncTarget::{ScheduledEvents, Webhooks};
    let signals = [
        ("RSS_ITEM_CREATED", Unsupported, None),
        ("TIMER_TICK", Unsupported, None),
        ("WEBHOOKS_UPDATE", Unsupported, Some(Webhooks)),
        ("GUILD_MEMBER_UPDATE", Excluded, None),
        (
            "GUILD_SCHEDULED_EVENT_CREATE",
            Excluded,
            Some(ScheduledEvents),
        ),
        (
            "GUILD_SCHEDULED_EVENT_UPDATE",
            Excluded,
            Some(ScheduledEvents),
        ),
        ("INTERACTION_CREATE", Excluded, None),
        ("MESSAGE_CREATE", Excluded, None),
    ];

    // A requests the routes through the worker. In B the same claims are
    // forged in both views of an otherwise valid deserialized plan.
    let mut input = membership("a");
    let mut forged = plan(membership("b"));
    let entry = &mut forged.compiled_modules[0];
    for (wire, _, _) in signals {
        input.module_settings.push(settings("a", wire));
        let key = format!("{MODULE}.route:{wire}");
        entry.feature_flags.insert(key.clone(), true);
        entry.event_routes.push(wire.into());
        forged.feature_flags.insert(key, true);
        forged.event_routes.insert(wire.into(), vec![MODULE.into()]);
    }
    let requested = plan(input);
    for (local, other) in [(&requested, &forged), (&forged, &requested)] {
        let guild = local.guild_id.as_str();
        let module = &local.compiled_modules[0];
        assert!(module.module_id == MODULE && module.enabled && !module.locked_by_entitlement);
        // A positive control rules out a broken plan suppressing every call.
        exercise(
            local,
            MODULE,
            &scoped("GUILD_MEMBER_ADD", guild),
            guild,
            Subscribed,
        );
        for (wire, expected, sync) in signals {
            let key = format!("{MODULE}.route:{wire}");
            assert!(module.feature_flags[&key] && local.feature_flags[&key]);
            assert_eq!(module.event_routes.iter().filter(|s| *s == wire).count(), 1);
            assert_eq!(local.event_routes[wire], [MODULE]);
            let event = if wire == "WEBHOOKS_UPDATE" {
                frame(wire, json!({"guild_id":guild,"channel_id":"fixture"}))
            } else {
                scoped(wire, guild)
            };
            assert_eq!(
                incremental_plan(guild, &event).map(|p| p.targets),
                sync.map(|target| vec![target])
            );
            assert!(incremental_plan(&other.guild_id, &event).is_none());
            exercise(local, MODULE, &event, guild, expected);
            // Unsupported wires are ignored before tenant selection.
            let foreign = if expected == Unsupported {
                Unsupported
            } else {
                InvalidScope
            };
            exercise(other, MODULE, &event, &other.guild_id, foreign);
        }
    }
}

// The selected destination is pinned independently of the alias returned on retry.
const PIN: FeedDestination<'static> = FeedDestination {
    guild_id: "a",
    alias_id: "relay",
    channel_id: "updates",
};
const CHANNEL: ChannelCheck<'static> = ChannelCheck {
    guild_id: "a",
    channel_id: "updates",
    accessible: true,
    webhook_access: true,
    as_of: UNIX_EPOCH,
};

fn relay() -> WebhookAlias {
    WebhookAlias::new(
        WebhookAliasId::new("relay"),
        "a",
        "fixture",
        "ref-a",
        "updates",
        WebhookAliasScope::as_rule(vec![MODULE.into()], vec!["updates".into(), "other".into()]),
        true,
    )
}

fn inspect(
    guild: &str,
    now: SystemTime,
    channels: &[ChannelCheck<'_>],
    aliases: &[&WebhookAlias],
) -> (bool, usize) {
    let mut lookups = 0;
    let healthy = check_destination(guild, now, PIN, channels, |owner, id, module, channel| {
        lookups += 1;
        assert_eq!(
            (owner, id, module, channel),
            (guild, "relay", MODULE, "updates")
        );
        // Supply every row of the exact lookup, including disabled matches.
        let [alias] = aliases else { return false };
        alias.matches_delivery_scope(owner, id, module, channel)
    });
    (healthy, lookups)
}

#[test]
fn only_current_local_channel_access_reaches_the_alias_manager() {
    let alias = relay();
    let active = plan(membership("a"));
    let later = UNIX_EPOCH + Duration::from_secs(1);
    let fresh = ChannelCheck {
        as_of: later,
        ..CHANNEL
    };
    let retry =
        |channels: &[ChannelCheck<'_>]| inspect(&active.guild_id, later, channels, &[&alias]);
    assert_eq!(retry(&[]), (false, 0));
    assert_eq!(retry(&[CHANNEL]), (false, 0));
    assert_eq!(retry(&[fresh, fresh]), (false, 0));
    let foreign = ChannelCheck {
        guild_id: "b",
        ..fresh
    };
    for wrong in [
        foreign,
        ChannelCheck {
            channel_id: "other",
            ..fresh
        },
        ChannelCheck {
            accessible: false,
            ..fresh
        },
        ChannelCheck {
            webhook_access: false,
            ..fresh
        },
    ] {
        assert_eq!(retry(&[wrong]), (false, 0));
        assert_eq!(retry(&[fresh, wrong]), (false, 0));
    }
    assert_eq!(inspect("b", later, &[foreign], &[&alias]), (false, 0));
    assert_eq!(retry(&[fresh]), (true, 1));
}

#[test]
fn each_attempt_requires_one_enabled_alias_still_bound_to_the_exact_scope() {
    let alias = relay();
    let check = |rows: &[&WebhookAlias]| inspect("a", UNIX_EPOCH, &[CHANNEL], rows);
    assert_eq!(check(&[&alias]), (true, 1));
    assert_eq!(check(&[]), (false, 1));
    assert_eq!(check(&[&alias, &alias]), (false, 1));
    let mut disabled = alias.clone();
    disabled.enabled = false;
    assert_eq!(check(&[&disabled]), (false, 1));
    assert_eq!(check(&[&disabled, &alias]), (false, 1));
    assert_eq!(check(&[&alias, &disabled]), (false, 1));

    let changed = |alter: fn(&mut WebhookAlias)| {
        let mut row = alias.clone();
        alter(&mut row);
        check(&[&row])
    };
    // Both channels are allowed, but only the original destination is pinned.
    assert_eq!(
        changed(|r| r.target_channel_id = "other".into()),
        (false, 1)
    );
    assert_eq!(changed(|r| r.guild_id = "b".into()), (false, 1));
    assert_eq!(
        changed(|r| r.id = WebhookAliasId::new("replacement")),
        (false, 1)
    );
    assert_eq!(
        changed(|r| r.scope = WebhookAliasScope::with_module("events")),
        (false, 1)
    );
    assert_eq!(
        changed(|r| r.scope = WebhookAliasScope::with_channel("other")),
        (false, 1)
    );
}

#[test]
fn a_scope_match_cannot_confirm_a_subscription_or_provider_reference() {
    let mut alias = relay();
    let reference = alias.to_public().provider_ref_id;
    assert_eq!(inspect("a", UNIX_EPOCH, &[CHANNEL], &[&alias]), (true, 1));
    alias.provider_ref_id = "ref-b".into();
    assert!(alias.to_public().provider_ref_id != reference);
    // Neither a subscription ID nor its public provider reference enters this check.
    assert_eq!(inspect("a", UNIX_EPOCH, &[CHANNEL], &[&alias]), (true, 1));

    let mut input = membership("a");
    let config = plan(input.clone());
    input.entitlements.clear();
    let locked = plan(input);
    exercise(
        &locked,
        MODULE,
        &scoped("GUILD_MEMBER_ADD", "a"),
        "a",
        Excluded,
    );
    let update = frame(
        "WEBHOOKS_UPDATE",
        json!({"guild_id":"a","channel_id":"updates"}),
    );
    exercise(&config, MODULE, &update, "a", Unsupported);
    exercise(
        &config,
        MODULE,
        &scoped("RSS_ITEM_CREATED", "a"),
        "a",
        Unsupported,
    );
}
