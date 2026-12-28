//! Offline selection for one sticky and one routed MESSAGE_CREATE.

use std::{fmt, time::SystemTime};

/// The caller resolves a unique live sticky after checking module access.
#[derive(Clone, Copy)]
pub struct Sticky<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub sticky_id: &'a str,
    pub is_current: bool,
    pub paused: bool,
}

/// Only use Original when the platform positively excludes our own output.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MessageOrigin {
    Original,
    OwnEcho,
    Unconfirmed,
}

#[derive(Clone, Copy)]
pub struct MessageCreate<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    pub origin: MessageOrigin,
}

/// Current platform confirmation of discord.messages.send on this channel.
#[derive(Clone, Copy)]
pub struct SendTarget<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub is_current: bool,
    pub can_send: bool,
}

/// The caller supplies an independently resolved schedule for this trigger.
/// Pin the opaque window_start across retries. Recheck that the schedule
/// still applies, including any cooldown since the last successful repost.
#[derive(Clone, Copy)]
pub struct RepostWindow<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub sticky_id: &'a str,
    pub message_id: &'a str,
    pub window_start: &'a str,
    pub due_at: SystemTime,
    pub now: SystemTime,
    pub is_current: bool,
}

#[derive(PartialEq, Eq)]
pub struct RepostCandidate(String);

impl RepostCandidate {
    /// Contract 04 key for central delivery. Keep identifiers out of logs.
    pub fn idempotency_key(&self) -> &str {
        &self.0
    }

    /// Recheck this exact delivery window using fresh inputs on every retry.
    /// A different eligible window belongs to a new selection. Rate limits and
    /// the atomic delivery claim remain the platform's responsibility.
    #[must_use]
    pub fn eligible_for_retry(
        &self,
        trusted_guild_id: &str,
        sticky: Sticky<'_>,
        trigger: MessageCreate<'_>,
        target: Option<SendTarget<'_>>,
        window: RepostWindow<'_>,
    ) -> bool {
        select_repost(trusted_guild_id, sticky, trigger, target, window).as_ref() == Some(self)
    }
}

impl fmt::Debug for RepostCandidate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RepostCandidate([redacted])")
    }
}

/// Selection reserves nothing. Before sending, the delivery layer must
/// recheck eligibility and rate limits and atomically claim the window key.
pub fn select_repost(
    trusted_guild_id: &str,
    sticky: Sticky<'_>,
    trigger: MessageCreate<'_>,
    target: Option<SendTarget<'_>>,
    window: RepostWindow<'_>,
) -> Option<RepostCandidate> {
    let target = target?;
    if !sticky.is_current
        || sticky.paused
        || trigger.origin != MessageOrigin::Original
        || !target.is_current
        || !target.can_send
        || !window.is_current
        || window.now < window.due_at
    {
        return None;
    }

    let segments = [
        trusted_guild_id,
        sticky.channel_id,
        sticky.sticky_id,
        trigger.message_id,
        window.window_start,
    ];
    if !segments
        .into_iter()
        .all(|s| s != "*" && crate::valid_key_segment(s))
        || sticky.guild_id != trusted_guild_id
        || trigger.guild_id != trusted_guild_id
        || target.guild_id != trusted_guild_id
        || window.guild_id != trusted_guild_id
        || trigger.channel_id != sticky.channel_id
        || target.channel_id != sticky.channel_id
        || window.channel_id != sticky.channel_id
        || window.sticky_id != sticky.sticky_id
        || window.message_id != trigger.message_id
    {
        return None;
    }

    Some(RepostCandidate(format!(
        "sticky:repost:{trusted_guild_id}:{}:{}:{}",
        sticky.channel_id, sticky.sticky_id, window.window_start
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const STICKY: Sticky<'static> = Sticky {
        guild_id: "g",
        channel_id: "c",
        sticky_id: "s",
        is_current: true,
        paused: false,
    };
    const MESSAGE: MessageCreate<'static> = MessageCreate {
        guild_id: "g",
        channel_id: "c",
        message_id: "m",
        origin: MessageOrigin::Original,
    };
    const TARGET: SendTarget<'static> = SendTarget {
        guild_id: "g",
        channel_id: "c",
        is_current: true,
        can_send: true,
    };
    const WINDOW: RepostWindow<'static> = RepostWindow {
        guild_id: "g",
        channel_id: "c",
        sticky_id: "s",
        message_id: "m",
        window_start: "w",
        due_at: UNIX_EPOCH,
        now: UNIX_EPOCH,
        is_current: true,
    };

    #[test]
    fn retries_and_distinct_triggers_share_one_window_key() {
        let select = |message_id, now, window_start| {
            let message = MessageCreate {
                message_id,
                ..MESSAGE
            };
            let window = RepostWindow {
                message_id,
                now,
                window_start,
                ..WINDOW
            };
            select_repost("g", STICKY, message, Some(TARGET), window).unwrap()
        };
        let first = select("m", UNIX_EPOCH, "w");
        assert_eq!(first.idempotency_key(), "sticky:repost:g:c:s:w");
        assert_eq!(format!("{first:?}"), "RepostCandidate([redacted])");
        let later = UNIX_EPOCH + Duration::from_secs(101);
        assert_eq!(first, select("m", later, "w"));
        assert_eq!(first, select("other", later, "w"));
        assert_ne!(first, select("other", later, "next"));
    }

    #[test]
    fn a_retry_cannot_move_to_another_eligible_window_or_sticky() {
        let original = select_repost("g", STICKY, MESSAGE, Some(TARGET), WINDOW).unwrap();
        for (sticky_id, window_start) in [("s", "next"), ("another", "w")] {
            let sticky = Sticky {
                sticky_id,
                ..STICKY
            };
            let window = RepostWindow {
                sticky_id,
                window_start,
                ..WINDOW
            };
            assert!(select_repost("g", sticky, MESSAGE, Some(TARGET), window).is_some());
            assert!(!original.eligible_for_retry("g", sticky, MESSAGE, Some(TARGET), window));
        }
    }

    #[test]
    fn the_original_key_does_not_override_fresh_retry_checks() {
        let original = select_repost("g", STICKY, MESSAGE, Some(TARGET), WINDOW).unwrap();
        let retry = |sticky, target, window| {
            original.eligible_for_retry("g", sticky, MESSAGE, target, window)
        };
        let mut later = WINDOW;
        later.now += Duration::from_secs(1);
        let paused = Sticky {
            paused: true,
            ..STICKY
        };
        assert!(!retry(paused, Some(TARGET), later));
        assert!(!retry(STICKY, None, later));
        later.due_at = later.now + Duration::from_secs(1);
        assert!(!retry(STICKY, Some(TARGET), later));
        later.now = later.due_at;
        assert!(retry(STICKY, Some(TARGET), later));
    }

    #[test]
    fn due_time_does_not_override_pause_or_origin() {
        let due_at = UNIX_EPOCH + Duration::from_secs(37);
        let eligible = |now, paused, origin| {
            let sticky = Sticky { paused, ..STICKY };
            let message = MessageCreate { origin, ..MESSAGE };
            let window = RepostWindow {
                due_at,
                now,
                ..WINDOW
            };
            select_repost("g", sticky, message, Some(TARGET), window).is_some()
        };
        let original = MessageOrigin::Original;
        assert!(!eligible(
            due_at - Duration::from_millis(1),
            false,
            original
        ));
        assert!(eligible(due_at, false, original));
        assert!(!eligible(due_at, true, original));
        for origin in [MessageOrigin::OwnEcho, MessageOrigin::Unconfirmed] {
            assert!(!eligible(due_at + Duration::from_secs(90), false, origin));
        }
    }

    #[test]
    fn require_current_send_capability_in_the_exact_channel() {
        let select = |target| select_repost("g", STICKY, MESSAGE, target, WINDOW);
        assert!(select(None).is_none());
        for target in [
            SendTarget {
                guild_id: "other",
                ..TARGET
            },
            SendTarget {
                channel_id: "other",
                ..TARGET
            },
            SendTarget {
                can_send: false,
                ..TARGET
            },
            SendTarget {
                is_current: false,
                ..TARGET
            },
        ] {
            assert!(select(Some(target)).is_none());
        }
    }

    #[test]
    fn stale_or_unrelated_schedules_cannot_release_a_repost() {
        let select = |sticky, window| select_repost("g", sticky, MESSAGE, Some(TARGET), window);
        let stale = Sticky {
            is_current: false,
            ..STICKY
        };
        assert!(select(stale, WINDOW).is_none());
        for window in [
            RepostWindow {
                is_current: false,
                ..WINDOW
            },
            RepostWindow {
                guild_id: "other",
                ..WINDOW
            },
            RepostWindow {
                channel_id: "other",
                ..WINDOW
            },
            RepostWindow {
                sticky_id: "other",
                ..WINDOW
            },
            RepostWindow {
                message_id: "other",
                ..WINDOW
            },
            RepostWindow {
                window_start: "a:b",
                ..WINDOW
            },
            RepostWindow {
                window_start: "*",
                ..WINDOW
            },
        ] {
            assert!(select(STICKY, window).is_none());
        }
    }
}
