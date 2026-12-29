//! A gateway change requests a refresh. The destination check needs separate
//! channel evidence. Neither the refresh nor a healthy result sends a log.
use std::time::{Duration, UNIX_EPOCH};

use super::{exercise, frame, json, plan, rows, Unsupported};
use tjarvis_discord::gateway::{incremental_plan, GuildSyncTarget, SyncMode};
use tjarvis_modules::audit::{
    check_default_log_channel, select_default_log_channel, LogDestination, StaffChannelCheck,
};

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
    let original =
        select_default_log_channel(guild, before, &[setting(before)], &[confirmed(before)])
            .unwrap();

    let refresh = |wire: &str, payload, target: GuildSyncTarget| {
        let event = frame(wire, payload);
        // The worker fixture requests every wire, including unsupported ones.
        assert_eq!(config.event_routes[wire], [AUDIT]);
        exercise(&config, AUDIT, &event, guild, Unsupported);
        assert!(incremental_plan("guild-b", &event).is_none());
        let refresh = incremental_plan(guild, &event).unwrap();
        assert_eq!(refresh.guild_id, guild);
        assert_eq!(refresh.sync_mode, SyncMode::Incremental);
        assert_eq!(refresh.targets, [target]);

        // A plan alone supplies no fresh channel or permission evidence.
        assert!(!original.recheck(&refresh.guild_id, now, &[setting(now)], &[]));
        assert!(!original.recheck(
            &refresh.guild_id,
            now,
            &[setting(now)],
            &[confirmed(before)]
        ));
    };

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
        (
            "GUILD_ROLE_DELETE",
            json!({"guild_id": guild, "role_id": "role-a"}),
            GuildSyncTarget::Roles,
            StaffChannelCheck {
                staff_only_confirmed: false,
                ..confirmed(now)
            },
        ),
    ] {
        refresh(wire, payload, target);
        let check = |at, evidence: &[StaffChannelCheck<'_>]| {
            original.recheck(guild, at, &[setting(at)], evidence)
        };
        assert!(!check(now, &[drift]));
        assert!(!check(now, &[confirmed(now), drift]));
        let foreign = StaffChannelCheck {
            guild_id: "guild-b",
            ..confirmed(now)
        };
        assert!(!check(now, &[foreign]));
        assert!(!check(later, &[confirmed(later), confirmed(later)]));
        assert!(check(later, &[confirmed(later)]));
    }

    // A different guild can have an internally consistent, healthy snapshot.
    let peer_settings = [LogDestination {
        guild_id: "guild-b",
        ..setting(now)
    }];
    let peer_checks = [StaffChannelCheck {
        guild_id: "guild-b",
        ..confirmed(now)
    }];
    assert!(check_default_log_channel(
        "guild-b",
        now,
        &peer_settings,
        &peer_checks
    ));
    assert!(!original.recheck(guild, now, &peer_settings, &peer_checks));
    assert!(!original.recheck("guild-b", now, &peer_settings, &peer_checks));

    refresh(
        "CHANNEL_DELETE",
        json!({"guild_id": guild, "id": "staff"}),
        GuildSyncTarget::Channels,
    );
    // Once the original channel is gone, a healthy replacement is a new choice.
    let replacement = [LogDestination {
        default_log_channel_id: Some("staff-new"),
        ..setting(later)
    }];
    let evidence = [StaffChannelCheck {
        channel_id: "staff-new",
        ..confirmed(later)
    }];
    assert!(check_default_log_channel(
        guild,
        later,
        &replacement,
        &evidence
    ));
    assert!(!original.recheck(guild, later, &replacement, &evidence));
    let selected = select_default_log_channel(guild, later, &replacement, &evidence).unwrap();
    assert!(selected.recheck(guild, later, &replacement, &evidence));

    let audit_wire = "GUILD_AUDIT_LOG_ENTRY_CREATE";
    assert_eq!(config.event_routes[audit_wire], [AUDIT]);
    let audit_frame = frame(audit_wire, json!({"guild_id": guild}));
    exercise(&config, AUDIT, &audit_frame, guild, Unsupported);
    assert!(incremental_plan(guild, &audit_frame).is_none());
}
