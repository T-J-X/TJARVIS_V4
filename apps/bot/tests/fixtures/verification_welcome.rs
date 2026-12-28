//! Synthetic channel diagnostics only. Member intent is confirmed separately.
//! No challenge, role decision, message or welcome delivery.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use tjarvis_modules::verification::welcome_channel::{
    check_welcome_channel, WelcomeChannelCheck as Check, WelcomeChannelConfig as Config,
};

const MODULE: &str = "verification-and-anti-raid";
const JOIN: &str = "GUILD_MEMBER_ADD";
const UPDATE: &str = "GUILD_MEMBER_UPDATE";
const MEMBER: &str = "shared-member";
const SETTING: Config<'static> = Config {
    guild_id: "a",
    enabled: true,
    welcome_channel_id: Some("shared-channel"),
    as_of: UNIX_EPOCH,
};
const VISIBLE: Check<'static> = Check {
    guild_id: "a",
    user_id: MEMBER,
    channel_id: "shared-channel",
    as_of: UNIX_EPOCH,
    current_unverified_member: true,
    visible_to_member: Some(true),
    bot_accessible: Some(true),
    bot_can_send: Some(true),
};

#[derive(Debug, PartialEq)]
enum Outcome {
    Excluded,
    Unconfirmed,
    Checked(bool),
}
use Outcome::*;

struct Diagnostic<'a> {
    member: Option<(&'a str, &'a str, SystemTime)>,
    now: SystemTime,
    settings: &'a [Config<'a>],
    checks: &'a [Check<'a>],
    outcome: Cell<Option<Outcome>>,
}

impl Dispatcher for Diagnostic<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordMessagesSend]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        // The frame can contradict a trusted read, never supply one.
        let outcome = match self.member {
            Some((guild, user, at))
                if at == self.now
                    && context.guild_id.as_deref() == Some(guild)
                    && event.payload["user"]["id"].as_str() == Some(user) =>
            {
                Checked(check_welcome_channel(
                    guild,
                    user,
                    self.now,
                    self.settings,
                    self.checks,
                ))
            }
            _ => Unconfirmed,
        };
        assert!(self.outcome.replace(Some(outcome)).is_none());
        DispatchResult::Dispatched
    }
}

fn inspect(
    config: &CompiledRuntimeConfig,
    wire: &str,
    now: SystemTime,
    member: Option<(&str, &str, SystemTime)>,
    settings: &[Config<'_>],
    checks: &[Check<'_>],
) -> Outcome {
    let event = frame(
        wire,
        json!({"guild_id": config.guild_id, "user": {"id": MEMBER}}),
    );
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![Capability::DiscordMessagesSend],
    };
    let probe = Diagnostic {
        member,
        now,
        settings,
        checks,
        outcome: Cell::new(None),
    };
    match (
        dispatch_compiled(config, &probe, &event, &context),
        probe.outcome.take(),
    ) {
        (DispatchResult::Ignored, None) => Excluded,
        (DispatchResult::Dispatched, Some(outcome)) => outcome,
        _ => panic!("unexpected verification callback"),
    }
}

#[test]
fn visible_welcome_channel_cannot_replace_the_typed_send_capability() {
    let active = plan(rows("a", 1, "live", &["active"]));
    let probe = Diagnostic {
        member: Some(("a", MEMBER, UNIX_EPOCH)),
        now: UNIX_EPOCH,
        settings: &[SETTING],
        checks: &[VISIBLE],
        outcome: Cell::new(None),
    };
    for wire in [JOIN, UPDATE] {
        let event = frame(wire, json!({"guild_id": "a", "user": {"id": MEMBER}}));
        let label = Capability::DiscordMessagesSend.as_str();
        for capabilities in [vec![], vec![Capability::Custom(label.into())]] {
            let context = DispatchContext {
                guild_id: Some("a".into()),
                event_sequence: event.sequence,
                shard_id: event.source_shard,
                capabilities,
            };
            assert!(matches!(
                dispatch_compiled(&active, &probe, &event, &context),
                DispatchResult::BlockedByCapability
            ));
            assert_eq!(probe.outcome.take(), None);
        }
    }
}

#[test]
fn a_shared_subject_and_channel_never_supply_a_missing_grant_or_foreign_membership() {
    for (guild, other) in [("a", "b"), ("b", "a")] {
        let mut input = rows(guild, 1, "live", &["active"]);
        let live = plan(input.clone());
        input.entitlements.retain(|grant| grant.module_id != MODULE);
        let locked = plan(input);
        let local = Config {
            guild_id: guild,
            ..SETTING
        };
        let check = Check {
            guild_id: guild,
            ..VISIBLE
        };
        let member = Some((guild, MEMBER, UNIX_EPOCH));
        let join = |config: &CompiledRuntimeConfig, identity, setting, evidence| {
            inspect(config, JOIN, UNIX_EPOCH, identity, &[setting], &[evidence])
        };
        assert_eq!(join(&live, member, local, check), Checked(true));
        assert_eq!(join(&locked, member, local, check), Excluded);
        for unconfirmed in [
            None,
            Some((other, MEMBER, UNIX_EPOCH)),
            Some((guild, "other", UNIX_EPOCH)),
        ] {
            assert_eq!(join(&live, unconfirmed, local, check), Unconfirmed);
        }
        let foreign = Config {
            guild_id: other,
            ..local
        };
        let swapped = Check {
            guild_id: other,
            ..check
        };
        assert_eq!(join(&live, member, foreign, swapped), Checked(false));
        assert_eq!(join(&live, member, foreign, check), Checked(false));
        assert_eq!(join(&live, member, local, swapped), Checked(false));
    }
}

#[test]
fn a_role_change_requires_fresh_member_visibility_even_when_the_bot_can_send() {
    let active = plan(rows("a", 1, "live", &["active"]));
    let before = Some(("a", MEMBER, UNIX_EPOCH));
    assert_eq!(
        inspect(&active, JOIN, UNIX_EPOCH, before, &[SETTING], &[VISIBLE]),
        Checked(true)
    );

    let now = UNIX_EPOCH + Duration::from_micros(1);
    let current = Some(("a", MEMBER, now));
    let setting = Config {
        as_of: now,
        ..SETTING
    };
    let visible = Check {
        as_of: now,
        ..VISIBLE
    };
    let hidden = Check {
        visible_to_member: Some(false),
        ..visible
    };
    let refresh = |checks: &[Check<'_>]| inspect(&active, UPDATE, now, current, &[setting], checks);
    assert_eq!(
        inspect(&active, UPDATE, now, before, &[setting], &[visible]),
        Unconfirmed
    );
    assert_eq!(
        inspect(&active, UPDATE, now, current, &[SETTING], &[visible]),
        Checked(false)
    );
    assert_eq!(refresh(&[VISIBLE]), Checked(false));
    assert_eq!(refresh(&[hidden]), Checked(false));
    for mixed in [[hidden, visible], [visible, hidden]] {
        assert_eq!(refresh(&mixed), Checked(false));
    }
    // The route's typed capability cannot override the channel's effective denial.
    let blocked = Check {
        bot_can_send: Some(false),
        ..visible
    };
    assert_eq!(refresh(&[blocked]), Checked(false));
    assert_eq!(refresh(&[visible]), Checked(true));
    let finished = Check {
        current_unverified_member: false,
        ..visible
    };
    assert_eq!(refresh(&[finished]), Checked(false));
}
