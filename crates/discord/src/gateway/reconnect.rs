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
            return ReconnectPolicyDecision::GiveUp {
                reason: format!("max reconnect attempts reached {:?}", trigger),
            };
        }

        let exponential = self.base_delay_ms.saturating_mul(1_u64 << attempt.min(16));
        let mut delay_ms = exponential.min(self.max_delay_ms);
        delay_ms += self.jitter(delay_ms);

        if matches!(trigger, ReconnectTrigger::InvalidSession) {
            return ReconnectPolicyDecision::Reidentify { attempt, delay_ms };
        }

        ReconnectPolicyDecision::RetryAfter { attempt, delay_ms }
    }

    fn jitter(&self, base_delay_ms: u64) -> u64 {
        let span = (base_delay_ms.saturating_mul(self.jitter_ratio_percent as u64)) / 100;
        if span == 0 {
            return 0;
        }
        span / 2
    }
}
