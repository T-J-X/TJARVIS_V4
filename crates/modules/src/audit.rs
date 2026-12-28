//! Offline staff-channel health and private audit metadata summaries.
//! The channel check uses no event, actor, message body or webhook data.

pub mod summary;

use std::time::SystemTime;

/// Current projection of the guild's default audit destination.
#[derive(Clone, Copy)]
pub struct LogDestination<'a> {
    pub guild_id: &'a str,
    pub enabled: bool,
    pub default_log_channel_id: Option<&'a str>,
    pub as_of: SystemTime,
}

/// Independent platform confirmations for this exact guild and channel.
/// Unknown visibility or posting access cannot count as confirmation.
#[derive(Clone, Copy)]
pub struct StaffChannelCheck<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub staff_only_confirmed: bool,
    pub postable_confirmed: bool,
    pub as_of: SystemTime,
}

/// Supply all results for the selected guild's settings and the exact
/// configured channel, including denials. Pass an empty slice for an
/// incomplete lookup or pending refresh. Both `as_of` values describe the
/// trusted evaluation instant, independent of when settings last changed.
///
/// Recheck after channel, role or configuration changes. A match confers
/// no access to history and no authority to send a notification.
#[must_use]
pub fn check_default_log_channel(
    trusted_guild_id: &str,
    now: SystemTime,
    settings: &[LogDestination<'_>],
    checks: &[StaffChannelCheck<'_>],
) -> bool {
    let ([config], [channel]) = (settings, checks) else {
        return false;
    };
    config.enabled
        && config.as_of == now
        && channel.as_of == now
        && crate::valid_key_segment(trusted_guild_id)
        && config.guild_id == trusted_guild_id
        && channel.guild_id == trusted_guild_id
        && crate::valid_key_segment(channel.channel_id)
        && config.default_log_channel_id == Some(channel.channel_id)
        && channel.staff_only_confirmed
        && channel.postable_confirmed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const GUILD: &str = "guild-A";
    const CONFIG: LogDestination<'static> = LogDestination {
        guild_id: GUILD,
        enabled: true,
        default_log_channel_id: Some("staff-A"),
        as_of: UNIX_EPOCH,
    };
    const CHANNEL: StaffChannelCheck<'static> = StaffChannelCheck {
        guild_id: GUILD,
        channel_id: "staff-A",
        staff_only_confirmed: true,
        postable_confirmed: true,
        as_of: UNIX_EPOCH,
    };

    fn check(settings: &[LogDestination<'_>], checks: &[StaffChannelCheck<'_>]) -> bool {
        check_default_log_channel(GUILD, UNIX_EPOCH, settings, checks)
    }

    #[test]
    fn disabled_unconfigured_or_deleted_destinations_have_no_fallback() {
        assert!(check(&[CONFIG], &[CHANNEL]));
        assert!(!check(&[], &[CHANNEL]));
        assert!(!check(&[CONFIG], &[]));
        let mut config = CONFIG;
        config.enabled = false;
        assert!(!check(&[config], &[CHANNEL]));
        config.enabled = true;
        config.default_log_channel_id = None;
        assert!(!check(&[config], &[CHANNEL]));
    }

    #[test]
    fn ambiguous_results_fail_before_filtering_out_denials() {
        let mut disabled = CONFIG;
        disabled.enabled = false;
        let mut public = CHANNEL;
        public.staff_only_confirmed = false;
        for settings in [[CONFIG, CONFIG], [disabled, CONFIG], [CONFIG, disabled]] {
            assert!(!check(&settings, &[CHANNEL]));
        }
        for checks in [[CHANNEL, CHANNEL], [public, CHANNEL], [CHANNEL, public]] {
            assert!(!check(&[CONFIG], &checks));
        }
    }

    #[test]
    fn settings_and_evidence_must_match_the_independent_guild_and_each_other() {
        let mut config = CONFIG;
        let mut channel = CHANNEL;
        config.guild_id = "guild-a";
        channel.guild_id = "guild-a";
        assert!(!check(&[config], &[CHANNEL]));
        assert!(!check(&[CONFIG], &[channel]));
        assert!(!check(&[config], &[channel]));

        config = CONFIG;
        channel = CHANNEL;
        config.default_log_channel_id = Some("staff-B");
        channel.channel_id = "staff-B";
        assert!(!check(&[config], &[CHANNEL]));
        assert!(!check(&[CONFIG], &[channel]));
        assert!(check(&[config], &[channel]));
    }

    #[test]
    fn malformed_references_fail_even_when_every_source_agrees() {
        for bad in ["", "*", " a", "a ", "a:b", "a\0b", "a\u{a0}b"] {
            let mut config = CONFIG;
            let mut channel = CHANNEL;
            config.guild_id = bad;
            channel.guild_id = bad;
            assert!(!check_default_log_channel(
                bad,
                UNIX_EPOCH,
                &[config],
                &[channel]
            ));
            config = CONFIG;
            channel = CHANNEL;
            config.default_log_channel_id = Some(bad);
            channel.channel_id = bad;
            assert!(!check(&[config], &[channel]));
        }
    }

    #[test]
    fn permission_drift_requires_fresh_privacy_and_posting_confirmations() {
        let later = UNIX_EPOCH + Duration::from_secs(1);
        let recheck =
            |config, channel| check_default_log_channel(GUILD, later, &[config], &[channel]);
        let mut config = CONFIG;
        let mut channel = CHANNEL;
        config.as_of = later;
        channel.as_of = later;
        assert!(!check(&[config], &[channel]));
        assert!(!recheck(CONFIG, CHANNEL));
        assert!(!recheck(config, CHANNEL));
        assert!(!recheck(CONFIG, channel));
        for (private, postable) in [(false, true), (true, false), (false, false)] {
            let mut revoked = channel;
            revoked.staff_only_confirmed = private;
            revoked.postable_confirmed = postable;
            assert!(!recheck(config, revoked));
        }
        assert!(recheck(config, channel));
    }
}
