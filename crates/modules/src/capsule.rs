//! Offline eligibility for a single Time Capsule reveal. No content or
//! participant identity is needed. These projections are private to the
//! evaluation and define no storage, command or delivery format.

use std::time::SystemTime;

/// The reference pins an immutable audience, including its destination.
/// Supply an opaque reference, never a member identifier or recipient list.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Audience<'a> {
    Server(&'a str),
    Individual(&'a str),
}

/// Keep this request fixed across retries. The capsule reference must
/// identify the same sealed version throughout.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Reveal<'a> {
    pub guild_id: &'a str,
    pub capsule_id: &'a str,
    pub audience: Audience<'a>,
    pub due_at: SystemTime,
}

/// Supply only for a unique, still-sealed capsule from the trusted guild.
/// Confirm that no cancellation applies, including on a delayed retry.
#[derive(Clone, Copy)]
pub struct SealedCapsule<'a> {
    pub reveal: Reveal<'a>,
    pub as_of: SystemTime,
    pub cancellation_clear: bool,
}

/// Independent platform checks for this attempt. Resolve the live module
/// and entitlement, authenticated caller's authority for this reveal,
/// visibility for the exact audience, and target capabilities separately.
#[derive(Clone, Copy)]
pub struct RevealAccess<'a> {
    pub reveal: Reveal<'a>,
    pub as_of: SystemTime,
    pub module_authorized: bool,
    pub caller_authorized: bool,
    pub audience_visible: bool,
    pub can_deliver: bool,
}

/// The platform must positively establish that the original operation is
/// free to claim and that rate limits and retry policy allow this attempt.
/// A prior claim, delivery or uncertain outcome cannot establish clearance.
#[derive(Clone, Copy)]
pub struct DeliveryCheck<'a> {
    pub reveal: Reveal<'a>,
    pub as_of: SystemTime,
    pub idempotency_clear: bool,
    pub attempt_allowed: bool,
}

/// Check an independently trusted guild and instant against fresh evidence.
/// Each source must attest to the snapshot at `now`. Use None for missing,
/// ambiguous or unverified evidence. Never accept request-supplied grants.
///
/// A positive result is repeatable and reserves nothing. Recheck current
/// evidence before any atomic claim through central delivery. This check
/// cannot detect later cancellation, consume a key or authorize a send.
#[must_use]
pub fn eligible_for_reveal(
    trusted_guild_id: &str,
    requested: Reveal<'_>,
    now: SystemTime,
    sealed: Option<SealedCapsule<'_>>,
    access: Option<RevealAccess<'_>>,
    delivery: Option<DeliveryCheck<'_>>,
) -> bool {
    let (Some(sealed), Some(access), Some(delivery)) = (sealed, access, delivery) else {
        return false;
    };
    let audience = match requested.audience {
        Audience::Server(reference) | Audience::Individual(reference) => reference,
    };
    requested.guild_id == trusted_guild_id
        && [trusted_guild_id, requested.capsule_id, audience]
            .into_iter()
            .all(|id| id != "*" && crate::valid_key_segment(id))
        && requested.due_at <= now
        && sealed.reveal == requested
        && sealed.as_of == now
        && sealed.cancellation_clear
        && access.reveal == requested
        && access.as_of == now
        && access.module_authorized
        && access.caller_authorized
        && access.audience_visible
        && access.can_deliver
        && delivery.reveal == requested
        && delivery.as_of == now
        && delivery.idempotency_clear
        && delivery.attempt_allowed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const TICK: Duration = Duration::from_nanos(1);
    const REQUEST: Reveal<'static> = Reveal {
        guild_id: "guild-A",
        capsule_id: "sealed-1",
        audience: Audience::Individual("audience-1"),
        due_at: UNIX_EPOCH,
    };

    #[derive(Clone, Copy)]
    struct Checks {
        sealed: SealedCapsule<'static>,
        access: RevealAccess<'static>,
        delivery: DeliveryCheck<'static>,
    }

    impl Checks {
        fn fresh(reveal: Reveal<'static>, as_of: SystemTime) -> Self {
            Self {
                sealed: SealedCapsule {
                    reveal,
                    as_of,
                    cancellation_clear: true,
                },
                access: RevealAccess {
                    reveal,
                    as_of,
                    module_authorized: true,
                    caller_authorized: true,
                    audience_visible: true,
                    can_deliver: true,
                },
                delivery: DeliveryCheck {
                    reveal,
                    as_of,
                    idempotency_clear: true,
                    attempt_allowed: true,
                },
            }
        }

        fn allows(self, request: Reveal<'_>, now: SystemTime) -> bool {
            eligible_for_reveal(
                request.guild_id,
                request,
                now,
                Some(self.sealed),
                Some(self.access),
                Some(self.delivery),
            )
        }
    }

    #[test]
    fn both_audiences_require_the_exact_due_instant_or_later() {
        for audience in [REQUEST.audience, Audience::Server("audience-1")] {
            let request = Reveal {
                audience,
                due_at: UNIX_EPOCH + TICK,
                ..REQUEST
            };
            assert!(!Checks::fresh(request, UNIX_EPOCH).allows(request, UNIX_EPOCH));
            let due = request.due_at;
            assert!(Checks::fresh(request, due).allows(request, due));
            assert!(Checks::fresh(request, due + TICK).allows(request, due + TICK));
        }
    }

    #[test]
    fn a_retry_rechecks_cancellation_and_prior_claims_in_each_guild() {
        let other = Reveal {
            guild_id: "guild-B",
            ..REQUEST
        };
        let original = Checks::fresh(REQUEST, UNIX_EPOCH);
        assert!(original.allows(REQUEST, UNIX_EPOCH));
        assert!(original.allows(REQUEST, UNIX_EPOCH));
        let now = UNIX_EPOCH + TICK;
        let mut first = Checks::fresh(REQUEST, now);
        first.sealed.cancellation_clear = false;
        let mut second = Checks::fresh(other, now);
        assert!(!first.allows(REQUEST, now));
        assert!(second.allows(other, now));
        second.delivery.idempotency_clear = false;
        assert!(!second.allows(other, now));
        assert!(!first.allows(REQUEST, now));
    }

    #[test]
    fn every_source_is_bound_to_the_original_reveal_even_after_both_dates_pass() {
        let now = UNIX_EPOCH + TICK;
        let current = Checks::fresh(REQUEST, now);
        for changed in [
            Reveal {
                guild_id: "guild-a",
                ..REQUEST
            },
            Reveal {
                capsule_id: "sealed-2",
                ..REQUEST
            },
            Reveal {
                audience: Audience::Server("audience-1"),
                ..REQUEST
            },
            Reveal {
                audience: Audience::Individual("audience-2"),
                ..REQUEST
            },
            Reveal {
                due_at: now,
                ..REQUEST
            },
        ] {
            let mut checks = current;
            checks.sealed.reveal = changed;
            assert!(!checks.allows(REQUEST, now));
            checks = current;
            checks.access.reveal = changed;
            assert!(!checks.allows(REQUEST, now));
            checks = current;
            checks.delivery.reveal = changed;
            assert!(!checks.allows(REQUEST, now));
        }
    }

    #[test]
    fn independently_trusted_guild_and_complete_current_evidence_are_required() {
        let now = UNIX_EPOCH + TICK;
        let current = Checks::fresh(REQUEST, now);
        let sealed = Some(current.sealed);
        let access = Some(current.access);
        let delivery = Some(current.delivery);
        let check = |guild, s, a, d| eligible_for_reveal(guild, REQUEST, now, s, a, d);
        let guild = REQUEST.guild_id;
        assert!(!check("guild-B", sealed, access, delivery));
        assert!(!check(guild, None, access, delivery));
        assert!(!check(guild, sealed, None, delivery));
        assert!(!check(guild, sealed, access, None));
        for instant in [now - TICK, now + TICK] {
            let other = Checks::fresh(REQUEST, instant);
            assert!(!check(guild, Some(other.sealed), access, delivery));
            assert!(!check(guild, sealed, Some(other.access), delivery));
            assert!(!check(guild, sealed, access, Some(other.delivery)));
        }
    }

    #[test]
    fn fresh_access_or_retry_denials_always_withhold() {
        let now = UNIX_EPOCH + TICK;
        let current = Checks::fresh(REQUEST, now);
        let mut checks = current;
        checks.access.module_authorized = false;
        assert!(!checks.allows(REQUEST, now));
        checks = current;
        checks.access.caller_authorized = false;
        assert!(!checks.allows(REQUEST, now));
        checks = current;
        checks.access.audience_visible = false;
        assert!(!checks.allows(REQUEST, now));
        checks = current;
        checks.access.can_deliver = false;
        assert!(!checks.allows(REQUEST, now));
        checks = current;
        checks.delivery.attempt_allowed = false;
        assert!(!checks.allows(REQUEST, now));
    }

    #[test]
    fn malformed_references_fail_even_if_all_sources_agree() {
        for bad in ["", "*", " a", "b ", "a:b", "a b", "x\0y", "a\u{a0}b"] {
            for request in [
                Reveal {
                    guild_id: bad,
                    ..REQUEST
                },
                Reveal {
                    capsule_id: bad,
                    ..REQUEST
                },
                Reveal {
                    audience: Audience::Individual(bad),
                    ..REQUEST
                },
                Reveal {
                    audience: Audience::Server(bad),
                    ..REQUEST
                },
            ] {
                assert!(!Checks::fresh(request, UNIX_EPOCH).allows(request, UNIX_EPOCH));
            }
        }
    }
}
