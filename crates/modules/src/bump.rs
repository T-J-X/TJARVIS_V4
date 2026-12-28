//! Offline preflight for one Bump Reminders attempt. A timer is internal.
//! Nothing here detects a bump, schedules a job or constructs a mention.

use std::time::SystemTime;

/// Pin one occurrence, its configured destination and both deadlines across
/// retries. The platform resolves the cooldown independently of this check.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Reminder<'a> {
    pub guild_id: &'a str,
    pub reminder_id: &'a str,
    pub channel_id: &'a str,
    pub role_id: &'a str,
    pub due_at: SystemTime,
    pub cooldown_until: SystemTime,
}

/// Independently confirmed current schedule for a unique verified bump.
/// Recheck cancellation even if a previous attempt passed preflight.
#[derive(Clone, Copy)]
pub struct CurrentReminder<'a> {
    pub reminder: Reminder<'a>,
    pub as_of: SystemTime,
    pub bump_verified: bool,
    pub cancellation_clear: bool,
}

/// One binding from live configuration and current platform checks. Resolve
/// the channel and ordinary role in the trusted guild. Check the role's
/// visibility independently of the bot's send and mention capabilities.
#[derive(Clone, Copy)]
pub struct TargetAccess<'a> {
    pub reminder: Reminder<'a>,
    pub as_of: SystemTime,
    pub module_enabled: bool,
    pub entitlement_granted: bool,
    pub can_send: bool,
    pub can_mention_role: bool,
    /// Current platform confirmation for this role in this channel.
    /// Use None if the platform cannot establish visibility at as_of.
    pub role_can_view_channel: Option<bool>,
}

/// Only central delivery can establish a first attempt or supply a reset
/// deadline from a 429. Never infer a fresh attempt from missing history.
#[derive(Clone, Copy)]
pub enum Attempt {
    First,
    After429 { reset_at: Option<SystemTime> },
}

/// Check the original operation for prior claims, delivery and uncertain
/// outcomes. The platform must also clear current route and global limits
/// and the retry budget, even after a known reset deadline has passed.
#[derive(Clone, Copy)]
pub struct DeliveryCheck<'a> {
    pub reminder: Reminder<'a>,
    pub as_of: SystemTime,
    pub idempotency_clear: bool,
    pub attempt_allowed: bool,
    pub attempt: Attempt,
}

/// Supply the complete set of configured bindings for this occurrence.
/// Missing, ambiguous or unconfirmed evidence must never become a grant.
/// Resolve every source independently at the trusted evaluation instant.
///
/// This repeatable check reserves nothing and cannot authorize a send.
/// Central delivery must recheck before any atomic claim or retry.
#[must_use]
pub fn eligible_for_attempt(
    trusted_guild_id: &str,
    requested: Reminder<'_>,
    now: SystemTime,
    current: Option<CurrentReminder<'_>>,
    targets: &[TargetAccess<'_>],
    delivery: Option<DeliveryCheck<'_>>,
) -> bool {
    let (Some(current), [target], Some(delivery)) = (current, targets, delivery) else {
        return false;
    };

    // Discord's default role shares the guild ID. Reject mention syntax,
    // lists and wildcards even when the supplied projections agree.
    let keys = [
        trusted_guild_id,
        requested.reminder_id,
        requested.channel_id,
        requested.role_id,
    ];
    if requested.guild_id != trusted_guild_id
        || requested.role_id == trusted_guild_id
        || keys
            .into_iter()
            .any(|id| !crate::valid_key_segment(id) || id.contains(['*', '@', '<', '>', ',']))
    {
        return false;
    }

    // A 429 for this occurrence must follow an eligible attempt.
    let earliest_attempt = requested.due_at.max(requested.cooldown_until);
    current.reminder == requested
        && current.as_of == now
        && current.bump_verified
        && current.cancellation_clear
        && earliest_attempt <= now
        && target.reminder == requested
        && target.as_of == now
        && target.module_enabled
        && target.entitlement_granted
        && target.can_send
        && target.can_mention_role
        && target.role_can_view_channel == Some(true)
        && delivery.reminder == requested
        && delivery.as_of == now
        && delivery.idempotency_clear
        && delivery.attempt_allowed
        && match delivery.attempt {
            Attempt::First => true,
            Attempt::After429 { reset_at } => {
                reset_at.is_some_and(|reset| (earliest_attempt..=now).contains(&reset))
            }
        }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const STEP: Duration = Duration::from_millis(1);
    const REQUEST: Reminder<'static> = Reminder {
        guild_id: "guild-A",
        reminder_id: "reminder-1",
        channel_id: "channel-1",
        role_id: "role-1",
        due_at: UNIX_EPOCH,
        cooldown_until: UNIX_EPOCH,
    };

    #[derive(Clone, Copy)]
    struct Evidence {
        current: CurrentReminder<'static>,
        target: TargetAccess<'static>,
        delivery: DeliveryCheck<'static>,
    }

    impl Evidence {
        fn fresh(reminder: Reminder<'static>, as_of: SystemTime, attempt: Attempt) -> Self {
            Self {
                current: CurrentReminder {
                    reminder,
                    as_of,
                    bump_verified: true,
                    cancellation_clear: true,
                },
                target: TargetAccess {
                    reminder,
                    as_of,
                    module_enabled: true,
                    entitlement_granted: true,
                    can_send: true,
                    can_mention_role: true,
                    role_can_view_channel: Some(true),
                },
                delivery: DeliveryCheck {
                    reminder,
                    as_of,
                    idempotency_clear: true,
                    attempt_allowed: true,
                    attempt,
                },
            }
        }

        fn allows(self, requested: Reminder<'_>, now: SystemTime) -> bool {
            eligible_for_attempt(
                requested.guild_id,
                requested,
                now,
                Some(self.current),
                &[self.target],
                Some(self.delivery),
            )
        }
    }

    #[test]
    fn neither_deadline_can_override_the_other() {
        let later = UNIX_EPOCH + STEP;
        for (due_at, cooldown_until) in [(later, UNIX_EPOCH), (UNIX_EPOCH, later), (later, later)] {
            let request = Reminder {
                due_at,
                cooldown_until,
                ..REQUEST
            };
            let eligible = |now| Evidence::fresh(request, now, Attempt::First).allows(request, now);
            assert!(!eligible(later - STEP));
            assert!(eligible(later));
            assert!(eligible(later + STEP));
        }
    }

    #[test]
    fn retry_needs_both_a_known_reset_and_current_delivery_clearance() {
        let reset = UNIX_EPOCH + STEP;
        let attempt = Attempt::After429 {
            reset_at: Some(reset),
        };
        let early = Evidence::fresh(REQUEST, UNIX_EPOCH, attempt);
        assert!(!early.allows(REQUEST, UNIX_EPOCH));
        for now in [reset, reset + STEP] {
            let ready = Evidence::fresh(REQUEST, now, attempt);
            assert!(ready.allows(REQUEST, now));
            let mut blocked = ready;
            blocked.delivery.attempt_allowed = false;
            assert!(!blocked.allows(REQUEST, now));
            let mut unknown = ready;
            unknown.delivery.attempt = Attempt::After429 { reset_at: None };
            assert!(!unknown.allows(REQUEST, now));
        }
    }

    #[test]
    fn reset_before_either_deadline_cannot_release_a_retry() {
        let early = UNIX_EPOCH + STEP;
        let eligible = early + STEP;
        let now = eligible + STEP;
        for (due_at, cooldown_until) in [(early, eligible), (eligible, early)] {
            let request = Reminder {
                due_at,
                cooldown_until,
                ..REQUEST
            };
            let retry = |reset| {
                let attempt = Attempt::After429 {
                    reset_at: Some(reset),
                };
                Evidence::fresh(request, now, attempt).allows(request, now)
            };
            assert!(!retry(early));
            assert!(retry(eligible));
            assert!(retry(now));
            assert!(!retry(now + STEP));
        }
    }

    #[test]
    fn cancellation_during_a_429_wait_is_local_to_the_original_guild() {
        let other = Reminder {
            guild_id: "guild-B",
            ..REQUEST
        };
        let first = Evidence::fresh(REQUEST, UNIX_EPOCH, Attempt::First);
        let second = Evidence::fresh(other, UNIX_EPOCH, Attempt::First);
        for _ in 0..2 {
            assert!(first.allows(REQUEST, UNIX_EPOCH));
            assert!(second.allows(other, UNIX_EPOCH));
        }

        let reset = UNIX_EPOCH + STEP;
        let retry = Attempt::After429 {
            reset_at: Some(reset),
        };
        // The platform reports a 429 for A and a completed operation for B.
        // Cancelling A cannot reopen B's already claimed reminder.
        for now in [reset, reset + STEP] {
            let mut cancelled = Evidence::fresh(REQUEST, now, retry);
            cancelled.current.cancellation_clear = false;
            let mut delivered = Evidence::fresh(other, now, Attempt::First);
            delivered.delivery.idempotency_clear = false;
            for _ in 0..2 {
                assert!(!cancelled.allows(REQUEST, now));
                assert!(!delivered.allows(other, now));
            }
        }
    }

    #[test]
    fn absent_or_ambiguous_bindings_and_foreign_guilds_are_rejected() {
        let now = UNIX_EPOCH;
        let checks = Evidence::fresh(REQUEST, now, Attempt::First);
        let current = Some(checks.current);
        let delivery = Some(checks.delivery);
        let target = checks.target;
        let check = |guild, schedule, targets: &[TargetAccess<'_>], attempt| {
            eligible_for_attempt(guild, REQUEST, now, schedule, targets, attempt)
        };
        let guild = REQUEST.guild_id;
        assert!(!check("guild-B", current, &[target], delivery));
        assert!(!check(guild, None, &[target], delivery));
        assert!(!check(guild, current, &[target], None));
        assert!(!check(guild, current, &[], delivery));
        let mut different = target;
        different.reminder.role_id = "other";
        for pair in [[target, target], [different, target], [target, different]] {
            assert!(!check(guild, current, &pair, delivery));
        }
    }

    #[test]
    fn retry_rechecks_bump_access_entitlement_permissions_and_visibility_separately() {
        let attempt = Attempt::After429 {
            reset_at: Some(UNIX_EPOCH),
        };
        let ready = Evidence::fresh(REQUEST, UNIX_EPOCH, attempt);
        let mut unverified = ready;
        unverified.current.bump_verified = false;
        assert!(!unverified.allows(REQUEST, UNIX_EPOCH));
        let target = ready.target;
        for target in [
            TargetAccess {
                module_enabled: false,
                ..target
            },
            TargetAccess {
                entitlement_granted: false,
                ..target
            },
            TargetAccess {
                can_send: false,
                ..target
            },
            TargetAccess {
                can_mention_role: false,
                ..target
            },
            TargetAccess {
                role_can_view_channel: Some(false),
                ..target
            },
            TargetAccess {
                role_can_view_channel: None,
                ..target
            },
        ] {
            let denied = Evidence { target, ..ready };
            assert!(!denied.allows(REQUEST, UNIX_EPOCH));
        }
    }

    #[test]
    fn every_projection_must_match_the_fixed_occurrence_and_attempt_instant() {
        let now = UNIX_EPOCH + STEP;
        let ready = Evidence::fresh(REQUEST, now, Attempt::First);
        let reject_each = |other: Evidence| {
            let mut changed = ready;
            changed.current = other.current;
            assert!(!changed.allows(REQUEST, now));
            changed = ready;
            changed.target = other.target;
            assert!(!changed.allows(REQUEST, now));
            changed = ready;
            changed.delivery = other.delivery;
            assert!(!changed.allows(REQUEST, now));
        };
        for as_of in [now - STEP, now + STEP] {
            reject_each(Evidence::fresh(REQUEST, as_of, Attempt::First));
        }
        for altered in [
            Reminder {
                guild_id: "guild-a",
                ..REQUEST
            },
            Reminder {
                reminder_id: "reminder-2",
                ..REQUEST
            },
            Reminder {
                channel_id: "channel-2",
                ..REQUEST
            },
            Reminder {
                role_id: "role-2",
                ..REQUEST
            },
            Reminder {
                due_at: now,
                ..REQUEST
            },
            Reminder {
                cooldown_until: now,
                ..REQUEST
            },
        ] {
            reject_each(Evidence::fresh(altered, now, Attempt::First));
        }
    }

    #[test]
    fn even_unanimous_evidence_cannot_approve_invalid_keys_or_mass_mentions() {
        let denied = |request| {
            let all = Evidence::fresh(request, UNIX_EPOCH, Attempt::First);
            assert!(!all.allows(request, UNIX_EPOCH));
        };
        for bad in [
            "", "*", "a:b", " a", "a b", "a\0b", "a\u{a0}b", "a,b", "<@&1>",
        ] {
            denied(Reminder {
                guild_id: bad,
                ..REQUEST
            });
            denied(Reminder {
                reminder_id: bad,
                ..REQUEST
            });
            denied(Reminder {
                channel_id: bad,
                ..REQUEST
            });
            denied(Reminder {
                role_id: bad,
                ..REQUEST
            });
        }
        for role_id in [REQUEST.guild_id, "@everyone", "@here"] {
            denied(Reminder { role_id, ..REQUEST });
        }
    }
}
