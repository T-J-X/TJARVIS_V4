//! Offline member confirmation after platform authorization. The gateway
//! still has no reaction subscription for Server Management.
use super::{plan, rows, Capability, CompiledRuntimeConfig, DispatchContext};
use std::time::UNIX_EPOCH;
use tjarvis_bot::management::{check_compiled_choice, ChoiceEvidence};
use tjarvis_modules::management::{
    reaction_choice::{ChoiceAccess, ConfiguredChoice, ConfirmedChoice},
    ChannelCheck, ReactionRoleRead, ReactionRoleRef, ReactionRoleReview, ReactionRoleSync,
    RoleCheck,
};

const GUILD: &str = "guild-a";
const MEMBER: &str = "member";
const ROLE: ReactionRoleRef<'static> = ReactionRoleRef {
    guild_id: GUILD,
    channel_id: "interests",
    role_id: "reader",
};
const REVIEW: ReactionRoleReview<'static> = ReactionRoleReview {
    guild_id: GUILD,
    runtime_version: 2,
    attempt_id: "review-a",
    references: &[ROLE],
};
const CHOICE: ConfiguredChoice<'static> = ConfiguredChoice {
    review: REVIEW,
    reference_index: 0,
    reference: ROLE,
    panel_id: "interests",
    message_id: "current-post",
    emoji_key: "book",
};
const CONFIRMED: ConfirmedChoice<'static> = ConfirmedChoice {
    choice: CHOICE,
    user_id: MEMBER,
    as_of: UNIX_EPOCH,
    confirmed: true,
};
const ACCESS: ChoiceAccess<'static> = ChoiceAccess {
    choice: CHOICE,
    user_id: MEMBER,
    as_of: UNIX_EPOCH,
    module_enabled: true,
    entitled: true,
    member_authorized: true,
};
const READ: ReactionRoleRead<'static> = ReactionRoleRead {
    review: REVIEW,
    sync: ReactionRoleSync {
        guild_id: GUILD,
        current_and_complete: true,
        can_manage_roles: true,
        bot_position: Some(3),
        channels: &[ChannelCheck {
            guild_id: GUILD,
            channel_id: ROLE.channel_id,
            accessible: true,
        }],
        roles: &[RoleCheck {
            guild_id: GUILD,
            role_id: ROLE.role_id,
            position: Some(2),
            manually_assignable: true,
        }],
    },
};

fn review(
    config: &CompiledRuntimeConfig,
    version: u64,
    context: &DispatchContext,
    decision: ChoiceAccess<'_>,
    confirmation: ConfirmedChoice<'_>,
) -> bool {
    check_compiled_choice(
        config,
        version,
        context,
        REVIEW,
        MEMBER,
        UNIX_EPOCH,
        ChoiceEvidence {
            configured: &[CHOICE],
            decisions: &[decision],
            references: &[READ],
            confirmations: &[confirmation],
        },
    )
}

#[test]
fn changed_guild_plan_permission_or_post_cannot_reuse_a_confirmed_choice() {
    let config = plan(rows(GUILD, 1, "live", &["active"]));
    let context = DispatchContext {
        shard_id: None,
        event_sequence: None,
        guild_id: Some(GUILD.into()),
        capabilities: vec![Capability::DiscordRolesManage],
    };
    assert!(review(&config, 2, &context, ACCESS, CONFIRMED));
    assert!(!review(&config, 3, &context, ACCESS, CONFIRMED));
    // The plan can advance while the original confirmed review still agrees
    // with itself. Isolate each version check, including a current worker.
    let advanced = plan(rows(GUILD, 2, "live", &["active"]));
    assert_eq!(advanced.version, 3);
    assert!(!review(&advanced, 3, &context, ACCESS, CONFIRMED));
    assert!(!review(&advanced, 2, &context, ACCESS, CONFIRMED));
    let other = plan(rows("guild-b", 1, "live", &["active"]));
    assert!(!review(&other, 2, &context, ACCESS, CONFIRMED));
    let mut revoked = rows(GUILD, 1, "live", &["active"]);
    revoked
        .entitlements
        .retain(|r| r.module_id != "server-management-and-automation");
    assert!(!review(&plan(revoked), 2, &context, ACCESS, CONFIRMED));
    assert!(!review(
        &config,
        2,
        &context,
        ChoiceAccess {
            entitled: false,
            ..ACCESS
        },
        CONFIRMED
    ));
    let old_post = ConfiguredChoice {
        message_id: "old-post",
        ..CHOICE
    };
    assert!(!review(
        &config,
        2,
        &context,
        ACCESS,
        ConfirmedChoice {
            choice: old_post,
            ..CONFIRMED
        }
    ));
    let mut changed = context;
    changed.guild_id = Some("guild-b".into());
    assert!(!review(&config, 2, &changed, ACCESS, CONFIRMED));
    changed.guild_id = Some(GUILD.into());
    changed.capabilities = vec![Capability::Custom("discord.roles.manage".into())];
    assert!(!review(&config, 2, &changed, ACCESS, CONFIRMED));
}
