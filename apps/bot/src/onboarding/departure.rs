//! Offline goodbye diagnostics for one independently verified departure.

use super::{
    concrete,
    messages::{message_channel_health, MessageDestination, MessageEvidence},
};
use std::time::SystemTime;
use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::{
    Capability, DispatchContext, ModuleHealthState, NormalizedGatewayEvent,
};

/// Trusted guild, stream and evaluation instant, independent of the payload.
/// Use a nonsecret epoch label. Change it when gateway continuity is lost.
#[derive(Clone, Copy)]
pub struct DepartureScope<'a> {
    pub guild_id: &'a str,
    pub gateway_epoch: &'a str,
    pub now: SystemTime,
}

/// Pin the verified membership interval and its exact removal frame. Neither
/// a gateway sequence nor a member ID identifies a departure on its own.
/// The caller establishes both times independently of the wire.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Departure<'a> {
    pub guild_id: &'a str,
    pub member_id: &'a str,
    pub joined_at: SystemTime,
    pub left_at: SystemTime,
    pub gateway_epoch: &'a str,
    pub shard_id: u32,
    pub sequence: u64,
}

/// Refresh the latest departure for this guild and member on each attempt.
/// Keep the original interval and frame even when the observation is newer.
#[derive(Clone, Copy)]
pub struct CurrentDeparture<'a> {
    pub departure: Departure<'a>,
    pub as_of: SystemTime,
    /// Confirm continuous absence since departure. A gap or incomplete
    /// membership history cannot establish this, even if absent right now.
    pub still_absent: Option<bool>,
}

/// Call after compiled routing and independent access checks. Supply every
/// verified match for this frame. Look up current observations by guild and
/// member, preserving duplicates and conflicting rows. Do not restrict the
/// read to the old interval, which could hide a later departure.
///
/// Require at least one ready goodbye destination before looking up membership.
/// Return the existing channel diagnostics only for one current match.
/// No result reserves a delivery, consumes a frame or authorizes a send.
pub fn goodbye_channel_health<'a>(
    scope: DepartureScope<'_>,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
    verified: &[Departure<'_>],
    destinations: &[MessageDestination<'_>],
    evidence: &MessageEvidence<'_>,
    lookup: impl FnOnce(&str, &str) -> &'a [CurrentDeparture<'a>],
) -> Option<Vec<(usize, ModuleHealthState)>> {
    let [original] = verified else {
        return None;
    };
    let guild = scope.guild_id;
    if event.source_op != 0
        || event.event_type.as_str() != "GUILD_MEMBER_REMOVE"
        || !is_valid_runtime_guild_id(guild)
        || ![guild, original.member_id, scope.gateway_epoch]
            .into_iter()
            .all(concrete)
        || original.guild_id != guild
        || original.gateway_epoch != scope.gateway_epoch
        || original.joined_at >= original.left_at
        || original.left_at > scope.now
        || event.guild_id.as_deref() != Some(guild)
        || event.payload.get("guild_id")?.as_str()? != guild
        || event.payload.get("user")?.get("id")?.as_str()? != original.member_id
        || event.source_shard != Some(original.shard_id)
        || event.sequence != Some(original.sequence)
        || context.guild_id.as_deref() != Some(guild)
        || context.shard_id != event.source_shard
        || context.event_sequence != event.sequence
        || !context
            .capabilities
            .contains(&Capability::DiscordMessagesSend)
        || evidence.guild_id != guild
        || destinations.iter().any(|target| target.guild_id != guild)
        || evidence.channels.iter().any(|row| row.guild_id != guild)
    {
        return None;
    }

    let report = message_channel_health(guild, event, context, scope.now, destinations, evidence)?;
    if !report
        .iter()
        .any(|(_, health)| *health == ModuleHealthState::Ready)
    {
        return None;
    }
    let [current] = lookup(guild, original.member_id) else {
        return None;
    };
    if current.as_of != scope.now
        || current.departure != *original
        || current.still_absent != Some(true)
    {
        return None;
    }
    Some(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::onboarding::messages::{ChannelEvidence, MessageKind};
    use serde_json::json;
    use std::time::{Duration, UNIX_EPOCH};
    use tjarvis_discord::gateway::{event::RawGatewayEvent, ModuleHealthState::*, SyncState};

    const GUILD: &str = "guild-A";
    const MEMBER: &str = "member-A";
    const REMOVE: &str = "GUILD_MEMBER_REMOVE";
    const GOODBYE: MessageDestination<'static> = MessageDestination {
        guild_id: GUILD,
        channel_id: "lobby",
        kind: MessageKind::Goodbye,
    };

    fn at(seconds: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(seconds)
    }

    fn scope() -> DepartureScope<'static> {
        DepartureScope {
            guild_id: GUILD,
            gateway_epoch: "stream-A",
            now: at(10),
        }
    }

    fn departure() -> Departure<'static> {
        Departure {
            guild_id: GUILD,
            member_id: MEMBER,
            joined_at: at(1),
            left_at: at(2),
            gateway_epoch: scope().gateway_epoch,
            shard_id: 1,
            sequence: 0,
        }
    }

    fn current() -> CurrentDeparture<'static> {
        CurrentDeparture {
            departure: departure(),
            as_of: scope().now,
            still_absent: Some(true),
        }
    }

    fn frame(wire: &str) -> NormalizedGatewayEvent {
        let input = json!({
            "op": 0, "t": wire, "s": 0, "shard": [1, 2],
            "d": {"guild_id": GUILD, "user": {"id": MEMBER}, "channel_id": "untrusted"}
        });
        let raw = RawGatewayEvent::from_json_str(&input.to_string()).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    fn context() -> DispatchContext {
        DispatchContext {
            guild_id: Some(GUILD.into()),
            shard_id: Some(1),
            event_sequence: Some(0),
            capabilities: vec![Capability::DiscordMessagesSend],
        }
    }

    fn channel() -> ChannelEvidence<'static> {
        ChannelEvidence {
            guild_id: GUILD,
            channel_id: GOODBYE.channel_id,
            as_of: scope().now,
            accessible: Some(true),
            capabilities: &[Capability::DiscordMessagesSend],
        }
    }

    fn evidence<'a>(channels: &'a [ChannelEvidence<'a>]) -> MessageEvidence<'a> {
        MessageEvidence {
            guild_id: GUILD,
            as_of: scope().now,
            sync_state: SyncState::Healthy,
            guild_members_intent: Some(true),
            channels,
        }
    }

    fn check(rows: &[CurrentDeparture<'_>]) -> Option<Vec<(usize, ModuleHealthState)>> {
        goodbye_channel_health(
            scope(),
            &frame(REMOVE),
            &context(),
            &[departure()],
            &[GOODBYE],
            &evidence(&[channel()]),
            |guild, member| {
                assert_eq!((guild, member), (GUILD, MEMBER));
                rows
            },
        )
    }

    #[test]
    fn a_rejoin_or_an_uncertain_or_stale_observation_withholds_the_preview() {
        let absent = current();
        assert_eq!(check(&[absent]), Some(vec![(0, Ready)]));
        assert_eq!(check(&[]), None);
        assert_eq!(check(&[absent, absent]), None);
        for still_absent in [None, Some(false)] {
            let changed = CurrentDeparture {
                still_absent,
                ..absent
            };
            assert_eq!(check(&[changed]), None);
            assert_eq!(check(&[changed, absent]), None);
            assert_eq!(check(&[absent, changed]), None);
        }
        for as_of in [at(9), at(11)] {
            assert_eq!(check(&[CurrentDeparture { as_of, ..absent }]), None);
        }
    }

    fn wrong_frames() -> [Departure<'static>; 5] {
        let first = departure();
        [
            Departure {
                guild_id: "guild-a",
                ..first
            },
            Departure {
                member_id: "member-a",
                ..first
            },
            Departure {
                gateway_epoch: "stream-B",
                ..first
            },
            Departure {
                shard_id: 0,
                ..first
            },
            Departure {
                sequence: 1,
                ..first
            },
        ]
    }

    #[test]
    fn another_departure_never_revives_the_first_even_if_absent_again() {
        let first = departure();
        let intervals = [
            Departure {
                joined_at: at(3),
                left_at: at(4),
                ..first
            },
            Departure {
                joined_at: at(0),
                ..first
            },
            Departure {
                left_at: at(3),
                ..first
            },
        ];
        for changed in wrong_frames().into_iter().chain(intervals) {
            let later = CurrentDeparture {
                departure: changed,
                ..current()
            };
            assert_eq!(check(&[later]), None);
            assert_eq!(check(&[current(), later]), None);
            assert_eq!(check(&[later, current()]), None);
        }
    }

    fn no_lookup(
        event: &NormalizedGatewayEvent,
        ctx: &DispatchContext,
        verified: &[Departure<'_>],
        targets: &[MessageDestination<'_>],
        channels: &MessageEvidence<'_>,
    ) {
        assert_eq!(
            goodbye_channel_health(scope(), event, ctx, verified, targets, channels, |_, _| {
                panic!("private lookup before scope confirmation")
            }),
            None
        );
    }

    #[test]
    fn ambiguous_or_impossible_original_departures_stop_before_lookup() {
        let original = departure();
        let reject = |verified: &[Departure<'_>]| {
            no_lookup(
                &frame(REMOVE),
                &context(),
                verified,
                &[GOODBYE],
                &evidence(&[channel()]),
            )
        };
        reject(&[]);
        reject(&[original, original]);
        let impossible = [
            Departure {
                joined_at: original.left_at,
                ..original
            },
            Departure {
                left_at: at(0),
                ..original
            },
            Departure {
                left_at: at(11),
                ..original
            },
        ];
        for changed in wrong_frames().into_iter().chain(impossible) {
            reject(&[changed]);
        }
    }

    #[test]
    fn agreeing_invalid_member_ids_cannot_select_a_private_read() {
        for member_id in ["", "*", "a,b", "a b", "<@123>", "a:b"] {
            let mut event = frame(REMOVE);
            event.payload["user"]["id"] = json!(member_id);
            let original = Departure {
                member_id,
                ..departure()
            };
            no_lookup(
                &event,
                &context(),
                &[original],
                &[GOODBYE],
                &evidence(&[channel()]),
            );
        }
    }

    #[test]
    fn wrong_frame_or_context_cannot_trigger_a_member_lookup() {
        let reject = |event: &NormalizedGatewayEvent, ctx: &DispatchContext| {
            no_lookup(
                event,
                ctx,
                &[departure()],
                &[GOODBYE],
                &evidence(&[channel()]),
            )
        };
        for wire in [
            "GUILD_MEMBER_ADD",
            "GUILD_MEMBER_UPDATE",
            "guild_member_remove",
        ] {
            reject(&frame(wire), &context());
        }
        let mut control = frame(REMOVE);
        control.source_op = 10;
        reject(&control, &context());
        let mut foreign = frame(REMOVE);
        foreign.guild_id = Some("guild-B".into());
        reject(&foreign, &context());
        let mut foreign = frame(REMOVE);
        foreign.payload["guild_id"] = json!("guild-B");
        reject(&foreign, &context());
        for user in [json!(null), json!({"id": 1}), json!({"id":"member-a"})] {
            let mut event = frame(REMOVE);
            event.payload["user_id"] = json!(MEMBER);
            event.payload["user"] = user;
            reject(&event, &context());
        }
        let mut ctx = context();
        ctx.shard_id = None;
        reject(&frame(REMOVE), &ctx);
        let mut ctx = context();
        ctx.event_sequence = Some(1);
        reject(&frame(REMOVE), &ctx);
        let mut changed = frame(REMOVE);
        changed.sequence = None;
        ctx.event_sequence = None;
        reject(&changed, &ctx);
        let mut ctx = context();
        ctx.capabilities = vec![Capability::Custom("discord.messages.send".into())];
        reject(&frame(REMOVE), &ctx);
    }

    #[test]
    fn all_channel_inputs_must_belong_to_the_confirmed_guild_before_lookup() {
        let foreign = "guild-B";
        let reject = |targets: &[MessageDestination<'_>], channels: &MessageEvidence<'_>| {
            no_lookup(
                &frame(REMOVE),
                &context(),
                &[departure()],
                targets,
                channels,
            )
        };
        let other = MessageDestination {
            guild_id: foreign,
            kind: MessageKind::Welcome,
            ..GOODBYE
        };
        reject(&[GOODBYE, other], &evidence(&[channel()]));
        let other = ChannelEvidence {
            guild_id: foreign,
            ..channel()
        };
        reject(&[GOODBYE], &evidence(&[channel(), other]));
        let channels = [channel()];
        let other = MessageEvidence {
            guild_id: foreign,
            ..evidence(&channels)
        };
        reject(&[GOODBYE], &other);
    }

    #[test]
    fn confirmed_absence_preserves_channel_indices_and_health_checks() {
        let welcome = MessageDestination {
            kind: MessageKind::Welcome,
            ..GOODBYE
        };
        let targets = [welcome, GOODBYE];
        let rows = [current()];
        let report = |channels: &MessageEvidence<'_>| {
            goodbye_channel_health(
                scope(),
                &frame(REMOVE),
                &context(),
                &[departure()],
                &targets,
                channels,
                |_, _| &rows,
            )
        };
        let channel = channel();
        let channels = [channel];
        let mut snapshot = evidence(&channels);
        assert_eq!(report(&snapshot), Some(vec![(1, Ready)]));
        snapshot.guild_members_intent = None;
        assert_eq!(report(&snapshot), None);
    }

    #[test]
    fn a_usable_goodbye_channel_is_required_before_accessing_membership() {
        let original = [departure()];
        let rejected = |targets: &[MessageDestination<'_>], snapshot: &MessageEvidence<'_>| {
            no_lookup(&frame(REMOVE), &context(), &original, targets, snapshot);
        };
        let channel = channel();
        let channels = [channel];
        let mut snapshot = evidence(&channels);
        rejected(&[], &snapshot);
        rejected(
            &[MessageDestination {
                kind: MessageKind::Welcome,
                ..GOODBYE
            }],
            &snapshot,
        );
        snapshot.guild_members_intent = None;
        rejected(&[GOODBYE], &snapshot);
        snapshot.guild_members_intent = Some(true);
        snapshot.sync_state = SyncState::RequiresSync;
        rejected(&[GOODBYE], &snapshot);
        let denied = ChannelEvidence {
            capabilities: &[],
            ..channel
        };
        rejected(&[GOODBYE], &evidence(&[denied]));
        rejected(&[GOODBYE], &evidence(&[channel, channel]));
    }
}
