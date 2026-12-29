//! Offline checks for event channels, signups, attendee roles and schedule changes.

use std::collections::{BTreeMap, BTreeSet};
use std::time::SystemTime;
use tjarvis_core::{is_valid_runtime_guild_id, CompiledRuntimeConfig};
use tjarvis_discord::gateway::{
    Capability, DispatchContext, ModuleHealthState, NormalizedGatewayEvent,
    NormalizedGatewayEventType as Kind, SyncState,
};
use tjarvis_modules::events::attendee_role::{
    check_attendee_role, AttendeeRole, RoleAccess, RoleRead,
};
use tjarvis_modules::events::capacity::{
    preview_capacity, CapacityAccess, CapacityPreview, CapacityRead,
};
use tjarvis_modules::events::first_signup::{
    preview_first_signup, FirstSignupAccess, FirstSignupEligibility, FirstSignupPreview,
    FirstSignupRead,
};
use tjarvis_modules::events::occurrence_edit::{
    preview_occurrence_edit, EditAccess, EditPreview, Editor, OccurrenceEdit, ScheduledOccurrence,
};
use tjarvis_modules::events::references::ScheduledEventLink;
use tjarvis_modules::events::rsvp_change::{
    preview_rsvp_change, Answer, ChangeAccess, ChangePreview, Member, ReadScope, RsvpChange,
    RsvpRead, SignupEligibility,
};
use tjarvis_modules::events::upcoming::{
    preview_upcoming, OccurrenceView, UpcomingAccess, UpcomingPreview, UpcomingRow, UpcomingWindow,
};

pub(crate) fn current_events(
    plan: &CompiledRuntimeConfig,
    current_version: u64,
    guild_id: &str,
) -> Option<()> {
    if plan.guild_id != guild_id
        || !is_valid_runtime_guild_id(guild_id)
        || current_version == 0
        || i64::try_from(current_version).is_err()
        || plan.version != current_version
    {
        return None;
    }
    crate::compiled::active_entry(plan, "events")?;
    Some(())
}

/// Resolve a private upcoming selection against the active worker plan.
/// Verify visibility of every selected occurrence before any detail read.
/// Results identify positions within this request only, never an audience
/// for delivery or a grant to read other events.
pub fn preview_compiled_upcoming<'a>(
    plan: &CompiledRuntimeConfig,
    current_version: u64,
    window: UpcomingWindow<'_>,
    selected: &[&str],
    access: &[UpcomingAccess<'_>],
    views: &[OccurrenceView<'_>],
    lookup: impl FnMut(&str, &str) -> &'a [UpcomingRow<'a>],
) -> Option<UpcomingPreview> {
    current_events(plan, current_version, window.guild_id)?;
    preview_upcoming(window, selected, access, views, lookup)
}

/// Check one configured role against fresh platform permissions. A reviewer
/// must have private access even if the bot can manage roles in this guild.
/// Supply current capability, attendance and hierarchy observations on every
/// attempt. This check never authorizes an assignment or changes a role.
pub fn check_compiled_attendee_role<'a>(
    plan: &CompiledRuntimeConfig,
    current_version: u64,
    context: &DispatchContext,
    reviewer: &str,
    target: AttendeeRole<'_>,
    decisions: &[RoleAccess<'_>],
    lookup: impl FnOnce(AttendeeRole<'_>) -> Option<RoleRead<'a>>,
) -> bool {
    let guild = target.attendee.snapshot.guild_id;
    current_events(plan, current_version, guild).is_some()
        && context.guild_id.as_deref() == Some(guild)
        && context
            .capabilities
            .contains(&Capability::DiscordRolesManage)
        && check_attendee_role(reviewer, target, decisions, lookup)
}

/// Compare recorded Going responses with one confirmed occurrence limit.
/// Resolve the current version and organizer outside the plan, and refresh
/// the access checks and complete read on each attempt. This grants no seat.
pub fn preview_compiled_capacity<'a>(
    plan: &CompiledRuntimeConfig,
    current_version: u64,
    editor: Member<'_>,
    decisions: &[CapacityAccess<'_>],
    lookup: impl FnOnce(Member<'_>) -> Option<CapacityRead<'a>>,
) -> Option<CapacityPreview> {
    current_events(plan, current_version, editor.snapshot.guild_id)?;
    preview_capacity(editor, decisions, lookup)
}

/// Preview a move or cancellation in a current Events plan. Resolve
/// the editor and version independently. Refresh the exact action
/// decisions, series and attached instance on every attempt.
pub fn preview_compiled_occurrence_edit<'a>(
    plan: &CompiledRuntimeConfig,
    current_version: u64,
    editor: Editor<'_>,
    edit: OccurrenceEdit<'_>,
    decisions: &[EditAccess<'_>],
    lookup: impl FnOnce(&str, &str, &str) -> &'a [ScheduledOccurrence<'a>],
) -> Option<EditPreview> {
    current_events(plan, current_version, editor.guild_id)?;
    preview_occurrence_edit(editor, edit, decisions, lookup)
}

/// Preview the member's first answer only after the platform has verified
/// the actor and source. Repeat all checks on retry. A prior answer blocks
/// the preview even if unchanged. Never fall through to editing a response.
pub fn preview_compiled_first_signup<'a, 'b>(
    plan: &CompiledRuntimeConfig,
    current_version: u64,
    trusted: Member<'_>,
    selected: Answer<'a>,
    access: &[FirstSignupAccess<'_>],
    eligibility: &[FirstSignupEligibility<'_>],
    lookup: impl FnOnce(Member<'_>, ReadScope) -> &'b [FirstSignupRead<'b>],
) -> Option<FirstSignupPreview<'a>> {
    current_events(plan, current_version, trusted.snapshot.guild_id)?;
    preview_first_signup(trusted, selected, access, eligibility, lookup)
}

/// Check an existing answer against the current compiled Events plan.
/// Resolve the member and current version independently of the plan and
/// any submitted form. Re-read both on every attempt. A scheduled-event
/// subscription cannot authorize an RSVP. This path neither needs nor
/// creates a Discord subscription and never requests another member's row.
pub fn preview_compiled_rsvp_change<'a, 'b>(
    plan: &CompiledRuntimeConfig,
    current_version: u64,
    trusted: Member<'_>,
    change: RsvpChange<'a>,
    access: Option<ChangeAccess<'_>>,
    eligibility: Option<SignupEligibility<'_>>,
    lookup: impl FnOnce(Member<'_>, ReadScope) -> Option<RsvpRead<'b>>,
) -> Option<ChangePreview<'a>> {
    current_events(plan, current_version, trusted.snapshot.guild_id)?;
    preview_rsvp_change(trusted, change, access, eligibility, None, lookup)
}

/// Read the link and optional channel together from the same occurrence.
/// Use None only for a confirmed null value in the current configuration.
#[derive(Clone, Copy)]
pub struct OccurrenceChannel<'a> {
    pub link: ScheduledEventLink<'a>,
    pub channel_id: Option<&'a str>,
    pub as_of: SystemTime,
}

/// Effective visibility for this bot in the exact channel, including overrides.
#[derive(Clone, Copy)]
pub struct ChannelCheck<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub as_of: SystemTime,
    pub accessible: Option<bool>,
}

/// Only a complete, authoritative inventory can be Healthy. A partial read
/// or pending refresh cannot establish that an absent channel is broken.
pub struct ChannelSnapshot<'a> {
    pub guild_id: &'a str,
    pub as_of: SystemTime,
    pub sync_state: SyncState,
    pub channels: &'a [ChannelCheck<'a>],
}

fn concrete(id: &str) -> bool {
    !id.is_empty()
        && !id.contains(['*', ':', '@', '<', '>', ','])
        && !id.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Call after compiled routing and access checks, with the full ordered
/// occurrence list for this guild. The frame identifies only the changed
/// scheduled event. Its channel field cannot supply a configured channel.
///
/// Results use original positions. Discard them on any refresh or edit.
/// None means the input could not be verified. An empty report means no
/// matching occurrence has a configured channel. Ready establishes only
/// visibility and existence, never posting authority or a lifecycle change.
pub fn event_channel_health(
    trusted_guild_id: &str,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
    now: SystemTime,
    occurrences: &[OccurrenceChannel<'_>],
    sync: &ChannelSnapshot<'_>,
) -> Option<Vec<(usize, ModuleHealthState)>> {
    use ModuleHealthState::{BrokenReference, MissingPermission, Ready, SyncRequired};

    let event_id = event.payload.get("id")?.as_str()?;
    if event.source_op != 0
        || !matches!(
            event.event_type,
            Kind::ScheduledEventCreate | Kind::ScheduledEventUpdate
        )
        || !concrete(event_id)
        || !is_valid_runtime_guild_id(trusted_guild_id)
        || !concrete(trusted_guild_id)
        || event.guild_id.as_deref() != Some(trusted_guild_id)
        || event.payload.get("guild_id")?.as_str()? != trusted_guild_id
        || context.guild_id.as_deref() != Some(trusted_guild_id)
        || context.shard_id != event.source_shard
        || context.event_sequence != event.sequence
        || sync.guild_id != trusted_guild_id
    {
        return None;
    }

    let mut current = sync.sync_state == SyncState::Healthy && sync.as_of == now;
    let mut channels = BTreeMap::new();
    for row in sync.channels {
        if row.guild_id != trusted_guild_id
            || !concrete(row.channel_id)
            || channels.insert(row.channel_id, row.accessible).is_some()
        {
            return None;
        }
        current &= row.as_of == now;
    }

    let mut instances = BTreeSet::new();
    let mut report = Vec::new();
    for (index, occurrence) in occurrences.iter().enumerate() {
        let link = occurrence.link;
        if link.guild_id != trusted_guild_id
            || occurrence.as_of != now
            || !concrete(link.event_instance_id)
            || !instances.insert(link.event_instance_id)
            || link
                .discord_scheduled_event_id
                .is_some_and(|id| !concrete(id))
            || occurrence.channel_id.is_some_and(|id| !concrete(id))
        {
            return None;
        }
        if link.discord_scheduled_event_id != Some(event_id) {
            continue;
        }
        let Some(channel_id) = occurrence.channel_id else {
            continue;
        };
        let state = match channels.get(channel_id) {
            _ if !current => SyncRequired,
            None => BrokenReference,
            Some(None) => SyncRequired,
            Some(Some(false)) => MissingPermission,
            Some(Some(true)) => Ready,
        };
        report.push((index, state));
    }
    Some(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::{Duration, UNIX_EPOCH};
    use tjarvis_discord::gateway::{event::RawGatewayEvent, ModuleHealthState::*};

    const GUILD: &str = "guild-A";
    const CHANNEL: ChannelCheck<'static> = ChannelCheck {
        guild_id: GUILD,
        channel_id: "room",
        as_of: UNIX_EPOCH,
        accessible: Some(true),
    };

    fn occurrence<'a>(id: &'a str, channel_id: Option<&'a str>) -> OccurrenceChannel<'a> {
        OccurrenceChannel {
            link: ScheduledEventLink {
                guild_id: GUILD,
                event_instance_id: id,
                discord_scheduled_event_id: Some("event"),
            },
            channel_id,
            as_of: UNIX_EPOCH,
        }
    }

    fn frame() -> NormalizedGatewayEvent {
        let data = json!({
            "op": 0, "t": "GUILD_SCHEDULED_EVENT_UPDATE", "s": 8,
            "d": {"guild_id": GUILD, "id": "event", "channel_id": "room"}
        });
        let raw = RawGatewayEvent::from_json_str(&data.to_string()).unwrap();
        NormalizedGatewayEvent::from_raw(raw).unwrap()
    }

    fn context() -> DispatchContext {
        DispatchContext {
            guild_id: Some(GUILD.into()),
            shard_id: None,
            event_sequence: Some(8),
            capabilities: vec![],
        }
    }

    fn check(
        event: &NormalizedGatewayEvent,
        links: &[OccurrenceChannel<'_>],
        channels: &[ChannelCheck<'_>],
    ) -> Option<Vec<(usize, ModuleHealthState)>> {
        let sync = ChannelSnapshot {
            guild_id: GUILD,
            as_of: UNIX_EPOCH,
            sync_state: SyncState::Healthy,
            channels,
        };
        event_channel_health(GUILD, event, &context(), UNIX_EPOCH, links, &sync)
    }

    #[test]
    fn uses_only_matching_configured_channels_in_original_order() {
        let mut other = occurrence("a", Some("room"));
        other.link.discord_scheduled_event_id = Some("other");
        let mut unlinked = occurrence("b", Some("room"));
        unlinked.link.discord_scheduled_event_id = None;
        let links = [
            other,
            occurrence("c", Some("gone")),
            unlinked,
            occurrence("d", None),
            occurrence("e", Some("room")),
            occurrence("f", Some("room")),
        ];
        assert_eq!(
            check(&frame(), &links, &[CHANNEL]),
            Some(vec![(1, BrokenReference), (4, Ready), (5, Ready)])
        );
    }

    #[test]
    fn distinguishes_denied_visibility_from_uncertain_or_stale_evidence() {
        let links = [occurrence("a", Some("room"))];
        let mut event = frame();
        event.event_type = Kind::ScheduledEventCreate;
        for (accessible, expected) in [(Some(false), MissingPermission), (None, SyncRequired)] {
            let row = ChannelCheck {
                accessible,
                ..CHANNEL
            };
            assert_eq!(check(&event, &links, &[row]), Some(vec![(0, expected)]));
        }
        let stale = ChannelCheck {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..CHANNEL
        };
        assert_eq!(
            check(&event, &links, &[stale]),
            Some(vec![(0, SyncRequired)])
        );
    }

    #[test]
    fn stale_configuration_withholds_the_report_while_inventory_needs_sync() {
        let event = frame();
        let now = UNIX_EPOCH + Duration::from_secs(60);
        let mut links = [occurrence("a", Some("room")), occurrence("b", Some("gone"))];
        links[0].as_of = now;
        let rows = [ChannelCheck {
            as_of: now,
            ..CHANNEL
        }];
        let sync = ChannelSnapshot {
            guild_id: GUILD,
            as_of: now,
            sync_state: SyncState::Healthy,
            channels: &rows,
        };
        let run = |links: &[OccurrenceChannel<'_>], sync: &ChannelSnapshot<'_>| {
            event_channel_health(GUILD, &event, &context(), now, links, sync)
        };
        assert_eq!(run(&links, &sync), None);
        links[1].as_of = now;
        assert_eq!(
            run(&links, &sync),
            Some(vec![(0, Ready), (1, BrokenReference)])
        );
        let stale = ChannelSnapshot {
            as_of: UNIX_EPOCH,
            ..sync
        };
        assert_eq!(
            run(&links, &stale),
            Some(vec![(0, SyncRequired), (1, SyncRequired)])
        );
    }

    #[test]
    fn an_empty_refresh_in_progress_cannot_establish_a_missing_channel() {
        let event = frame();
        let links = [occurrence("a", Some("room"))];
        let sync = ChannelSnapshot {
            guild_id: GUILD,
            as_of: UNIX_EPOCH,
            sync_state: SyncState::Running,
            channels: &[],
        };
        let run = |ctx| event_channel_health(GUILD, &event, &ctx, UNIX_EPOCH, &links, &sync);
        assert_eq!(run(context()), Some(vec![(0, SyncRequired)]));
        let mismatch = DispatchContext {
            event_sequence: Some(9),
            ..context()
        };
        assert_eq!(run(mismatch), None);
    }

    #[test]
    fn duplicate_or_foreign_evidence_invalidates_the_entire_report() {
        let a = occurrence("a", Some("room"));
        let mut foreign = occurrence("b", Some("room"));
        foreign.link.guild_id = "guild-B";
        let unrelated = ChannelCheck {
            guild_id: "guild-B",
            channel_id: "other",
            ..CHANNEL
        };
        let event = frame();
        assert_eq!(check(&event, &[a, foreign], &[CHANNEL]), None);
        assert_eq!(check(&event, &[a, occurrence("a", None)], &[]), None);
        assert_eq!(check(&event, &[a], &[CHANNEL, CHANNEL]), None);
        assert_eq!(check(&event, &[a], &[CHANNEL, unrelated]), None);
    }

    #[test]
    fn rejects_malformed_scope_and_non_dispatch_frames() {
        let links = [occurrence("a", Some("room"))];
        let reject = |event: &NormalizedGatewayEvent| {
            assert_eq!(check(event, &links, &[CHANNEL]), None);
        };
        let mut event = frame();
        event.event_type = Kind::ScheduledEventDelete;
        reject(&event);
        event.event_type = Kind::Unknown("GUILD_SCHEDULED_EVENT_UPDATE".into());
        reject(&event);
        let mut event = frame();
        event.source_op = 10;
        reject(&event);
        let mut event = frame();
        event.payload["guild_id"] = json!("guild-B");
        reject(&event);
        for id in [json!(null), json!(123), json!("*"), json!(" room")] {
            let mut event = frame();
            event.payload["id"] = id;
            reject(&event);
        }
    }
}
