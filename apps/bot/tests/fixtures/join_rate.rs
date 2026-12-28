//! The worker supplies routing. Test fixtures independently supply the current
//! guild settings, member intent, clock and aggregate. No counter or enforcement runs.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::verification::{
    check_join_rate, JoinRate, JoinRateBlock, JoinRateConfig, JoinRateSnapshot,
};

const MODULE: &str = "verification-and-anti-raid";
const JOIN: &str = "GUILD_MEMBER_ADD";
const SAMPLE: JoinRateSnapshot<'static> = JoinRateSnapshot {
    guild_id: "guild-a",
    join_rate_window_seconds: 60,
    join_count: 11,
    as_of: UNIX_EPOCH,
    current_and_complete: true,
};
type Reading = Result<JoinRate, JoinRateBlock>;

struct Diagnostic<'a> {
    config: JoinRateConfig<'a>,
    intent: Option<bool>,
    sample: Option<JoinRateSnapshot<'a>>,
    now: SystemTime,
    calls: Cell<usize>,
    reading: Cell<Option<Reading>>,
}

impl Dispatcher for Diagnostic<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // The mock only evaluates an aggregate and requests no bot action.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        self.calls.set(self.calls.get() + 1);
        if event.event_type.as_str() != JOIN {
            return DispatchResult::Ignored;
        }
        let guild = context.guild_id.as_deref().expect("scoped join");
        let result = check_join_rate(guild, self.config, self.intent, self.sample, self.now);
        self.reading.set(Some(result));
        DispatchResult::Dispatched
    }
}

fn run(
    config: &CompiledRuntimeConfig,
    wire: &str,
    intent: Option<bool>,
    sample: Option<JoinRateSnapshot<'_>>,
    now: SystemTime,
) -> (DispatchResult, usize, Option<Reading>) {
    // The same synthetic member appears in both guilds. Counts never come
    // from the gateway payload and the callback never records an identity.
    let event = frame(
        wire,
        json!({"guild_id": config.guild_id, "user": {"id": "fixture-member"}}),
    );
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let probe = Diagnostic {
        config: JoinRateConfig {
            guild_id: &config.guild_id,
            enabled: true,
            join_rate_window_seconds: 60,
            join_rate_threshold: 10,
        },
        intent,
        sample,
        now,
        calls: Cell::new(0),
        reading: Cell::new(None),
    };
    let result = dispatch_compiled(config, &probe, &event, &context);
    (result, probe.calls.get(), probe.reading.take())
}

#[test]
fn each_routed_join_needs_its_own_current_guild_window_and_intent() {
    let a = plan(rows("guild-a", 1, "live", &["active"]));
    let b = plan(rows("guild-b", 1, "live", &["active"]));
    let read = |config, intent, sample| {
        let (result, calls, reading) = run(config, JOIN, intent, sample, UNIX_EPOCH);
        assert!(matches!(result, DispatchResult::Dispatched));
        assert_eq!(calls, 1);
        reading.expect("join diagnostic ran")
    };
    let local = JoinRateSnapshot {
        guild_id: "guild-b",
        join_count: 3,
        ..SAMPLE
    };
    assert_eq!(
        read(&a, Some(true), Some(SAMPLE)),
        Ok(JoinRate::ThresholdExceeded)
    );
    assert_eq!(
        read(&b, Some(true), Some(SAMPLE)),
        Err(JoinRateBlock::ScopeMismatch)
    );
    assert_eq!(
        read(&b, Some(true), Some(local)),
        Ok(JoinRate::WithinThreshold)
    );

    let mut incomplete = SAMPLE;
    incomplete.current_and_complete = false;
    for sample in [None, Some(incomplete)] {
        assert_eq!(
            read(&a, Some(true), sample),
            Err(JoinRateBlock::SnapshotUnavailable)
        );
    }
    let mut old_window = SAMPLE;
    old_window.join_rate_window_seconds = 30;
    assert_eq!(
        read(&a, Some(true), Some(old_window)),
        Err(JoinRateBlock::WindowMismatch)
    );
    for intent in [None, Some(false)] {
        let block = read(&a, intent, Some(SAMPLE)).unwrap_err();
        assert_eq!(block, JoinRateBlock::IntentRequired);
        assert_eq!(block.health_state(), Some("intent_required"));
    }
}

#[test]
fn routed_join_rejects_stale_and_future_counts_until_the_window_is_refreshed() {
    let active = plan(rows("guild-a", 1, "live", &["active"]));
    let read = |sample, now| {
        let (result, calls, reading) = run(&active, JOIN, Some(true), Some(sample), now);
        assert!(matches!(result, DispatchResult::Dispatched));
        assert_eq!(calls, 1);
        reading.expect("join diagnostic ran")
    };
    let tick = Duration::from_micros(1);
    let now = UNIX_EPOCH + tick;
    let future = JoinRateSnapshot {
        as_of: now + tick,
        ..SAMPLE
    };
    let refreshed = JoinRateSnapshot {
        as_of: now,
        join_count: 10,
        ..SAMPLE
    };

    assert_eq!(read(SAMPLE, UNIX_EPOCH), Ok(JoinRate::ThresholdExceeded));
    for sample in [SAMPLE, future] {
        assert_eq!(read(sample, now), Err(JoinRateBlock::SnapshotUnavailable));
    }
    assert_eq!(read(refreshed, now), Ok(JoinRate::WithinThreshold));
}

#[test]
fn disabled_or_locked_verification_and_non_joins_never_report_a_rate() {
    use DispatchResult::Ignored;

    let mut input = rows("guild-a", 1, "live", &["active"]);
    let active = plan(input.clone());
    let mut disabled = input.clone();
    disabled
        .guild_modules
        .iter_mut()
        .find(|module| module.module_id == MODULE)
        .unwrap()
        .state = "disabled".into();
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let disabled = plan(disabled);
    let locked = plan(input);
    assert!(disabled.disabled_modules.iter().any(|id| id == MODULE));
    assert!(locked
        .entitlement_locked_modules
        .iter()
        .any(|id| id == MODULE));
    let send = |config: &CompiledRuntimeConfig, wire: &str| {
        run(config, wire, Some(true), Some(SAMPLE), UNIX_EPOCH)
    };
    for config in [&disabled, &locked] {
        assert!(config.event_routes[JOIN]
            .iter()
            .any(|id| id == "onboarding-welcome-and-goodbye"));
        assert!(matches!(send(config, JOIN), (Ignored, 0, None)));
    }
    // Updates reach this module, but a change to a member is not a new join.
    assert!(matches!(
        send(&active, "GUILD_MEMBER_UPDATE"),
        (Ignored, 1, None)
    ));
    assert!(matches!(
        send(&active, "GUILD_MEMBER_REMOVE"),
        (Ignored, 0, None)
    ));
}
