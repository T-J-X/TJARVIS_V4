use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReconnectTrigger {
    MissingHeartbeatAck,
    TransportError,
    InvalidSession,
    Unknown { code: Option<u16>, detail: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReconnectPolicyDecision {
    RetryAfter { attempt: u32, delay_ms: u64 },
    Reidentify { attempt: u32, delay_ms: u64 },
    GiveUp { reason: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconnectPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
    pub jitter_ratio_percent: u32,
}

impl Default for ReconnectPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 8,
            base_delay_ms: 250,
            max_delay_ms: 30_000,
            jitter_ratio_percent: 20,
        }
    }
}

impl ReconnectPolicy {
    pub fn decide(&self, trigger: &ReconnectTrigger, attempt: u32) -> ReconnectPolicyDecision {
        if attempt >= self.max_attempts {
            // Unknown details can contain arbitrary remote text.
            let kind = match trigger {
                ReconnectTrigger::MissingHeartbeatAck => "MissingHeartbeatAck",
                ReconnectTrigger::TransportError => "TransportError",
                ReconnectTrigger::InvalidSession => "InvalidSession",
                ReconnectTrigger::Unknown { .. } => "Unknown",
            };
            return ReconnectPolicyDecision::GiveUp {
                reason: format!("max reconnect attempts reached {kind}"),
            };
        }

        let (base, upper) = self.delay_bounds(attempt);
        let delay_ms = if base == upper {
            base
        } else {
            rand::random_range(base..=upper)
        };

        if matches!(trigger, ReconnectTrigger::InvalidSession) {
            return ReconnectPolicyDecision::Reidentify { attempt, delay_ms };
        }

        ReconnectPolicyDecision::RetryAfter { attempt, delay_ms }
    }

    fn delay_bounds(&self, attempt: u32) -> (u64, u64) {
        let exponential = self.base_delay_ms.saturating_mul(1_u64 << attempt.min(16));
        let base = exponential.min(self.max_delay_ms);
        // Cap the additive jitter before sampling. Multiplying a u64 delay by
        // a u32 percentage fits in u128 even at the largest configured values.
        let span = u128::from(base) * u128::from(self.jitter_ratio_percent) / 100;
        let remaining = self.max_delay_ms - base;
        let jitter = span.min(u128::from(remaining)) as u64;
        (base, base + jitter)
    }
}

#[cfg(test)]
mod tests {
    use super::ReconnectPolicy;

    #[test]
    fn jitter_has_room_to_vary_only_within_the_configured_cap() {
        let mut policy = ReconnectPolicy::default();
        assert_eq!(policy.delay_bounds(0), (250, 300));
        assert_eq!(policy.delay_bounds(6), (16_000, 19_200));
        assert_eq!(policy.delay_bounds(7), (30_000, 30_000));
        policy.max_delay_ms = 251;
        assert_eq!(policy.delay_bounds(0), (250, 251));
        policy.max_delay_ms = 0;
        assert_eq!(policy.delay_bounds(0), (0, 0));

        policy.max_delay_ms = u64::MAX;
        policy.base_delay_ms = u64::MAX - 1;
        policy.jitter_ratio_percent = u32::MAX;
        assert_eq!(policy.delay_bounds(0), (u64::MAX - 1, u64::MAX));
        assert_eq!(policy.delay_bounds(1), (u64::MAX, u64::MAX));
    }
}
