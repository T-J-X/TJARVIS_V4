//! A gateway change requests a refresh. The destination check needs separate
//! channel evidence. Neither the refresh nor a healthy result sends a log.
use std::time::{Duration, UNIX_EPOCH};

use super::{exercise, frame, json, plan, rows, Unsupported};
use tjarvis_discord::gateway::{incremental_plan, GuildSyncTarget, SyncMode};
use tjarvis_modules::audit::{check_default_log_channel, LogDestination, StaffChannelCheck};

#[test]
fn staff_channel_and_role_changes_require_fresh_checks_without_audit_dispatch() {
    const AUDIT: &str = "activity-and-audit-logging";
    let mut input = rows("guild-a", 1, "live", &["active"]);
    input.entitlements.retain(|row| row.module_id == AUDIT);
    let config = plan(input);
    assert_eq!(config.enabled_modules, [AUDIT]);
    let guild = config.guild_id.as_str();
    let setting = |as_of| LogDestination {
        guild_id: guild,
        enabled: true,
        default_log_channel_id: Some("staff"),
        as_of,
    };
    let confirmed = |as_of| StaffChannelCheck {
        guild_id: guild,
        channel_id: "staff",
        staff_only_confirmed: true,
        postable_confirmed: true,
        as_of,
    };
    let before = UNIX_EPOCH;
    let now = before + Duration::from_secs(1);
    let later = now + Duration::from_secs(1);
    assert!(check_default_log_channel(
        guild,
        before,
        &[setting(before)],
        &[confirmed(before)]
    ));

    // These are independent changes to the same previously healthy setup.
    for (wire, payload, target, drift) in [
        (
            "CHANNEL_UPDATE",
            json!({"guild_id": guild, "id": "staff"}),
            GuildSyncTarget::Channels,
            StaffChannelCheck {
                staff_only_confirmed: false,
                ..confirmed(now)
            },
        ),
        (
            "GUILD_ROLE_UPDATE",
            json!({"guild_id": guild, "role": {"id": "role-a"}}),
            GuildSyncTarget::Roles,
            StaffChannelCheck {
                postable_confirmed: false,
                ..confirmed(now)
            },
        ),
    ] {
        let event = frame(wire, payload);
        // The worker fixture requests every wire, including unsupported ones.
        assert_eq!(config.event_routes[wire], [AUDIT]);
        exercise(&config, AUDIT, &event, guild, Unsupported);
        assert!(incremental_plan("guild-b", &event).is_none());
        let refresh = incremental_plan(guild, &event).unwrap();
        assert_eq!(refresh.guild_id, guild);
        assert_eq!(refresh.sync_mode, SyncMode::Incremental);
        assert_eq!(refresh.targets, [target]);

        let check = |at, evidence: &[StaffChannelCheck<'_>]| {
            check_default_log_channel(&refresh.guild_id, at, &[setting(at)], evidence)
        };
        assert!(!check(now, &[]));
        assert!(!check(now, &[confirmed(before)]));
        assert!(!check(now, &[drift]));
        let foreign = StaffChannelCheck {
            guild_id: "guild-b",
            ..confirmed(now)
        };
        assert!(!check(now, &[foreign]));
        assert!(check(later, &[confirmed(later)]));
    }

    let audit_frame = frame("GUILD_AUDIT_LOG_ENTRY_CREATE", json!({"guild_id": guild}));
    exercise(&config, AUDIT, &audit_frame, guild, Unsupported);
    assert!(incremental_plan(guild, &audit_frame).is_none());
}
