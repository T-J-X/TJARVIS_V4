//! Offline checks for the Verification and Anti-Raid workflow. The join-rate
//! diagnostic needs no member identities or join history.

pub mod verified_role;
pub mod welcome_channel;

use std::time::SystemTime;

/// Current compiled settings for the independently selected guild.
#[derive(Clone, Copy)]
pub struct JoinRateConfig<'a> {
    pub guild_id: &'a str,
    pub enabled: bool,
    pub join_rate_window_seconds: i32,
    pub join_rate_threshold: i32,
}

/// The platform supplies the aggregate for this exact window. Keep sensitive
/// join data out of logs. Never accept this evidence from a client.
#[derive(Clone, Copy)]
pub struct JoinRateSnapshot<'a> {
    pub guild_id: &'a str,
    pub join_rate_window_seconds: i32,
    pub join_count: u64,
    /// Evaluation instant covered by the trusted counter's aggregate.
    pub as_of: SystemTime,
    /// Only the trusted counter can confirm both freshness and completeness.
    /// Leave false on stale, partial or uncertain observations.
    pub current_and_complete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinRate {
    WithinThreshold,
    ThresholdExceeded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinRateBlock {
    InvalidGuild,
    ScopeMismatch,
    Disabled,
    IntentRequired,
    InvalidConfiguration,
    SnapshotUnavailable,
    WindowMismatch,
}

impl JoinRateBlock {
    /// Report only health labels defined for these conditions. No label
    /// means the diagnostic is still blocked, with no assigned health state.
    pub fn health_state(self) -> Option<&'static str> {
        match self {
            Self::Disabled => Some("disabled"),
            Self::IntentRequired => Some("intent_required"),
            _ => None,
        }
    }
}

/// Compare a current platform count as supplied, without incrementing it.
/// The caller resolves the guild, live settings and GUILD_MEMBERS intent
/// independently of the snapshot. Supply the trusted evaluation instant as
/// `now`. A count from another instant cannot serve an equal-length window.
/// Refresh evidence for every check. Never derive `now` from the count.
///
/// The schema assigns no semantics to nonpositive windows or thresholds.
/// This diagnostic abstains in those cases without inferring an on/off state.
/// Neither outcome authorizes a caller or triggers verification or enforcement.
pub fn check_join_rate(
    trusted_guild_id: &str,
    config: JoinRateConfig<'_>,
    guild_members_intent: Option<bool>,
    snapshot: Option<JoinRateSnapshot<'_>>,
    now: SystemTime,
) -> Result<JoinRate, JoinRateBlock> {
    if !crate::valid_key_segment(trusted_guild_id) || !crate::valid_key_segment(config.guild_id) {
        return Err(JoinRateBlock::InvalidGuild);
    }
    if config.guild_id != trusted_guild_id {
        return Err(JoinRateBlock::ScopeMismatch);
    }
    if !config.enabled {
        return Err(JoinRateBlock::Disabled);
    }
    if guild_members_intent != Some(true) {
        return Err(JoinRateBlock::IntentRequired);
    }
    if config.join_rate_window_seconds <= 0 || config.join_rate_threshold <= 0 {
        return Err(JoinRateBlock::InvalidConfiguration);
    }

    let sample = snapshot
        .filter(|sample| sample.current_and_complete && sample.as_of == now)
        .ok_or(JoinRateBlock::SnapshotUnavailable)?;
    if !crate::valid_key_segment(sample.guild_id) {
        return Err(JoinRateBlock::InvalidGuild);
    }
    if sample.guild_id != trusted_guild_id {
        return Err(JoinRateBlock::ScopeMismatch);
    }
    if sample.join_rate_window_seconds != config.join_rate_window_seconds {
        return Err(JoinRateBlock::WindowMismatch);
    }

    if sample.join_count > config.join_rate_threshold as u64 {
        Ok(JoinRate::ThresholdExceeded)
    } else {
        Ok(JoinRate::WithinThreshold)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const GUILD: &str = "guild-A";
    const CONFIG: JoinRateConfig<'static> = JoinRateConfig {
        guild_id: GUILD,
        enabled: true,
        join_rate_window_seconds: 37,
        join_rate_threshold: 4,
    };
    const SAMPLE: JoinRateSnapshot<'static> = JoinRateSnapshot {
        guild_id: GUILD,
        join_rate_window_seconds: CONFIG.join_rate_window_seconds,
        join_count: 5,
        as_of: UNIX_EPOCH,
        current_and_complete: true,
    };

    fn check(
        config: JoinRateConfig<'_>,
        sample: JoinRateSnapshot<'_>,
    ) -> Result<JoinRate, JoinRateBlock> {
        check_join_rate(GUILD, config, Some(true), Some(sample), UNIX_EPOCH)
    }

    #[test]
    fn compares_the_supplied_count_strictly_without_counting_a_replay() {
        for (join_count, expected) in [
            (0, JoinRate::WithinThreshold),
            (3, JoinRate::WithinThreshold),
            (4, JoinRate::WithinThreshold),
            (5, JoinRate::ThresholdExceeded),
            (u64::MAX, JoinRate::ThresholdExceeded),
        ] {
            let sample = JoinRateSnapshot {
                join_count,
                ..SAMPLE
            };
            assert_eq!(check(CONFIG, sample), Ok(expected));
            assert_eq!(check(CONFIG, sample), Ok(expected));
        }
    }

    #[test]
    fn rechecks_the_current_threshold_without_narrowing_the_count() {
        let config = JoinRateConfig {
            join_rate_threshold: i32::MAX,
            ..CONFIG
        };
        assert_eq!(check(CONFIG, SAMPLE), Ok(JoinRate::ThresholdExceeded));
        assert_eq!(check(config, SAMPLE), Ok(JoinRate::WithinThreshold));
        let sample = JoinRateSnapshot {
            join_count: i32::MAX as u64 + 1,
            ..SAMPLE
        };
        assert_eq!(check(config, sample), Ok(JoinRate::ThresholdExceeded));
    }

    #[test]
    fn unknown_or_missing_member_intent_blocks_even_without_a_counter() {
        for intent in [None, Some(false)] {
            for sample in [None, Some(SAMPLE)] {
                let block = check_join_rate(GUILD, CONFIG, intent, sample, UNIX_EPOCH).unwrap_err();
                assert_eq!(block, JoinRateBlock::IntentRequired);
                assert_eq!(block.health_state(), Some("intent_required"));
            }
        }
    }

    #[test]
    fn disabled_configuration_never_compares_an_available_count() {
        let disabled = JoinRateConfig {
            enabled: false,
            ..CONFIG
        };
        let block = check(disabled, SAMPLE).unwrap_err();
        assert_eq!(block, JoinRateBlock::Disabled);
        assert_eq!(block.health_state(), Some("disabled"));
    }

    #[test]
    fn unavailable_stale_or_partial_counts_are_never_treated_as_zero() {
        let stale = JoinRateSnapshot {
            current_and_complete: false,
            ..SAMPLE
        };
        for sample in [None, Some(stale)] {
            let block = check_join_rate(GUILD, CONFIG, Some(true), sample, UNIX_EPOCH).unwrap_err();
            assert_eq!(block, JoinRateBlock::SnapshotUnavailable);
            assert_eq!(block.health_state(), None);
        }
    }

    #[test]
    fn guild_scope_is_exact_even_if_the_config_and_count_agree() {
        let other_config = JoinRateConfig {
            guild_id: "guild-a",
            ..CONFIG
        };
        let other_sample = JoinRateSnapshot {
            guild_id: "guild-a",
            ..SAMPLE
        };
        for (config, sample) in [
            (CONFIG, other_sample),
            (other_config, SAMPLE),
            (other_config, other_sample),
        ] {
            assert_eq!(check(config, sample), Err(JoinRateBlock::ScopeMismatch));
        }
    }

    #[test]
    fn malformed_scope_cannot_match_itself() {
        for bad in ["", " a", "a ", "a b", "a:b", "a\nb", "a\0b", "a\u{a0}b"] {
            let config = JoinRateConfig {
                guild_id: bad,
                ..CONFIG
            };
            let sample = JoinRateSnapshot {
                guild_id: bad,
                ..SAMPLE
            };
            assert_eq!(
                check_join_rate(bad, config, Some(true), Some(sample), UNIX_EPOCH),
                Err(JoinRateBlock::InvalidGuild)
            );
            assert_eq!(check(config, SAMPLE), Err(JoinRateBlock::InvalidGuild));
            assert_eq!(check(CONFIG, sample), Err(JoinRateBlock::InvalidGuild));
        }
    }

    #[test]
    fn equal_length_windows_require_a_count_for_the_exact_evaluation_instant() {
        let later = UNIX_EPOCH + Duration::from_micros(1);
        let refreshed = JoinRateSnapshot {
            as_of: later,
            join_count: 3,
            ..SAMPLE
        };
        let read = |sample, now| check_join_rate(GUILD, CONFIG, Some(true), Some(sample), now);

        assert_eq!(read(SAMPLE, UNIX_EPOCH), Ok(JoinRate::ThresholdExceeded));
        assert_eq!(read(SAMPLE, later), Err(JoinRateBlock::SnapshotUnavailable));
        assert_eq!(
            read(refreshed, UNIX_EPOCH),
            Err(JoinRateBlock::SnapshotUnavailable)
        );
        assert_eq!(read(refreshed, later), Ok(JoinRate::WithinThreshold));
    }

    #[test]
    fn changing_the_window_requires_a_new_matching_sample() {
        let config = JoinRateConfig {
            join_rate_window_seconds: CONFIG.join_rate_window_seconds + 1,
            ..CONFIG
        };
        assert_eq!(check(config, SAMPLE), Err(JoinRateBlock::WindowMismatch));
        let current = JoinRateSnapshot {
            join_rate_window_seconds: config.join_rate_window_seconds,
            ..SAMPLE
        };
        assert_eq!(check(config, current), Ok(JoinRate::ThresholdExceeded));
        assert_eq!(check(CONFIG, current), Err(JoinRateBlock::WindowMismatch));
    }

    #[test]
    fn matching_nonpositive_windows_and_nonpositive_thresholds_abstain() {
        for value in [i32::MIN, -1, 0] {
            let window = JoinRateConfig {
                join_rate_window_seconds: value,
                ..CONFIG
            };
            let sample = JoinRateSnapshot {
                join_rate_window_seconds: value,
                ..SAMPLE
            };
            let threshold = JoinRateConfig {
                join_rate_threshold: value,
                ..CONFIG
            };
            assert_eq!(
                check(window, sample),
                Err(JoinRateBlock::InvalidConfiguration)
            );
            assert_eq!(
                check(threshold, SAMPLE),
                Err(JoinRateBlock::InvalidConfiguration)
            );
        }
    }
}
