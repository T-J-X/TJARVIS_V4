//! Private, offline readiness check for a direct bot message in the
//! configured verification welcome channel. The member and the bot need
//! separate effective permissions in that channel.

use std::time::SystemTime;

/// Current verification settings evaluated at the caller's trusted instant.
#[derive(Clone, Copy)]
pub struct WelcomeChannelConfig<'a> {
    pub guild_id: &'a str,
    pub enabled: bool,
    pub welcome_channel_id: Option<&'a str>,
    pub as_of: SystemTime,
}

/// Platform observations for one unverified member and one synced channel.
/// Resolve both principals' permissions with channel overwrites applied.
/// Omit challenge content, role lists, risk scores and message data.
#[derive(Clone, Copy)]
pub struct WelcomeChannelCheck<'a> {
    pub guild_id: &'a str,
    pub user_id: &'a str,
    pub channel_id: &'a str,
    pub as_of: SystemTime,
    /// True only for confirmed, current membership before verification.
    pub current_unverified_member: bool,
    pub visible_to_member: Option<bool>,
    pub bot_accessible: Option<bool>,
    /// Effective `discord.messages.send` for the bot in this exact channel.
    pub bot_can_send: Option<bool>,
}

// Match the concrete Discord references used for onboarding destinations.
fn concrete(id: &str) -> bool {
    crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ','])
}

/// Resolve access and select the guild, subject and evaluation instant
/// independently before reading these private observations. Supply every
/// matching row, including denials. Use an empty slice for an incomplete
/// lookup. Refresh both sources after any membership or permission change.
///
/// A match says nothing about access to other channels. It cannot authorize
/// delivery, verify a member, or establish that a panel already exists.
#[must_use]
pub fn check_welcome_channel(
    trusted_guild_id: &str,
    trusted_user_id: &str,
    now: SystemTime,
    settings: &[WelcomeChannelConfig<'_>],
    checks: &[WelcomeChannelCheck<'_>],
) -> bool {
    let ([config], [check]) = (settings, checks) else {
        return false;
    };
    config.enabled
        && config.as_of == now
        && check.as_of == now
        && concrete(trusted_guild_id)
        && concrete(trusted_user_id)
        && concrete(check.channel_id)
        && config.guild_id == trusted_guild_id
        && check.guild_id == trusted_guild_id
        && check.user_id == trusted_user_id
        && config.welcome_channel_id == Some(check.channel_id)
        && check.current_unverified_member
        && check.visible_to_member == Some(true)
        && check.bot_accessible == Some(true)
        && check.bot_can_send == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const GUILD: &str = "guild-A";
    const MEMBER: &str = "member-B";
    const CONFIG: WelcomeChannelConfig<'static> = WelcomeChannelConfig {
        guild_id: GUILD,
        enabled: true,
        welcome_channel_id: Some("welcome-C"),
        as_of: UNIX_EPOCH,
    };
    const CHANNEL: WelcomeChannelCheck<'static> = WelcomeChannelCheck {
        guild_id: GUILD,
        user_id: MEMBER,
        channel_id: "welcome-C",
        as_of: UNIX_EPOCH,
        current_unverified_member: true,
        visible_to_member: Some(true),
        bot_accessible: Some(true),
        bot_can_send: Some(true),
    };

    fn ready(settings: &[WelcomeChannelConfig<'_>], checks: &[WelcomeChannelCheck<'_>]) -> bool {
        check_welcome_channel(GUILD, MEMBER, UNIX_EPOCH, settings, checks)
    }

    #[test]
    fn a_visible_gate_still_needs_bot_access_and_channel_specific_posting() {
        assert!(ready(&[CONFIG], &[CHANNEL]));
        for permission in [None, Some(false)] {
            for check in [
                WelcomeChannelCheck {
                    visible_to_member: permission,
                    ..CHANNEL
                },
                WelcomeChannelCheck {
                    bot_accessible: permission,
                    ..CHANNEL
                },
                WelcomeChannelCheck {
                    bot_can_send: permission,
                    ..CHANNEL
                },
            ] {
                assert!(!ready(&[CONFIG], &[check]));
            }
        }
    }

    #[test]
    fn member_visibility_cannot_be_transferred_or_reused_after_verification() {
        let other = WelcomeChannelCheck {
            user_id: "member-b",
            ..CHANNEL
        };
        let hidden = WelcomeChannelCheck {
            visible_to_member: Some(false),
            ..other
        };
        let no_longer_pending = WelcomeChannelCheck {
            current_unverified_member: false,
            ..CHANNEL
        };
        assert!(!ready(&[CONFIG], &[other]));
        assert!(!ready(&[CONFIG], &[no_longer_pending]));
        let for_other =
            |check| check_welcome_channel(GUILD, "member-b", UNIX_EPOCH, &[CONFIG], &[check]);
        assert!(!for_other(CHANNEL));
        assert!(!for_other(hidden));
        assert!(for_other(other));
    }

    #[test]
    fn missing_disabled_and_ambiguous_sources_never_select_a_fallback() {
        let disabled = WelcomeChannelConfig {
            enabled: false,
            ..CONFIG
        };
        let absent = WelcomeChannelConfig {
            welcome_channel_id: None,
            ..CONFIG
        };
        let denied = WelcomeChannelCheck {
            bot_can_send: Some(false),
            ..CHANNEL
        };
        assert!(!ready(&[], &[CHANNEL]));
        assert!(!ready(&[CONFIG], &[]));
        assert!(!ready(&[disabled], &[CHANNEL]));
        assert!(!ready(&[absent], &[CHANNEL]));
        for pair in [[CONFIG, CONFIG], [disabled, CONFIG], [CONFIG, disabled]] {
            assert!(!ready(&pair, &[CHANNEL]));
        }
        for pair in [[CHANNEL, CHANNEL], [CHANNEL, denied], [denied, CHANNEL]] {
            assert!(!ready(&[CONFIG], &pair));
        }
    }

    #[test]
    fn local_channel_and_member_ids_are_insufficient_across_guilds() {
        let config = WelcomeChannelConfig {
            guild_id: "guild-a",
            ..CONFIG
        };
        let check = WelcomeChannelCheck {
            guild_id: "guild-a",
            ..CHANNEL
        };
        assert!(!ready(&[config], &[CHANNEL]));
        assert!(!ready(&[CONFIG], &[check]));
        assert!(!ready(&[config], &[check]));
    }

    #[test]
    fn reconfiguration_requires_both_sources_to_match_the_new_channel_and_instant() {
        let later = UNIX_EPOCH + Duration::from_micros(1);
        let config = WelcomeChannelConfig {
            as_of: later,
            ..CONFIG
        };
        let check = WelcomeChannelCheck {
            as_of: later,
            ..CHANNEL
        };
        let retry =
            |config, check| check_welcome_channel(GUILD, MEMBER, later, &[config], &[check]);
        assert!(!ready(&[config], &[CHANNEL]));
        assert!(!ready(&[CONFIG], &[check]));
        assert!(!retry(CONFIG, check));
        assert!(!retry(config, CHANNEL));
        assert!(retry(config, check));

        let moved = WelcomeChannelConfig {
            welcome_channel_id: Some("new-lobby"),
            ..config
        };
        let replacement = WelcomeChannelCheck {
            channel_id: "new-lobby",
            ..check
        };
        assert!(!retry(moved, check));
        assert!(!retry(config, replacement));
        assert!(retry(moved, replacement));
    }

    #[test]
    fn matching_invalid_references_never_establish_a_guild_member_or_channel() {
        for bad in [
            "",
            "*",
            "a*b",
            " a",
            "a ",
            "a:b",
            "a,b",
            "a\nb",
            "a\0b",
            "a\u{a0}b",
            "@everyone",
            "<@123>",
            "<#123>",
        ] {
            let config = WelcomeChannelConfig {
                guild_id: bad,
                ..CONFIG
            };
            let check = WelcomeChannelCheck {
                guild_id: bad,
                ..CHANNEL
            };
            assert!(!check_welcome_channel(
                bad,
                MEMBER,
                UNIX_EPOCH,
                &[config],
                &[check]
            ));
            let check = WelcomeChannelCheck {
                user_id: bad,
                ..CHANNEL
            };
            assert!(!check_welcome_channel(
                GUILD,
                bad,
                UNIX_EPOCH,
                &[CONFIG],
                &[check]
            ));
            let config = WelcomeChannelConfig {
                welcome_channel_id: Some(bad),
                ..CONFIG
            };
            let check = WelcomeChannelCheck {
                channel_id: bad,
                ..CHANNEL
            };
            assert!(!ready(&[config], &[check]));
        }
    }
}
