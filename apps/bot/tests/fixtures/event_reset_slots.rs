//! One reset, two independent occurrences. No jobs, role writes or sends.
use super::{
    channel_for, check_reminder, plan, rows, CompiledRuntimeConfig, Duration, EventInstance,
    EventReminder, ReminderRow, SystemTime, GUILD, SEND, UNIX_EPOCH,
};
use serde_json::Value;
use tjarvis_bot::translations::{check_compiled_event_times, EventMeshAccess, EventMeshRead};
use tjarvis_modules::{
    events::{
        recurrence::{preview_series, SeriesDraft},
        rsvps::{preview_rsvps, RsvpRow, RsvpSnapshot},
    },
    translations::{
        channel_preview::{ChannelInventory, ChannelRead, MeshRead},
        exclusions::{AuthorRoles, Authorization, MeshCheck, OptOut, Scope, Subject},
        single_route::RouteSnapshot,
        timestamps::ResetPreview,
        MeshNode, MeshSkip, MessageCreate,
    },
};

const NOTICE: Duration = Duration::from_secs(15 * 60);

fn text<'a>(data: &'a Value, field: &str) -> &'a str {
    data[field].as_str().unwrap()
}

fn timestamp(at: SystemTime) -> String {
    format!("<t:{}:F>", at.duration_since(UNIX_EPOCH).unwrap().as_secs())
}

fn row<'a>(team: &'a Value, key: &'a str, start: SystemTime, now: SystemTime) -> ReminderRow<'a> {
    let id = text(team, "instance");
    ReminderRow {
        as_of: now,
        reminder_id: text(team, "reminder"),
        target_channel_id: Some(text(team, "channel")),
        instance: EventInstance {
            guild_id: GUILD,
            id,
            status: "scheduled",
        },
        reminder: EventReminder {
            event_instance_id: id,
            offset_minutes: 15,
            status: "scheduled",
            scheduled_at: start - NOTICE,
            sent_at: None,
            idempotency_key: key,
        },
    }
}

// Both reminders are present on every read. Only a unique match in this
// guild can satisfy the worker, regardless of row order.
fn lookup<'a>(table: &'a [ReminderRow<'a>]) -> impl Fn(&str, &str) -> &'a [ReminderRow<'a>] {
    move |guild, reminder| {
        let mut matches = table
            .iter()
            .filter(|r| r.instance.guild_id == guild && r.reminder_id == reminder);
        match (matches.next(), matches.next()) {
            (Some(row), None) => std::slice::from_ref(row),
            _ => &[],
        }
    }
}

fn roster<'a>(team: &'a Value, now: SystemTime) -> Vec<RsvpRow<'a>> {
    let snapshot = RsvpSnapshot {
        guild_id: GUILD,
        event_instance_id: text(team, "instance"),
        as_of: now,
    };
    team["roster"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| RsvpRow {
            snapshot,
            user_id: id.as_str().unwrap(),
            status: "going",
            source: "dashboard",
        })
        .collect()
}

// This envelope holds immutable event metadata beside the chosen destination.
// The mesh planner does not receive a body, timestamps or private signups.
fn mesh_example(
    config: &CompiledRuntimeConfig,
    current_version: u64,
    team: &Value,
    other: &Value,
    start: SystemTime,
    stored: ReminderRow<'_>,
    translated: Option<&Value>,
) -> Option<(String, String, String)> {
    if stored.instance.guild_id != GUILD
        || stored.instance.id != text(team, "instance")
        || stored.instance.status != "scheduled"
        || stored.reminder.event_instance_id != stored.instance.id
        || stored.reminder_id != text(team, "reminder")
        || stored.target_channel_id != Some(text(team, "channel"))
        || stored.reminder.status != "scheduled"
        || stored.reminder.sent_at.is_some()
    {
        return None;
    }
    let now = stored.as_of;
    let mesh_id = text(team, "mesh");
    let source = MessageCreate {
        guild_id: GUILD,
        channel_id: text(team, "channel"),
        message_id: text(team, "message"),
    };
    let nodes = [(source.channel_id, "en"), (text(team, "destination"), "fr")].map(
        |(channel_id, language)| MeshNode {
            guild_id: GUILD,
            mesh_id,
            channel_id,
            language,
            enabled: true,
        },
    );
    let index = RouteSnapshot::new(GUILD, &[]).unwrap();
    let route = |source| index.plan_mesh_create(GUILD, mesh_id, true, source, &nodes);
    let foreign = MessageCreate {
        channel_id: text(other, "channel"),
        message_id: text(other, "message"),
        ..source
    };
    assert_eq!(route(foreign), Err(MeshSkip::SourceUnavailable));
    let chosen = route(source).unwrap();
    let [target] = chosen.as_slice() else {
        panic!("expected one destination")
    };
    assert!(
        target.source_message_id == source.message_id
            && target.source_channel_id == source.channel_id
    );
    assert_ne!(target.target_channel_id, text(other, "destination"));
    let visible = nodes.map(|node| ChannelRead {
        guild_id: node.guild_id,
        channel_id: node.channel_id,
        visible: Some(true),
        as_of: now,
    });
    let when = timestamp(start);
    let due = timestamp(stored.reminder.scheduled_at);
    #[derive(Clone, Copy)]
    enum Fields {
        Current,
        Missing,
        WrongChannel,
        Stale,
    }
    // The synthetic audience and origin checks are independent of plan activation.
    let scope = Scope {
        as_of: now,
        target: *target,
        author_id: "example-author",
    };
    let permissions = [Authorization {
        scope,
        authorized: true,
        message_content_confirmed: true,
    }];
    let roles = [AuthorRoles {
        scope,
        role_ids: &["example-role"],
    }];
    let clear = [
        Subject::Channel(source.channel_id),
        Subject::Channel(target.target_channel_id),
        Subject::User(scope.author_id),
        Subject::Role("example-role"),
    ]
    .map(|subject| OptOut {
        scope,
        subject,
        opted_out: false,
    });
    let approved = EventMeshAccess {
        author_id: scope.author_id,
        as_of: now,
        target: *target,
        event_visible: true,
        translation_authorized: true,
        message_content_confirmed: true,
    };
    let probe = |decisions: &[EventMeshAccess<'_>], observations: &[OptOut<'_>], fields: Fields| {
        let labels = std::cell::OnceCell::new();
        let mut reads = 0;
        let matched = check_compiled_event_times(
            config,
            GUILD,
            current_version,
            now,
            decisions,
            EventMeshRead {
                check: MeshCheck {
                    source,
                    author_id: scope.author_id,
                    target: *target,
                    authorizations: Some(&permissions),
                    roles: Some(&roles),
                    observations: Some(observations),
                },
                mesh: Some(MeshRead {
                    mesh_id,
                    as_of: now,
                    nodes: &nodes,
                    mappings: &index,
                }),
                channels: Some(ChannelInventory {
                    guild_id: GUILD,
                    as_of: now,
                    channels: &visible,
                }),
            },
            |edge| {
                assert_eq!(edge, *target);
                reads += 1;
                let sample = translated.expect("a stale plan or missing grant must not reach text");
                if matches!(fields, Fields::Missing) {
                    return None;
                }
                let (card, reminder) = labels.get_or_init(|| {
                    (
                        format!("Début {}", text(sample, "start_discord")),
                        format!("Rappel {}", text(sample, "reminder_discord")),
                    )
                });
                let mut original = ResetPreview {
                    as_of: now,
                    target: *target,
                    event_card: &when,
                    reminder: &due,
                };
                let mut copy = ResetPreview {
                    event_card: card,
                    reminder,
                    ..original
                };
                match fields {
                    Fields::WrongChannel => {
                        copy.target.target_channel_id = text(other, "destination")
                    }
                    Fields::Stale => original.as_of -= Duration::from_secs(1),
                    _ => {}
                }
                Some((original, copy))
            },
        );
        (matched, reads)
    };
    let fields = Fields::Current;
    let denied = |decisions: &[EventMeshAccess<'_>]| {
        assert_eq!(probe(decisions, &clear, fields), (false, 0));
    };
    for i in 0..clear.len() {
        let mut blocked = clear;
        blocked[i].opted_out = true;
        assert_eq!(probe(&[approved], &blocked, fields), (false, 0));
    }
    assert_eq!(probe(&[approved], &clear[..3], fields), (false, 0));
    let mut sibling = clear;
    sibling[1].subject = Subject::Channel(text(other, "destination"));
    assert_eq!(probe(&[approved], &sibling, fields), (false, 0));
    denied(&[]);
    denied(&[EventMeshAccess {
        author_id: "other-author",
        ..approved
    }]);
    denied(&[approved, approved]);
    denied(&[EventMeshAccess {
        event_visible: false,
        ..approved
    }]);
    denied(&[EventMeshAccess {
        translation_authorized: false,
        ..approved
    }]);
    denied(&[EventMeshAccess {
        message_content_confirmed: false,
        ..approved
    }]);
    denied(&[EventMeshAccess {
        as_of: now - Duration::from_secs(1),
        ..approved
    }]);
    let (valid, reads) = probe(&[approved], &clear, fields);
    assert_eq!(reads, usize::from(translated.is_some()));
    if valid {
        for test in [Fields::Missing, Fields::WrongChannel, Fields::Stale] {
            assert_eq!(probe(&[approved], &clear, test), (false, 1));
        }
    }
    valid.then(|| (target.target_channel_id.into(), when, due))
}

#[test]
fn one_reset_two_rosters_and_an_independent_edit_then_cancellation() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../dashboard/tests/fixtures/reset-slots.json"
    ))
    .unwrap();
    let reset = UNIX_EPOCH + Duration::from_secs(1_798_934_400);
    assert_eq!(fixture["guild"], GUILD);
    assert_eq!(fixture["reset_seconds"], 1_798_934_400_u64);
    let [a, b] = fixture["teams"].as_array().unwrap().as_slice() else {
        panic!("two teams required")
    };
    for field in [
        "instance",
        "channel",
        "message",
        "mesh",
        "reminder",
        "destination",
    ] {
        assert_ne!(a[field], b[field]);
    }
    let first = reset - Duration::from_secs(3600);
    let second = reset + Duration::from_secs(3600);
    let edited = second + Duration::from_secs(1800);
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    for (team, other, hours, start) in [(a, b, -1, first), (b, a, 1, second)] {
        assert_eq!(team["reset_hours"], hours);
        let series = preview_series(
            GUILD,
            SeriesDraft {
                guild_id: GUILD,
                timezone: "UTC",
                start_at: start,
                end_at: None,
                recurrence_rule: text(team, "rule"),
            },
            reset,
        )
        .unwrap();
        assert_eq!(series.len(), 44);
        for (week, slot) in series.iter().enumerate() {
            assert_eq!(
                slot.start_at,
                start + Duration::from_secs(week as u64 * 7 * 86_400)
            );
        }
        let early = start - NOTICE - Duration::from_secs(1);
        let key = format!("event:reminder:{}:15", text(team, "instance"));
        let before = [row(team, &key, start, early)];
        let (destination, when, due) = mesh_example(
            &active,
            2,
            team,
            other,
            series[0].start_at,
            before[0],
            Some(team),
        )
        .unwrap();
        assert_eq!(team["destination"], destination);
        assert_eq!(team["start_discord"], when);
        assert_eq!(team["reminder_discord"], due);
        assert!(mesh_example(&active, 2, team, other, start, before[0], Some(other)).is_none());
        assert!(mesh_example(&active, 3, team, other, start, before[0], None).is_none());
        let target = channel_for(&active, text(team, "channel"), early, SEND);
        assert!(
            check_reminder(GUILD, text(team, "reminder"), early, target, |_, _| &before).is_none()
        );
    }

    let a_key = format!("event:reminder:{}:15", text(a, "instance"));
    let b_key = format!("event:reminder:{}:15", text(b, "instance"));
    let a_at = first - NOTICE;
    let b_at = second - NOTICE;
    let at = |when| [row(b, &b_key, second, when), row(a, &a_key, first, when)];
    let at_a = at(a_at);
    let at_b = at(b_at);
    let for_a = |now| channel_for(&active, text(a, "channel"), now, SEND);
    let for_b = |now| channel_for(&active, text(b, "channel"), now, SEND);
    let a_job =
        check_reminder(GUILD, text(a, "reminder"), a_at, for_a(a_at), lookup(&at_a)).unwrap();
    assert!(check_reminder(GUILD, text(b, "reminder"), a_at, for_b(a_at), lookup(&at_a)).is_none());
    let b_job =
        check_reminder(GUILD, text(b, "reminder"), b_at, for_b(b_at), lookup(&at_b)).unwrap();
    assert!(a_job.idempotency_key() != b_job.idempotency_key());
    let now = edited - NOTICE;
    let a_roster = roster(a, now);
    let b_roster = roster(b, now);
    let count = |instance: EventInstance<'_>, rows: &[RsvpRow<'_>]| {
        preview_rsvps(
            RsvpSnapshot {
                guild_id: GUILD,
                event_instance_id: instance.id,
                as_of: now,
            },
            instance,
            Some(rows),
        )
    };
    assert_eq!(count(at_a[1].instance, &a_roster).unwrap().going, 2);
    assert_eq!(count(at_b[0].instance, &b_roster).unwrap().going, 1);
    assert!(a_roster.iter().all(|r| r.user_id != b_roster[0].user_id));
    assert!(count(at_a[1].instance, &b_roster).is_none());
    assert!(count(at_b[0].instance, &a_roster).is_none());
    let combined = [a_roster.clone(), b_roster.clone()].concat();
    assert!(count(at_a[1].instance, &combined).is_none());

    // Both jobs are now due. Changing just B's timestamp keeps its key,
    // so the old B check must fail on the current row, independently of A.
    let mut changed = at(now);
    let again = |table: &[ReminderRow<'_>]| {
        assert!(a_job.eligible_for_retry(GUILD, now, for_a(now), lookup(table)));
        assert!(!a_job.eligible_for_retry(GUILD, now, for_b(now), |_, _| unreachable!()));
        assert_eq!(count(table[1].instance, &a_roster).unwrap().going, 2);
        let (destination, when, due) =
            mesh_example(&active, 2, a, b, first, table[1], Some(a)).unwrap();
        assert_eq!(a["destination"], destination);
        assert_eq!(a["start_discord"], when);
        assert_eq!(a["reminder_discord"], due);
    };
    again(&changed);
    assert!(b_job.eligible_for_retry(GUILD, now, for_b(now), lookup(&changed)));
    changed[0].reminder.scheduled_at = edited - NOTICE;
    assert!(!b_job.eligible_for_retry(GUILD, now, for_b(now), lookup(&changed)));
    let new_b = check_reminder(
        GUILD,
        text(b, "reminder"),
        now,
        for_b(now),
        lookup(&changed),
    )
    .unwrap();
    assert!(new_b.idempotency_key() == b_job.idempotency_key());
    assert_eq!(count(changed[0].instance, &b_roster).unwrap().going, 1);
    let (destination, when, due) = mesh_example(
        &active,
        2,
        b,
        a,
        edited,
        changed[0],
        Some(&fixture["edit_b"]),
    )
    .unwrap();
    assert_eq!(b["destination"], destination);
    assert_eq!(fixture["edit_b"]["start_discord"], when);
    assert_eq!(fixture["edit_b"]["reminder_discord"], due);
    again(&changed);
    assert!(new_b.eligible_for_retry(GUILD, now, for_b(now), lookup(&changed)));
    let mut cancelled = changed;
    cancelled[0].instance.status = "cancelled";
    assert!(!new_b.eligible_for_retry(GUILD, now, for_b(now), lookup(&cancelled)));
    again(&cancelled);
    assert!(mesh_example(&active, 2, b, a, edited, changed[0], Some(b)).is_none());
    assert!(mesh_example(&active, 2, b, a, edited, cancelled[0], None).is_none());

    let without = |module| {
        let mut reduced = rows(GUILD, 2, "live", &["active"]);
        reduced.entitlements.retain(|e| e.module_id != module);
        plan(reduced)
    };
    let denied = without("events");
    for target in [
        channel_for(&denied, text(a, "channel"), now, SEND),
        channel_for(&active, text(a, "channel"), now, &[]),
    ] {
        assert!(!a_job.eligible_for_retry(GUILD, now, target, |_, _| unreachable!()));
    }
    assert!(mesh_example(&denied, 3, a, b, first, changed[1], None).is_none());
    let no_mesh = without("translations-and-language-mesh");
    assert!(mesh_example(&no_mesh, 3, a, b, first, changed[1], None).is_none());
    assert!(a_job.eligible_for_retry(
        GUILD,
        now,
        channel_for(&no_mesh, text(a, "channel"), now, SEND),
        lookup(&cancelled)
    ));
}
