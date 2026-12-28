//! Permission drift across two features using the same role. The caller
//! supplies fresh effective permissions. A sync plan only requests a refresh.
use super::{
    exercise, frame, json, plan, rows, CompiledRuntimeConfig, DispatchContext, Unsupported,
};
use tjarvis_bot::onboarding::{welcome_role_health, WelcomeRoleEvidence};
use tjarvis_discord::gateway::{
    incremental_plan, Capability, GuildSyncTarget, ModuleHealthState, SyncMode, SyncState,
};
use tjarvis_modules::management::{
    recheck_reaction_roles, ChannelCheck, ReactionRoleHealth, ReactionRoleIssue, ReactionRoleRead,
    ReactionRoleRef, ReactionRoleReview, ReactionRoleSync, RoleCheck,
};

const MODULES: [&str; 2] = [
    "onboarding-welcome-and-goodbye",
    "server-management-and-automation",
];
const TARGET: &str = "member";
const CHANNEL: &str = "board";

#[derive(Clone, Copy)]
struct Snapshot {
    current: bool,
    bot_position: u32,
    channel_visible: bool,
}

const INITIAL: Snapshot = Snapshot {
    current: true,
    bot_position: 3,
    channel_visible: true,
};

fn diagnose(
    config: &CompiledRuntimeConfig,
    attempt: &str,
    snapshot: Snapshot,
) -> (ModuleHealthState, ReactionRoleHealth) {
    let guild = config.guild_id.as_str();
    let context = DispatchContext {
        guild_id: Some(guild.into()),
        shard_id: None,
        event_sequence: None,
        capabilities: vec![Capability::DiscordRolesManage],
    };
    let position = Some(2);
    let bot_position = Some(snapshot.bot_position);
    let welcome = WelcomeRoleEvidence {
        guild_id: guild,
        sync_state: if snapshot.current {
            SyncState::Healthy
        } else {
            SyncState::RequiresSync
        },
        guild_members_intent: Some(true),
        bot_position,
        roles: &[(TARGET, position)],
    };
    let review = ReactionRoleReview {
        guild_id: guild,
        runtime_version: config.version,
        attempt_id: attempt,
        references: &[ReactionRoleRef {
            guild_id: guild,
            channel_id: CHANNEL,
            role_id: TARGET,
        }],
    };
    let sync = ReactionRoleSync {
        guild_id: guild,
        current_and_complete: snapshot.current,
        can_manage_roles: context
            .capabilities
            .contains(&Capability::DiscordRolesManage),
        bot_position,
        channels: &[ChannelCheck {
            guild_id: guild,
            channel_id: CHANNEL,
            accessible: snapshot.channel_visible,
        }],
        roles: &[RoleCheck {
            guild_id: guild,
            role_id: TARGET,
            position,
            manually_assignable: true,
        }],
    };
    (
        welcome_role_health(guild, TARGET, &context, &welcome),
        recheck_reaction_roles(review, &[ReactionRoleRead { review, sync }]),
    )
}

#[test]
fn changing_the_bot_role_can_block_unchanged_targets_in_only_one_guild() {
    use ModuleHealthState::{Ready, RoleHierarchyFailed, SyncRequired};
    use ReactionRoleHealth::{Blocked, ReferencesClear, Unverified};
    use ReactionRoleIssue::{HierarchyFailed, MissingChannelAccess};

    let a = plan(rows("a", 4, "live", &["active"]));
    let b = plan(rows("b", 4, "live", &["active"]));
    let clear = (Ready, ReferencesClear);
    assert_eq!(diagnose(&a, "initial-a", INITIAL), clear);
    assert_eq!(diagnose(&b, "initial-b", INITIAL), clear);

    // Both worker plans request both update wires. These are sync inputs
    // only, including when the changed role is the bot's own highest role.
    let role_change = frame(
        "GUILD_ROLE_UPDATE",
        json!({"guild_id":"a","role":{"id":"bot-highest","position":2}}),
    );
    let channel_change = frame("CHANNEL_UPDATE", json!({"guild_id":"a","id":CHANNEL}));
    for (event, target) in [
        (&role_change, GuildSyncTarget::Roles),
        (&channel_change, GuildSyncTarget::Channels),
    ] {
        let refresh = incremental_plan(&a.guild_id, event).unwrap();
        assert_eq!(refresh.guild_id, a.guild_id);
        assert_eq!(refresh.sync_mode, SyncMode::Incremental);
        assert_eq!(refresh.targets, [target]);
        assert!(incremental_plan(&b.guild_id, event).is_none());
        for module in MODULES {
            let wire = event.event_type.as_str();
            for config in [&a, &b] {
                assert!(config.event_routes[wire].iter().any(|id| id == module));
                exercise(config, module, event, &config.guild_id, Unsupported);
            }
        }
    }

    // Waiting for roles invalidates even a previously clear observation.
    let pending = Snapshot {
        current: false,
        ..INITIAL
    };
    assert_eq!(
        diagnose(&a, "pending-a", pending),
        (SyncRequired, Unverified)
    );
    let tie = Snapshot {
        bot_position: 2,
        ..INITIAL
    };
    assert_eq!(
        diagnose(&a, "role-a", tie),
        (RoleHierarchyFailed, Blocked(vec![(0, HierarchyFailed)]))
    );
    assert_eq!(diagnose(&b, "role-b", INITIAL), clear);

    // Independently refreshed hierarchy is healthy again. Losing visibility
    // of an existing channel affects only the choice bound to that channel.
    let hidden = Snapshot {
        channel_visible: false,
        ..INITIAL
    };
    assert_eq!(
        diagnose(&a, "channel-a", hidden),
        (Ready, Blocked(vec![(0, MissingChannelAccess)]))
    );
    assert_eq!(diagnose(&b, "channel-b", INITIAL), clear);
    assert_eq!(diagnose(&a, "recovered-a", INITIAL), clear);
}
