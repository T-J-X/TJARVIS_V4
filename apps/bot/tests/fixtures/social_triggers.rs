//! Synthetic subscriptions only. Neither a membership callback nor a sync
//! plan represents an external feed, provider credential or delivery.
use super::{
    exercise, frame, json, plan, rows, scoped, Excluded, InvalidScope, ModuleSettingRow,
    RuntimeConfigInputs, Subscribed, Unsupported,
};
use tjarvis_discord::gateway::{incremental_plan, GuildSyncTarget};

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
