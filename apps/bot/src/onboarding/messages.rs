//! Offline destination diagnostics for already routed joins and departures.
//! A member event supplies no message destination or posting authority.

use super::concrete;
use std::{collections::BTreeMap, time::SystemTime};
use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::{
    Capability, DispatchContext, ModuleHealthState, NormalizedGatewayEvent, SyncState,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageKind {
    Welcome,
    Goodbye,
}

/// A configured destination from the caller's current guild settings.
#[derive(Clone, Copy)]
pub struct MessageDestination<'a> {
    pub guild_id: &'a str,
    pub kind: MessageKind,
    pub channel_id: &'a str,
}

/// Resolve visibility and effective capabilities for this exact channel,
/// including overwrites. Guild-wide capabilities cannot replace this check.
#[derive(Clone, Copy)]
pub struct ChannelEvidence<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub as_of: SystemTime,
    pub accessible: Option<bool>,
    pub capabilities: &'a [Capability],
}

/// Complete guild snapshot at the caller's trusted evaluation instant.
/// Mark partial or stale reads as requiring sync. Preserve duplicate rows.
pub struct MessageEvidence<'a> {
    pub guild_id: &'a str,
    pub as_of: SystemTime,
    pub sync_state: SyncState,
    pub guild_members_intent: Option<bool>,
    pub channels: &'a [ChannelEvidence<'a>],
}

/// Call after compiled routing and access checks. Return only original
/// destination indices and health states for this kind of event. Discard
/// indices when settings change. An empty report means no matching targets.
/// A foreign guild or unrelated frame makes the entire report unavailable.
///
/// Ready covers channel health only. It cannot authenticate a member,
/// authorize delivery, check a webhook or establish freshness on a retry.
pub fn message_channel_health(
    trusted_guild_id: &str,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
    now: SystemTime,
    destinations: &[MessageDestination<'_>],
    evidence: &MessageEvidence<'_>,
) -> Option<Vec<(usize, ModuleHealthState)>> {
    use ModuleHealthState::*;

    let kind = match event.event_type.as_str() {
        "GUILD_MEMBER_ADD" => MessageKind::Welcome,
        "GUILD_MEMBER_REMOVE" => MessageKind::Goodbye,
        _ => return None,
    };
    if event.source_op != 0
        || !is_valid_runtime_guild_id(trusted_guild_id)
        || !concrete(trusted_guild_id)
        || event.guild_id.as_deref() != Some(trusted_guild_id)
        || event.payload.get("guild_id")?.as_str()? != trusted_guild_id
        || context.guild_id.as_deref() != Some(trusted_guild_id)
        || context.shard_id != event.source_shard
        || context.event_sequence != event.sequence
        || evidence.guild_id != trusted_guild_id
    {
        return None;
    }

    // One slot per selected channel. None awaits its first observation.
    // Repeated settings or observations invalidate every matching reference.
    let mut checks = BTreeMap::new();
    for target in destinations {
        if target.guild_id != trusted_guild_id {
            return None;
        }
        if target.kind == kind {
            checks
                .entry(target.channel_id)
                .and_modify(|state| *state = Some(BrokenReference))
                .or_insert(None);
        }
    }
    for channel in evidence.channels {
        if channel.guild_id != trusted_guild_id {
            return None;
        }
        let Some(state) = checks.get_mut(channel.channel_id) else {
            continue;
        };
        *state = Some(if state.is_some() || !concrete(channel.channel_id) {
            BrokenReference
        } else if channel.as_of != now {
            SyncRequired
        } else if evidence.guild_members_intent != Some(true) {
            IntentRequired
        } else if channel.accessible != Some(true)
            || !channel
                .capabilities
                .contains(&Capability::DiscordMessagesSend)
        {
            MissingPermission
        } else {
            Ready
        });
    }

    let synced = evidence.sync_state == SyncState::Healthy && evidence.as_of == now;
    let mut report = Vec::with_capacity(checks.len());
    for (index, target) in destinations.iter().enumerate() {
        if target.kind == kind {
            let state = if synced {
                checks
                    .get(target.channel_id)?
                    .clone()
                    .unwrap_or(BrokenReference)
            } else {
                SyncRequired
            };
            report.push((index, state));
        }
    }
    Some(report)
}

#[cfg(test)]
mod tests {
    use super::{ModuleHealthState::*, *};
    use serde_json::json;
    use std::time::{Duration, UNIX_EPOCH};
    use tjarvis_discord::gateway::event::RawGatewayEvent;

    const GUILD: &str = "guild-A";
    const JOIN: &str = "GUILD_MEMBER_ADD";
    const LEAVE: &str = "GUILD_MEMBER_REMOVE";
    const WELCOME: MessageDestination<'static> = MessageDestination {
        guild_id: GUILD,
        kind: MessageKind::Welcome,
        channel_id: "lobby",
    };
    const GOODBYE: MessageDestination<'static> = MessageDestination {
        kind: MessageKind::Goodbye,
        channel_id: "departures",
        ..WELCOME
    };
    const CHANNEL: ChannelEvidence<'static> = ChannelEvidence {
        guild_id: GUILD,
        channel_id: WELCOME.channel_id,
        as_of: UNIX_EPOCH,
        accessible: Some(true),
        capabilities: &[Capability::DiscordMessagesSend],
    };

    fn frame(wire: &str) -> NormalizedGatewayEvent {
        let input = json!({
            "op": 0, "t": wire, "shard": [1, 2], "s": 17,
            "d": {"guild_id": GUILD, "channel_id": "untrusted", "user": {"id": "example"}}
        });
        let raw = RawGatewayEvent::from_json_str(&input.to_string()).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    fn context() -> DispatchContext {
        DispatchContext {
            guild_id: Some(GUILD.into()),
            shard_id: Some(1),
            event_sequence: Some(17),
            capabilities: vec![Capability::DiscordMessagesSend],
        }
    }

    fn snapshot<'a>(channels: &'a [ChannelEvidence<'a>]) -> MessageEvidence<'a> {
        MessageEvidence {
            guild_id: GUILD,
            as_of: UNIX_EPOCH,
            sync_state: SyncState::Healthy,
            guild_members_intent: Some(true),
            channels,
        }
    }

    fn check(
        wire: &str,
        targets: &[MessageDestination<'_>],
        channels: &[ChannelEvidence<'_>],
    ) -> Option<Vec<(usize, ModuleHealthState)>> {
        message_channel_health(
            GUILD,
            &frame(wire),
            &context(),
            UNIX_EPOCH,
            targets,
            &snapshot(channels),
        )
    }

    #[test]
    fn joining_and_leaving_select_only_their_configured_indices() {
        let lobby_goodbye = MessageDestination {
            channel_id: WELCOME.channel_id,
            ..GOODBYE
        };
        let targets = [GOODBYE, WELCOME, lobby_goodbye];
        let channels = [
            CHANNEL,
            ChannelEvidence {
                channel_id: "untrusted",
                ..CHANNEL
            },
        ];
        assert_eq!(check(JOIN, &targets, &channels), Some(vec![(1, Ready)]));
        assert_eq!(
            check(LEAVE, &targets, &channels),
            Some(vec![(0, BrokenReference), (2, Ready)])
        );
        assert_eq!(check(LEAVE, &[WELCOME], &channels), Some(vec![]));
    }

    #[test]
    fn channel_access_and_typed_send_are_both_required_despite_guild_capability() {
        let custom = [Capability::Custom("discord.messages.send".into())];
        for (accessible, capabilities) in [
            (None, CHANNEL.capabilities),
            (Some(false), CHANNEL.capabilities),
            (Some(true), &[][..]),
            (Some(true), &custom[..]),
            (Some(true), &[Capability::DiscordRolesManage][..]),
        ] {
            let channel = ChannelEvidence {
                accessible,
                capabilities,
                ..CHANNEL
            };
            let other = MessageDestination {
                channel_id: "other",
                ..WELCOME
            };
            let permitted = ChannelEvidence {
                channel_id: other.channel_id,
                ..CHANNEL
            };
            assert_eq!(
                check(JOIN, &[WELCOME, other], &[permitted, channel]),
                Some(vec![(0, MissingPermission), (1, Ready)])
            );
        }
    }

    #[test]
    fn neither_duplicate_settings_nor_duplicate_sync_rows_can_win_by_order() {
        let denied = ChannelEvidence {
            accessible: Some(false),
            ..CHANNEL
        };
        for channels in [[CHANNEL, CHANNEL], [CHANNEL, denied], [denied, CHANNEL]] {
            assert_eq!(
                check(JOIN, &[WELCOME], &channels),
                Some(vec![(0, BrokenReference)])
            );
        }
        assert_eq!(
            check(JOIN, &[WELCOME, GOODBYE, WELCOME], &[CHANNEL]),
            Some(vec![(0, BrokenReference), (2, BrokenReference)])
        );
    }

    #[test]
    fn current_intent_and_complete_sync_are_independent_of_destination_access() {
        let evaluate = |evidence: &MessageEvidence<'_>| {
            message_channel_health(
                GUILD,
                &frame(JOIN),
                &context(),
                UNIX_EPOCH,
                &[WELCOME],
                evidence,
            )
        };
        for state in [
            SyncState::NeverSynced,
            SyncState::Running,
            SyncState::RequiresSync,
            SyncState::Failed,
        ] {
            let evidence = MessageEvidence {
                sync_state: state,
                ..snapshot(&[CHANNEL])
            };
            assert_eq!(evaluate(&evidence), Some(vec![(0, SyncRequired)]));
        }
        for intent in [None, Some(false)] {
            let evidence = MessageEvidence {
                guild_members_intent: intent,
                ..snapshot(&[CHANNEL])
            };
            assert_eq!(evaluate(&evidence), Some(vec![(0, IntentRequired)]));
        }
        let tick = Duration::from_secs(1);
        for as_of in [UNIX_EPOCH - tick, UNIX_EPOCH + tick] {
            let evidence = MessageEvidence {
                as_of,
                ..snapshot(&[CHANNEL])
            };
            assert_eq!(evaluate(&evidence), Some(vec![(0, SyncRequired)]));
            let stale = ChannelEvidence { as_of, ..CHANNEL };
            assert_eq!(
                check(JOIN, &[WELCOME], &[stale]),
                Some(vec![(0, SyncRequired)])
            );
        }
    }

    #[test]
    fn the_same_channel_id_in_a_foreign_guild_invalidates_the_report() {
        let foreign = "guild-a";
        let target = MessageDestination {
            guild_id: foreign,
            ..GOODBYE
        };
        let row = ChannelEvidence {
            guild_id: foreign,
            ..CHANNEL
        };
        assert_eq!(check(JOIN, &[WELCOME, target], &[CHANNEL]), None);
        assert_eq!(check(JOIN, &[WELCOME], &[row]), None);
        assert_eq!(check(JOIN, &[WELCOME], &[CHANNEL, row]), None);

        let event = frame(JOIN);
        let mut ctx = context();
        let mut evidence = snapshot(&[CHANNEL]);
        let evaluate = |guild, context: &DispatchContext, read: &MessageEvidence<'_>| {
            message_channel_health(guild, &event, context, UNIX_EPOCH, &[WELCOME], read)
        };
        assert_eq!(evaluate(foreign, &ctx, &evidence), None);
        evidence.guild_id = foreign;
        assert_eq!(evaluate(GUILD, &ctx, &evidence), None);
        evidence.guild_id = GUILD;
        for guild in [None, Some(foreign.into())] {
            ctx.guild_id = guild;
            assert_eq!(evaluate(GUILD, &ctx, &evidence), None);
        }
    }

    #[test]
    fn exact_dispatch_and_frame_scope_are_required() {
        for wire in [
            "GUILD_MEMBER_UPDATE",
            "guild_member_add",
            "GUILD_MEMBER_REMOVE ",
            "TIMER_TICK",
        ] {
            assert_eq!(check(wire, &[WELCOME, GOODBYE], &[CHANNEL]), None);
        }
        let evaluate = |event: &NormalizedGatewayEvent| {
            message_channel_health(
                GUILD,
                event,
                &context(),
                UNIX_EPOCH,
                &[WELCOME],
                &snapshot(&[CHANNEL]),
            )
        };
        let mut control = frame(JOIN);
        control.source_op = 10;
        let mut wrong_guild = frame(JOIN);
        wrong_guild.guild_id = Some("guild-B".into());
        let mut wrong_sequence = frame(JOIN);
        wrong_sequence.sequence = Some(18);
        let mut wrong_shard = frame(JOIN);
        wrong_shard.source_shard = Some(0);
        for invalid in [control, wrong_guild, wrong_sequence, wrong_shard] {
            assert_eq!(evaluate(&invalid), None);
        }
        for value in [json!(null), json!(1), json!("guild-B")] {
            let mut event = frame(JOIN);
            event.payload["guild_id"] = value;
            assert_eq!(evaluate(&event), None);
        }
    }

    #[test]
    fn agreeing_placeholders_and_mentions_do_not_establish_a_channel_or_guild() {
        for bad in [
            "",
            "*",
            "x:y",
            "x\0y",
            "x y",
            "lobby ",
            "<#123>",
            "a,b",
            "@everyone",
        ] {
            let target = MessageDestination {
                channel_id: bad,
                ..WELCOME
            };
            let row = ChannelEvidence {
                channel_id: bad,
                ..CHANNEL
            };
            assert_eq!(
                check(JOIN, &[target], &[row]),
                Some(vec![(0, BrokenReference)])
            );

            let mut event = frame(JOIN);
            event.guild_id = Some(bad.into());
            event.payload["guild_id"] = json!(bad);
            let mut ctx = context();
            ctx.guild_id = Some(bad.into());
            let target = MessageDestination {
                guild_id: bad,
                ..WELCOME
            };
            let channels = [ChannelEvidence {
                guild_id: bad,
                ..CHANNEL
            }];
            let evidence = MessageEvidence {
                guild_id: bad,
                ..snapshot(&channels)
            };
            assert_eq!(
                message_channel_health(bad, &event, &ctx, UNIX_EPOCH, &[target], &evidence),
                None
            );
        }
    }
}
