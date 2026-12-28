//! Offline Social Alerts destination health. A channel can disappear or
//! lose webhook access while an existing alias still names it.

use std::time::SystemTime;

/// The caller supplies the destination pinned to the selected subscription.
/// Keep provider authentication and the current subscription check separate.
#[derive(Clone, Copy)]
pub struct FeedDestination<'a> {
    pub guild_id: &'a str,
    pub alias_id: &'a str,
    pub channel_id: &'a str,
}

/// Platform confirmations for the exact channel at this evaluation instant.
/// Unknown access must never count as a positive confirmation.
#[derive(Clone, Copy)]
pub struct ChannelCheck<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub accessible: bool,
    pub webhook_access: bool,
    pub as_of: SystemTime,
}

/// Supply every row from the exact channel lookup, including denials. Pass
/// an empty slice during refresh or when the result is incomplete. The
/// callback must recheck one current, unambiguous alias through the platform
/// manager for the supplied guild, alias, module and channel, in that order.
/// Repeat on every attempt. A match grants no access and authorizes no send.
#[must_use]
pub fn check_destination(
    trusted_guild_id: &str,
    now: SystemTime,
    selected: FeedDestination<'_>,
    channels: &[ChannelCheck<'_>],
    matches_delivery_scope: impl FnOnce(&str, &str, &str, &str) -> bool,
) -> bool {
    let [channel] = channels else {
        return false;
    };
    selected.guild_id == trusted_guild_id
        && channel.guild_id == trusted_guild_id
        && channel.channel_id == selected.channel_id
        && [trusted_guild_id, selected.alias_id, selected.channel_id]
            .into_iter()
            .all(crate::valid_key_segment)
        && channel.as_of == now
        && channel.accessible
        && channel.webhook_access
        && matches_delivery_scope(
            trusted_guild_id,
            selected.alias_id,
            "social-alerts",
            selected.channel_id,
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const DESTINATION: FeedDestination<'static> = FeedDestination {
        guild_id: "guild-a",
        alias_id: "alias-03",
        channel_id: "updates",
    };
    const CHANNEL: ChannelCheck<'static> = ChannelCheck {
        guild_id: "guild-a",
        channel_id: "updates",
        accessible: true,
        webhook_access: true,
        as_of: UNIX_EPOCH,
    };

    #[test]
    fn channel_health_never_substitutes_for_a_current_alias_match() {
        for matched in [true, false] {
            let mut consulted = false;
            let result = check_destination(
                "guild-a",
                UNIX_EPOCH,
                DESTINATION,
                &[CHANNEL],
                |guild, alias, module, channel| {
                    consulted = true;
                    assert_eq!(
                        (guild, alias, module, channel),
                        ("guild-a", "alias-03", "social-alerts", "updates")
                    );
                    matched
                },
            );
            assert!(consulted);
            assert_eq!(result, matched);
        }
    }

    #[track_caller]
    fn blocked(
        guild: &str,
        now: SystemTime,
        selected: FeedDestination<'_>,
        channels: &[ChannelCheck<'_>],
    ) {
        assert!(!check_destination(
            guild,
            now,
            selected,
            channels,
            |_, _, _, _| panic!("unexpected alias lookup")
        ));
    }

    #[test]
    fn deletion_ambiguity_and_permission_drift_stop_before_alias_lookup() {
        let later = UNIX_EPOCH + Duration::from_secs(1);
        let fresh = ChannelCheck {
            as_of: later,
            ..CHANNEL
        };
        let retry = |rows: &[ChannelCheck<'_>]| blocked("guild-a", later, DESTINATION, rows);
        retry(&[]);
        retry(&[CHANNEL]);
        blocked("guild-a", UNIX_EPOCH, DESTINATION, &[fresh]);
        retry(&[fresh, fresh]);
        for (accessible, webhook_access) in [(false, true), (true, false), (false, false)] {
            let denied = ChannelCheck {
                accessible,
                webhook_access,
                ..fresh
            };
            retry(&[denied]);
            retry(&[fresh, denied]);
            retry(&[denied, fresh]);
        }
        assert!(check_destination(
            "guild-a",
            later,
            DESTINATION,
            &[fresh],
            |_, _, _, _| true
        ));
    }

    #[test]
    fn another_channel_or_guild_cannot_supply_the_access_evidence() {
        let wrong_channel = ChannelCheck {
            channel_id: "announcements",
            ..CHANNEL
        };
        let foreign = ChannelCheck {
            guild_id: "guild-b",
            ..CHANNEL
        };
        let other = FeedDestination {
            guild_id: "guild-b",
            ..DESTINATION
        };
        blocked("guild-a", UNIX_EPOCH, DESTINATION, &[wrong_channel]);
        blocked("guild-a", UNIX_EPOCH, DESTINATION, &[foreign]);
        blocked("guild-a", UNIX_EPOCH, other, &[CHANNEL]);
        blocked("guild-a", UNIX_EPOCH, other, &[foreign]);
    }

    #[test]
    fn matching_malformed_identifiers_cannot_select_an_alias() {
        for bad in ["", "*", " padded", "bad\nid", "a:b"] {
            let mut selected = DESTINATION;
            selected.guild_id = bad;
            let mut channel = CHANNEL;
            channel.guild_id = bad;
            blocked(bad, UNIX_EPOCH, selected, &[channel]);

            selected = DESTINATION;
            selected.channel_id = bad;
            channel = CHANNEL;
            channel.channel_id = bad;
            blocked("guild-a", UNIX_EPOCH, selected, &[channel]);

            selected = DESTINATION;
            selected.alias_id = bad;
            blocked("guild-a", UNIX_EPOCH, selected, &[CHANNEL]);
        }
    }
}
