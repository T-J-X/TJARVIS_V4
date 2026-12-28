//! Synthetic reference health after a caller-supplied sync. A refresh plan
//! performs no lookup. Neither routing nor clear references grant a role.
use super::{exercise, frame, json, plan, rows, Excluded, InvalidScope, Subscribed, Unsupported};
use tjarvis_discord::gateway::{incremental_plan, GuildSyncTarget};
use tjarvis_modules::management::{
    check_reaction_roles, ChannelCheck, ReactionRoleHealth::*, ReactionRoleIssue::*,
    ReactionRoleRef, ReactionRoleSync, RoleCheck,
};

const MODULE: &str = "server-management-and-automation";

#[test]
fn guild_and_message_identifiers_have_different_scope_and_neither_enables_reactions() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let guild = frame("GUILD_UPDATE", json!({"id":"a"}));
    let message = frame("MESSAGE_CREATE", json!({"id":"b","guild_id":"a"}));
    exercise(&a, MODULE, &guild, "a", Subscribed);
    exercise(&a, MODULE, &message, "a", Subscribed);
    exercise(&b, MODULE, &message, "b", InvalidScope);
    let refresh = incremental_plan("a", &guild).unwrap();
    assert!(refresh.targets.contains(&GuildSyncTarget::PermissionAudit));
    assert!(incremental_plan("a", &message).is_none());
    let conflict = frame("GUILD_UPDATE", json!({"id":"a","guild_id":"b"}));
    for config in [&a, &b] {
        exercise(config, MODULE, &conflict, &config.guild_id, InvalidScope);
        assert!(incremental_plan(&config.guild_id, &conflict).is_none());
    }
    // The worker requested both wires. A listed command or configured
    // role reference cannot make either a manifest subscription.
    let command = frame(
        "INTERACTION_CREATE",
        json!({"guild_id":"a","data":{"name":"config"}}),
    );
    let reaction = frame(
        "MESSAGE_REACTION_ADD",
        json!({"guild_id":"a","channel_id":"board","message_id":"b"}),
    );
    for event in [&command, &reaction] {
        assert!(a.event_routes[event.event_type.as_str()]
            .iter()
            .any(|id| id == MODULE));
        exercise(&a, MODULE, event, "a", Excluded);
    }
}

#[test]
fn role_and_channel_drift_require_new_in_guild_evidence_outside_module_dispatch() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let reference = ReactionRoleRef {
        guild_id: "a",
        channel_id: "board",
        role_id: "member",
    };
    let channel = ChannelCheck {
        guild_id: "a",
        channel_id: "board",
        accessible: true,
    };
    let role = RoleCheck {
        guild_id: "a",
        role_id: "member",
        position: Some(2),
        manually_assignable: true,
    };
    let current = ReactionRoleSync {
        guild_id: "a",
        current_and_complete: true,
        can_manage_roles: true,
        bot_position: Some(3),
        channels: &[channel],
        roles: &[role],
    };
    let health =
        |sync: ReactionRoleSync<'_>| check_reaction_roles(&a.guild_id, &[reference], Some(sync));
    assert_eq!(health(current), ReferencesClear);
    let denied = ChannelCheck {
        accessible: false,
        ..channel
    };
    for channels in [[channel, denied], [denied, channel]] {
        assert_eq!(
            health(ReactionRoleSync {
                channels: &channels,
                ..current
            }),
            Unverified
        );
    }
    let moved = frame(
        "GUILD_ROLE_UPDATE",
        json!({"guild_id":"a","role":{"id":"member","position":3}}),
    );
    let deleted = frame("CHANNEL_DELETE", json!({"guild_id":"a","id":"board"}));
    for (event, target) in [
        (&moved, GuildSyncTarget::Roles),
        (&deleted, GuildSyncTarget::Channels),
    ] {
        exercise(&a, MODULE, event, "a", Unsupported);
        assert_eq!(incremental_plan("a", event).unwrap().targets, [target]);
        assert!(incremental_plan("b", event).is_none());
        // The caller marks prior evidence stale while awaiting this refresh.
        assert_eq!(
            health(ReactionRoleSync {
                current_and_complete: false,
                ..current
            }),
            Unverified
        );
    }
    let refreshed = ReactionRoleSync {
        channels: &[],
        roles: &[RoleCheck {
            position: Some(3),
            ..role
        }],
        ..current
    };
    assert_eq!(
        health(refreshed),
        Blocked(vec![(0, MissingChannel), (0, HierarchyFailed)])
    );
    let other = ReactionRoleRef {
        guild_id: "b",
        ..reference
    };
    let foreign = ReactionRoleSync {
        guild_id: "b",
        channels: &[ChannelCheck {
            guild_id: "b",
            ..channel
        }],
        roles: &[RoleCheck {
            guild_id: "b",
            ..role
        }],
        ..current
    };
    assert_eq!(
        check_reaction_roles(&a.guild_id, &[other], Some(foreign)),
        Unverified
    );
    assert_eq!(
        check_reaction_roles("b", &[other], Some(foreign)),
        ReferencesClear
    );
    assert_eq!(
        health(ReactionRoleSync {
            channels: foreign.channels,
            ..current
        }),
        Unverified
    );
    assert_eq!(
        health(ReactionRoleSync {
            roles: foreign.roles,
            ..current
        }),
        Unverified
    );
}
