//! A reminder is an internal job, not a gateway dispatch. Use the actual
//! worker compiler and synthetic channel decisions. No scheduler or claims.
use super::{plan, rows, Capability, CompiledRuntimeConfig};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::events::{
    reminder_retry::{check_reminder, ReminderRow, ReminderTarget},
    EventInstance, EventReminder,
};

const GUILD: &str = "guild-a";
const CHANNEL: &str = "announcements";
const SEND: &[Capability] = &[Capability::DiscordMessagesSend];

#[path = "event_reset_slots.rs"]
mod reset_slots;

fn workshop(now: SystemTime) -> ReminderRow<'static> {
    ReminderRow {
        as_of: now,
        reminder_id: "row-1",
        instance: EventInstance {
            guild_id: GUILD,
            id: "workshop",
            status: "scheduled",
        },
        reminder: EventReminder {
            event_instance_id: "workshop",
            offset_minutes: 15,
            status: "scheduled",
            scheduled_at: UNIX_EPOCH,
            sent_at: None,
            idempotency_key: "event:reminder:workshop:15",
        },
        target_channel_id: Some(CHANNEL),
    }
}

// Only use freshly produced fixture plans. No gateway subscription, view
// grant, display tier or other module's entitlement is evidence of access.
fn channel<'a>(
    config: &'a CompiledRuntimeConfig,
    now: SystemTime,
    capabilities: &[Capability],
) -> Option<ReminderTarget<'a>> {
    channel_for(config, CHANNEL, now, capabilities)
}

fn channel_for<'a>(
    config: &'a CompiledRuntimeConfig,
    channel_id: &'a str,
    now: SystemTime,
    capabilities: &[Capability],
) -> Option<ReminderTarget<'a>> {
    let mut entries = config
        .compiled_modules
        .iter()
        .filter(|entry| entry.module_id == "events");
    let events = entries.next()?;
    assert!(entries.next().is_none());
    Some(ReminderTarget {
        guild_id: &config.guild_id,
        channel_id,
        as_of: now,
        events_enabled: events.enabled,
        entitled: !events.locked_by_entitlement,
        can_send: capabilities.contains(&Capability::DiscordMessagesSend),
        rate_limits_clear: true,
    })
}

#[test]
fn a_pending_reminder_loses_access_before_the_next_row_lookup() {
    let current = plan(rows(GUILD, 1, "live", &["active"]));
    let first = [workshop(UNIX_EPOCH)];
    let job = check_reminder(
        GUILD,
        "row-1",
        UNIX_EPOCH,
        channel(&current, UNIX_EPOCH, SEND),
        |_, _| &first,
    )
    .unwrap();
    let now = UNIX_EPOCH + Duration::from_secs(1);
    let mut other_grants = rows(GUILD, 2, "live", &["active"]);
    other_grants
        .entitlements
        .retain(|entry| entry.module_id != "events");
    let other_grants = plan(other_grants);
    assert!(other_grants
        .entitlement_locked_modules
        .iter()
        .any(|name| name == "events"));
    assert!(!other_grants.enabled_modules.is_empty());
    for blocked in [
        other_grants,
        plan(rows(GUILD, 2, "live", &["expired"])),
        plan(rows(GUILD, 2, "live", &["revoked"])),
        plan(rows(GUILD, 2, "draft", &["active"])),
        plan(rows(GUILD, 2, "disabled", &["active"])),
        plan(rows("guild-b", 2, "live", &["active"])),
    ] {
        assert!(!job.eligible_for_retry(
            GUILD,
            now,
            channel(&blocked, now, SEND),
            |_, _| unreachable!()
        ));
    }

    let active = plan(rows(GUILD, 3, "live", &["active"]));
    let unrelated = &[
        Capability::DiscordEventsManage,
        Capability::DiscordWebhooksManage,
    ];
    assert!(!job.eligible_for_retry(
        GUILD,
        now,
        channel(&active, now, unrelated),
        |_, _| unreachable!()
    ));
    let restored = [workshop(now)];
    assert!(
        job.eligible_for_retry(GUILD, now, channel(&active, now, SEND), |guild, id| {
            assert_eq!((guild, id), (GUILD, "row-1"));
            &restored
        })
    );
}
