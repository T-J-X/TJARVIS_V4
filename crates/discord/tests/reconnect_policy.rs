use tjarvis_discord::gateway::{
    ReconnectPolicy, ReconnectPolicyDecision as Decision, ReconnectTrigger as Trigger,
};

fn triggers() -> [Trigger; 4] {
    [
        Trigger::MissingHeartbeatAck,
        Trigger::TransportError,
        Trigger::InvalidSession,
        Trigger::Unknown {
            code: None,
            detail: "synthetic".into(),
        },
    ]
}

fn delay(policy: &ReconnectPolicy, trigger: &Trigger, index: u32) -> u64 {
    let (attempt, delay_ms) = match (trigger, policy.decide(trigger, index)) {
        (Trigger::InvalidSession, Decision::Reidentify { attempt, delay_ms })
        | (
            Trigger::MissingHeartbeatAck | Trigger::TransportError | Trigger::Unknown { .. },
            Decision::RetryAfter { attempt, delay_ms },
        ) => (attempt, delay_ms),
        _ => panic!("wrong reconnect action at attempt {index}"),
    };
    assert_eq!(attempt, index);
    delay_ms
}

#[test]
fn zero_jitter_preserves_backoff_and_stops_at_the_attempt_limit() {
    let policy = ReconnectPolicy {
        max_attempts: 4,
        base_delay_ms: 3,
        max_delay_ms: 10,
        jitter_ratio_percent: 0,
    };
    for trigger in triggers() {
        for (index, expected) in [(0, 3), (1, 6), (2, 10), (3, 10)] {
            assert_eq!(delay(&policy, &trigger, index), expected);
        }
        for index in [4, 5, u32::MAX] {
            assert!(matches!(
                policy.decide(&trigger, index),
                Decision::GiveUp { .. }
            ));
        }
    }
}

#[test]
fn final_delay_is_capped_even_when_only_jitter_would_cross_the_limit() {
    let near_cap = ReconnectPolicy {
        base_delay_ms: 999,
        max_delay_ms: 1_000,
        ..ReconnectPolicy::default()
    };
    for policy in [ReconnectPolicy::default(), near_cap] {
        for trigger in triggers() {
            for index in 0..policy.max_attempts {
                let ms = delay(&policy, &trigger, index);
                assert!(
                    ms <= policy.max_delay_ms,
                    "over cap at attempt {index}: {ms}"
                );
            }
        }
    }
}

#[test]
fn saturated_backoff_cannot_panic_or_wrap_to_a_short_retry() {
    let policy = ReconnectPolicy {
        max_attempts: u32::MAX,
        base_delay_ms: u64::MAX / 2 + 1,
        max_delay_ms: u64::MAX,
        ..ReconnectPolicy::default()
    };
    for trigger in triggers() {
        for index in [1, 16, u32::MAX - 1] {
            let ms = delay(&policy, &trigger, index);
            assert!(
                ms >= policy.base_delay_ms,
                "delay wrapped at attempt {index}"
            );
        }
    }
}

#[test]
fn exhausted_unknown_trigger_reason_is_independent_of_untrusted_detail() {
    let policy = ReconnectPolicy::default();
    for code in [None, Some(1234)] {
        let reason_for = |detail: &str| {
            let trigger = Trigger::Unknown {
                code,
                detail: detail.into(),
            };
            let Decision::GiveUp { reason } = policy.decide(&trigger, policy.max_attempts) else {
                panic!("expected terminal decision");
            };
            assert!(!reason.trim().is_empty());
            assert!(
                !reason.contains("qa-detail"),
                "reason echoed trigger detail"
            );
            reason
        };
        let baseline = reason_for("");
        for detail in ["qa-detail-alpha", "qa-detail-beta\r\nsecond line", "🔧"] {
            assert!(reason_for(detail) == baseline, "reason changed with detail");
        }
    }
}
