//! Synthetic routing and private count observations. The caller verifies
//! membership for one subject, freshness and intent independently of the wire.
//! No stored counter, atomic replay protection, announcement or reward.
use super::{
    exercise, json, plan, rows, scoped, CompiledRuntimeConfig, Event, Excluded, InvalidScope,
    RawGatewayEvent, Subscribed,
};
use tjarvis_modules::goals::{
    observe_membership, preview_progress_bar, ChangeEvidence, Crossing, GoalProgress,
    MembershipChange, ProgressObservation,
};

const MODULE: &str = "community-goals-and-milestones";
const PRIOR: GoalProgress<'static> = GoalProgress {
    guild_id: "a",
    goal_id: "members",
    current: 99,
    target: 100,
};
const JOIN: MembershipChange<'static> = MembershipChange {
    guild_id: "a",
    goal_id: PRIOR.goal_id,
    was_member: Some(false),
    is_member: Some(true),
    evidence: ChangeEvidence::VerifiedFresh,
};

fn member(guild: &str, wire: &str, sequence: u64) -> Event {
    let input = json!({
        "op":0, "t":wire, "s":sequence,
        "d":{"guild_id":guild, "user":{"id":"same-member"}}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&input.to_string()).unwrap()).unwrap()
}

fn routed(
    config: &CompiledRuntimeConfig,
    event: &Event,
    member_intent: Option<bool>,
    prior: Option<GoalProgress<'_>>,
    change: MembershipChange<'_>,
) -> Option<ProgressObservation> {
    exercise(config, MODULE, event, &config.guild_id, Subscribed);
    // A subscription cannot supply a missing intent or a membership delta.
    if member_intent != Some(true)
        || !matches!(
            (event.event_type.as_str(), change.is_member),
            ("GUILD_MEMBER_ADD", Some(true)) | ("GUILD_MEMBER_REMOVE", Some(false))
        )
    {
        return None;
    }
    observe_membership(&config.guild_id, PRIOR.goal_id, prior, change)
}

#[test]
fn a_replayed_join_stays_ineligible_after_the_count_returns_to_99() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let join = member("a", "GUILD_MEMBER_ADD", 17);
    let leave = member("a", "GUILD_MEMBER_REMOVE", 18);
    let replay = member("a", "GUILD_MEMBER_ADD", 19);
    assert_ne!(join.dedupe_key, replay.dedupe_key);
    let preview = |snapshot| preview_progress_bar(&a.guild_id, PRIOR.goal_id, snapshot, 4);
    let below = "███░ 99/100";
    let full = "████ 100/100";
    assert_eq!(preview(None), None);
    assert_eq!(preview(Some(PRIOR)).as_deref(), Some(below));
    let check = |event, mut snapshot: GoalProgress<'static>, change, expected: &str| {
        let observed = routed(&a, event, Some(true), Some(snapshot), change);
        // The aggregate is independently current. A rejected change cannot move it.
        if let Some(update) = observed {
            snapshot.current = update.current;
        }
        assert_eq!(preview(Some(snapshot)).as_deref(), Some(expected));
        observed
    };
    let up = check(&join, PRIOR, JOIN, full).unwrap();
    assert_eq!((up.current, up.crossing), (100, Crossing::Up));
    let reached = GoalProgress {
        current: up.current,
        ..PRIOR
    };
    let duplicate = MembershipChange {
        evidence: ChangeEvidence::Duplicate,
        ..JOIN
    };
    assert_eq!(check(&join, reached, duplicate, full), None);
    let departed = MembershipChange {
        was_member: Some(true),
        is_member: Some(false),
        ..JOIN
    };
    let down = check(&leave, reached, departed, below).unwrap();
    assert_eq!((down.current, down.crossing), (99, Crossing::Down));
    let refreshed = GoalProgress {
        current: down.current,
        ..PRIOR
    };
    assert_eq!(check(&replay, refreshed, duplicate, below), None);
    assert_eq!(
        check(
            &replay,
            refreshed,
            MembershipChange {
                evidence: ChangeEvidence::Unknown,
                ..JOIN
            },
            below,
        ),
        None
    );
    assert_eq!(check(&replay, refreshed, departed, below), None);
}

#[test]
fn identical_goal_and_member_ids_do_not_transfer_progress_between_guilds() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let event = member("b", "GUILD_MEMBER_ADD", 17);
    exercise(&a, MODULE, &event, "a", InvalidScope);
    let prior = GoalProgress {
        guild_id: "b",
        ..PRIOR
    };
    let change = MembershipChange {
        guild_id: "b",
        ..JOIN
    };
    for intent in [None, Some(false)] {
        assert_eq!(routed(&b, &event, intent, Some(prior), change), None);
    }
    let check = |before, delta| routed(&b, &event, Some(true), before, delta);
    assert_eq!(check(None, change), None);
    assert_eq!(check(Some(PRIOR), JOIN), None);
    assert_eq!(check(Some(PRIOR), change), None);
    assert_eq!(check(Some(prior), JOIN), None);
    assert_eq!(
        check(
            Some(prior),
            MembershipChange {
                was_member: None,
                ..change
            }
        ),
        None
    );
    assert_eq!(
        check(Some(prior), change),
        Some(ProgressObservation {
            current: 100,
            crossing: Crossing::Up
        })
    );
    for denied in [
        plan(rows("b", 2, "live", &[])),
        plan(rows("b", 3, "live", &["expired"])),
        plan(rows("b", 4, "disabled", &["active"])),
    ] {
        exercise(&denied, MODULE, &event, "b", Excluded);
        exercise(
            &denied,
            MODULE,
            &member("b", "GUILD_MEMBER_REMOVE", 18),
            "b",
            Excluded,
        );
    }
    for wire in ["GUILD_MEMBER_UPDATE", "INTERACTION_CREATE"] {
        exercise(&b, MODULE, &scoped(wire, "b"), "b", Excluded);
    }
}

#[test]
fn a_join_above_target_keeps_the_complete_total_in_its_own_goal() {
    let active = plan(rows("b", 1, "live", &["active"]));
    let event = member("b", "GUILD_MEMBER_ADD", 17);
    let prior = GoalProgress {
        guild_id: "b",
        current: 100,
        ..PRIOR
    };
    let change = MembershipChange {
        guild_id: "b",
        ..JOIN
    };
    let observed = routed(&active, &event, Some(true), Some(prior), change).unwrap();
    assert_eq!(observed.crossing, Crossing::SameSide);
    let snapshot = GoalProgress {
        current: observed.current,
        ..prior
    };
    let preview = |guild: &str, goal: &str| preview_progress_bar(guild, goal, Some(snapshot), 3);
    assert_eq!(preview(PRIOR.guild_id, PRIOR.goal_id), None);
    assert_eq!(preview(&active.guild_id, "Members"), None);
    assert_eq!(
        preview(&active.guild_id, PRIOR.goal_id).as_deref(),
        Some("███ 101/100")
    );
}
