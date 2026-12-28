//! Matching a placeholder on both sides cannot establish a concrete subject.
//! Exercise the public callers of the shared operation-key check.
use std::time::UNIX_EPOCH;
use tjarvis_modules::{auto_responder::*, events::*, moderation::*, tickets::*, verification::*};

#[test]
fn ticket_keys_require_a_concrete_guild_panel_opener_and_interaction() {
    let intake = |[guild_id, panel_id, opener_user_id, interaction_id]: [&str; 4]| {
        preflight_intake(
            guild_id,
            TicketPanel {
                guild_id,
                panel_id,
                enabled: true,
            },
            TicketInteraction {
                guild_id,
                panel_id,
                opener_user_id,
                interaction_id,
            },
        )
    };
    let concrete = ["guild", "panel", "member", "interaction"];
    assert!(intake(concrete).is_ok());
    for i in 0..concrete.len() {
        let mut ids = concrete;
        ids[i] = "*";
        assert_eq!(intake(ids), Err(IntakeError::InvalidIdentifier));
    }
}

#[test]
fn a_matching_capability_cannot_validate_a_wildcard_ban_case() {
    let ban = |[guild_id, target_user_id, case_id]: [&str; 3]| {
        preflight_ban(
            guild_id,
            BanCase {
                guild_id,
                target_user_id,
                case_id,
            },
            Some(BanCheck {
                guild_id,
                target_user_id,
                ban_capability: BanCapability::Granted,
                target_role: TargetRole::BelowBot,
            }),
        )
    };
    let concrete = ["guild", "member", "case"];
    assert!(ban(concrete).is_ok());
    for i in 0..concrete.len() {
        let mut ids = concrete;
        ids[i] = "*";
        assert_eq!(ban(ids), Err(BanBlock::InvalidKeySegment));
    }
}

#[test]
fn a_due_time_and_matching_reminder_key_still_need_a_concrete_occurrence() {
    let due = |guild_id: &str, id: &str| {
        let key = format!("event:reminder:{id}:15");
        select_due_reminder(
            guild_id,
            EventInstance {
                guild_id,
                id,
                status: "scheduled",
            },
            EventReminder {
                event_instance_id: id,
                offset_minutes: 15,
                scheduled_at: UNIX_EPOCH,
                sent_at: None,
                status: "scheduled",
                idempotency_key: &key,
            },
            UNIX_EPOCH,
        )
        .is_some()
    };
    assert!(due("guild", "instance"));
    assert!(!due("*", "instance"));
    assert!(!due("guild", "*"));
}

#[test]
fn a_counter_cannot_belong_to_a_wildcard_guild() {
    let compare = |guild_id: &str| {
        check_join_rate(
            guild_id,
            JoinRateConfig {
                guild_id,
                enabled: true,
                join_rate_window_seconds: 30,
                join_rate_threshold: 5,
            },
            Some(true),
            Some(JoinRateSnapshot {
                guild_id,
                join_rate_window_seconds: 30,
                join_count: 6,
                as_of: UNIX_EPOCH,
                current_and_complete: true,
            }),
            UNIX_EPOCH,
        )
    };
    assert_eq!(compare("guild"), Ok(JoinRate::ThresholdExceeded));
    assert_eq!(compare("*"), Err(JoinRateBlock::InvalidGuild));
}

#[test]
fn a_wildcard_identity_stops_before_content_but_a_star_can_be_a_literal() {
    let evaluate = |[guild_id, group_id, id]: [&str; 3], eligible: bool| {
        match_literal(
            TriggerContext {
                trusted_guild_id: guild_id,
                module_enabled: true,
                message_content_intent: Some(true),
            },
            TriggerGroup {
                guild_id,
                id: group_id,
                enabled: true,
            },
            TriggerRule {
                guild_id,
                group_id,
                id,
                enabled: true,
                trigger_type: "exact",
                pattern: "*",
                response_type: "text",
                cooldown_seconds: 0,
            },
            MessageEvent {
                guild_id,
                event_type: "MESSAGE_CREATE",
                source: MessageSource::OriginalHuman,
                content_complete: true,
            },
            || {
                assert!(eligible, "wildcard identity reached the content reader");
                Some("*")
            },
        )
    };
    let concrete = ["guild", "group", "rule"];
    assert_eq!(evaluate(concrete, true), MatchOutcome::Matched);
    for i in 0..concrete.len() {
        let mut ids = concrete;
        ids[i] = "*";
        assert_eq!(evaluate(ids, false), MatchOutcome::Ineligible);
    }
}
