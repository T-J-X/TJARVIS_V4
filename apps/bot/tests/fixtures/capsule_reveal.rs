//! Synthetic route checks and a separate sequential reservation fixture.
//! No content, recipient identities, timer service or Discord delivery.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{exercise, plan, rows, scoped, Excluded, InvalidScope, Subscribed, Unsupported};
use tjarvis_modules::capsule::{
    eligible_for_reveal, Audience, DeliveryCheck, Reveal, RevealAccess, SealedCapsule,
};

const MODULE: &str = "time-capsule";

#[test]
fn a_compiled_timer_setting_does_not_make_a_gateway_frame_a_scheduled_job() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows("a", 2, "disabled", &["active"]));
    let expired = plan(rows("a", 3, "live", &["expired"]));
    let message = scoped("MESSAGE_CREATE", "a");
    exercise(&active, MODULE, &message, "a", Subscribed);
    exercise(&locked, MODULE, &message, "a", Excluded);
    exercise(&disabled, MODULE, &message, "a", Excluded);
    exercise(&expired, MODULE, &message, "a", Excluded);
    exercise(&active, MODULE, &message, "b", InvalidScope);
    let entry = active
        .compiled_modules
        .iter()
        .find(|entry| entry.module_id == MODULE)
        .unwrap();
    let key = format!("{MODULE}.route:TIMER_TICK");
    assert_eq!(
        entry
            .event_routes
            .iter()
            .filter(|wire| *wire == "TIMER_TICK")
            .count(),
        1
    );
    assert_eq!(
        active.event_routes["TIMER_TICK"]
            .iter()
            .filter(|id| *id == MODULE)
            .count(),
        1
    );
    assert_eq!(entry.feature_flags.get(&key), Some(&true));
    assert_eq!(active.feature_flags.get(&key), Some(&true));
    exercise(
        &active,
        MODULE,
        &scoped("TIMER_TICK", "a"),
        "a",
        Unsupported,
    );
    for wire in [
        "MESSAGE_UPDATE",
        "MESSAGE_DELETE",
        "INTERACTION_CREATE",
        "GUILD_SCHEDULED_EVENT_CREATE",
    ] {
        exercise(&active, MODULE, &scoped(wire, "a"), "a", Excluded);
    }
}

fn access(reveal: Reveal<'static>, as_of: SystemTime) -> RevealAccess<'static> {
    RevealAccess {
        reveal,
        as_of,
        module_authorized: true,
        caller_authorized: true,
        audience_visible: true,
        can_deliver: true,
    }
}

// One test-only slot per independently pinned request. The check itself
// consumes nothing. A real claim would need an atomic delivery boundary.
struct Slot {
    reveal: Reveal<'static>,
    canceled: bool,
    reserved: Option<Reveal<'static>>,
}

impl Slot {
    fn new(reveal: Reveal<'static>) -> Self {
        Self {
            reveal,
            canceled: false,
            reserved: None,
        }
    }

    fn reserve(
        &mut self,
        guild: &str,
        now: SystemTime,
        visibility: RevealAccess<'_>,
        attempt_allowed: bool,
    ) -> bool {
        let sealed = SealedCapsule {
            reveal: self.reveal,
            as_of: now,
            cancellation_clear: !self.canceled,
        };
        let check = DeliveryCheck {
            reveal: self.reveal,
            as_of: now,
            idempotency_clear: self.reserved.is_none(),
            attempt_allowed,
        };
        if !eligible_for_reveal(
            guild,
            self.reveal,
            now,
            Some(sealed),
            Some(visibility),
            Some(check),
        ) {
            return false;
        }
        assert!(self.reserved.replace(self.reveal).is_none());
        true
    }
}

#[test]
fn canceled_and_restricted_retries_leave_only_one_independent_reservation() {
    let tick = Duration::from_secs(1);
    let due = UNIX_EPOCH + tick;
    let first = Reveal {
        guild_id: "a",
        capsule_id: "sealed",
        audience: Audience::Individual("pinned"),
        due_at: due,
    };
    let second = Reveal {
        guild_id: "b",
        ..first
    };
    let mut a = Slot::new(first);
    let mut b = Slot::new(second);
    assert!(!a.reserve("a", UNIX_EPOCH, access(first, UNIX_EPOCH), true));
    assert!(!b.reserve("b", UNIX_EPOCH, access(second, UNIX_EPOCH), true));
    a.canceled = true;
    assert!(!a.reserve("a", due, access(first, due), true));
    assert!(!b.reserve("b", due, access(second, due), false));

    // Visibility changes before the deferred attempt. Neither the original
    // access record nor a different destination can rescue this attempt.
    let retry = due + tick;
    let mut deferred = Slot::new(first);
    assert!(!deferred.reserve("a", due, access(first, due), false));
    deferred.canceled = true;
    assert!(!deferred.reserve("a", retry, access(first, retry), true));
    assert!(deferred.reserved.is_none());
    let mut restricted = access(second, retry);
    restricted.audience_visible = false;
    assert!(!b.reserve("b", retry, restricted, true));
    assert!(!b.reserve("b", retry, access(second, due), true));
    assert!(!b.reserve("a", retry, access(second, retry), true));
    assert!(!b.reserve("b", retry, access(first, retry), true));
    for audience in [
        Audience::Server("pinned"),
        Audience::Individual("substitute"),
    ] {
        let changed = Reveal { audience, ..second };
        assert!(!b.reserve("b", retry, access(changed, retry), true));
    }
    assert!(a.reserved.is_none() && b.reserved.is_none());

    // Fresh independent evidence now confirms the original audience again.
    let restored = retry + tick;
    assert!(b.reserve("b", restored, access(second, restored), true));
    for now in [restored, restored + tick] {
        assert!(!a.reserve("a", now, access(first, now), true));
        assert!(!b.reserve("b", now, access(second, now), true));
    }
    assert!(a.reserved.is_none() && b.reserved == Some(second));
}
