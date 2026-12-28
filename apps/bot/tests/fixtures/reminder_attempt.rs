//! Synthetic gateway probes and separate sequential reminder checks.
//! No signal detection, scheduler, mention, reservation or Discord send.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{exercise, plan, rows, scoped, CompiledRuntimeConfig, Excluded, Unsupported};
use tjarvis_modules::bump::{
    eligible_for_attempt, Attempt, CurrentReminder, DeliveryCheck, Reminder, TargetAccess,
};

const MODULE: &str = "bump-reminders";
const TICK: Duration = Duration::from_secs(1);

#[test]
fn a_requested_timer_route_cannot_dispatch_a_gateway_callback() {
    let active = plan(rows("a", 1, "live", &["active"]));
    let entry = active
        .compiled_modules
        .iter()
        .find(|m| m.module_id == MODULE)
        .unwrap();
    let key = format!("{MODULE}.route:TIMER_TICK");
    assert!(entry.enabled && !entry.locked_by_entitlement);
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
        "MESSAGE_CREATE",
        "INTERACTION_CREATE",
        "GUILD_SCHEDULED_EVENT_CREATE",
    ] {
        exercise(&active, MODULE, &scoped(wire, "a"), "a", Excluded);
    }
}

enum SimulatedResult {
    Limited(SystemTime),
    Complete,
}

// One independent fixture per pinned occurrence. The caller supplies all
// replay history, timing and access evidence. Preflight consumes nothing.
struct Slot {
    reminder: Reminder<'static>,
    attempt: Attempt,
    cancelled: bool,
    can_send: bool,
    can_mention_role: bool,
    role_can_view_channel: Option<bool>,
    attempts: usize,
    completions: usize,
}

impl Slot {
    fn new(guild_id: &'static str) -> Self {
        Self {
            reminder: Reminder {
                guild_id,
                reminder_id: "same-local-id",
                channel_id: "board",
                role_id: "group",
                due_at: UNIX_EPOCH,
                cooldown_until: UNIX_EPOCH,
            },
            attempt: Attempt::First,
            cancelled: false,
            can_send: true,
            can_mention_role: true,
            role_can_view_channel: Some(true),
            attempts: 0,
            completions: 0,
        }
    }

    fn observe(
        &mut self,
        config: &CompiledRuntimeConfig,
        as_of: SystemTime,
        result: SimulatedResult,
    ) -> bool {
        let reminder = self.reminder;
        let current = CurrentReminder {
            reminder,
            as_of,
            bump_verified: true,
            cancellation_clear: !self.cancelled,
        };
        let entry = config
            .compiled_modules
            .iter()
            .find(|m| m.module_id == MODULE)
            .unwrap();
        let target = TargetAccess {
            reminder,
            as_of,
            module_enabled: entry.enabled,
            entitlement_granted: !entry.locked_by_entitlement,
            can_send: self.can_send,
            can_mention_role: self.can_mention_role,
            role_can_view_channel: self.role_can_view_channel,
        };
        let delivery = DeliveryCheck {
            reminder,
            as_of,
            idempotency_clear: self.completions == 0,
            attempt_allowed: true,
            attempt: self.attempt,
        };
        if !eligible_for_attempt(
            &config.guild_id,
            reminder,
            as_of,
            Some(current),
            &[target],
            Some(delivery),
        ) {
            return false;
        }
        self.attempts += 1;
        match result {
            SimulatedResult::Limited(reset) => {
                self.attempt = Attempt::After429 {
                    reset_at: Some(reset),
                };
            }
            SimulatedResult::Complete => self.completions += 1,
        }
        true
    }
}

#[test]
fn cancellation_during_a_429_wait_cannot_reopen_either_guild_on_replay() {
    use SimulatedResult::{Complete, Limited};
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let mut first = Slot::new("a");
    let mut second = Slot::new("b");
    let due = first.reminder.due_at;
    let reset = due + TICK + TICK;
    assert!(first.observe(&a, due, Limited(reset)));
    assert!(second.observe(&b, due, Complete));
    for now in [due, due + TICK] {
        assert!(!first.observe(&a, now, Complete));
        assert!(!second.observe(&b, now, Complete));
    }
    first.cancelled = true;
    for now in [reset, reset + TICK] {
        for _ in 0..2 {
            assert!(!first.observe(&a, now, Complete));
            assert!(!second.observe(&b, now, Complete));
        }
    }
    assert_eq!((first.attempts, first.completions), (1, 0));
    assert_eq!((second.attempts, second.completions), (1, 1));
}

#[test]
fn role_losing_channel_visibility_during_a_429_wait_blocks_retry_until_reconfirmed() {
    use SimulatedResult::{Complete, Limited};
    let active = plan(rows("a", 1, "live", &["active"]));
    let mut slot = Slot::new("a");
    let reset = UNIX_EPOCH + TICK + TICK;
    assert!(slot.observe(&active, UNIX_EPOCH, Limited(reset)));

    slot.role_can_view_channel = Some(false);
    assert!(slot.can_send && slot.can_mention_role);
    assert!(!slot.observe(&active, reset, Complete));
    slot.role_can_view_channel = None;
    assert!(!slot.observe(&active, reset + TICK, Complete));
    assert_eq!((slot.attempts, slot.completions), (1, 0));

    slot.role_can_view_channel = Some(true);
    let restored = reset + TICK + TICK;
    assert!(slot.observe(&active, restored, Complete));
    assert!(!slot.observe(&active, restored + TICK, Complete));
    assert_eq!((slot.attempts, slot.completions), (2, 1));
}

#[test]
fn reset_requires_a_fresh_eligible_plan_and_send_and_mention_rights() {
    use SimulatedResult::{Complete, Limited};
    let active = plan(rows("a", 1, "live", &["active"]));
    let mut missing = rows("a", 2, "live", &["active"]);
    missing
        .entitlements
        .retain(|grant| grant.module_id != MODULE);
    let mut slot = Slot::new("a");
    let reset = UNIX_EPOCH + TICK;
    assert!(slot.observe(&active, UNIX_EPOCH, Limited(reset)));
    for denied in [
        plan(rows("b", 1, "live", &["active"])),
        plan(missing),
        plan(rows("a", 3, "live", &["expired"])),
        plan(rows("a", 4, "disabled", &["active"])),
    ] {
        assert!(!slot.observe(&denied, reset, Complete));
    }
    let restored = plan(rows("a", 5, "live", &["active"]));
    slot.can_mention_role = false;
    assert!(!slot.observe(&restored, reset, Complete));
    slot.can_mention_role = true;
    slot.can_send = false;
    assert!(!slot.observe(&restored, reset, Complete));
    slot.can_send = true;
    assert!(slot.observe(&restored, reset, Complete));
    assert!(!slot.observe(&restored, reset + TICK, Complete));
    assert_eq!((slot.attempts, slot.completions), (2, 1));
}

#[test]
fn a_429_reset_before_either_pinned_deadline_cannot_qualify_on_replay() {
    use SimulatedResult::Complete;
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let early = UNIX_EPOCH + TICK;
    let boundary = early + TICK;
    for (due_at, cooldown_until) in [(boundary, early), (early, boundary), (boundary, boundary)] {
        // Simulate independent central histories for the same local identifiers.
        let retry = |guild, reset| {
            let mut slot = Slot::new(guild);
            slot.reminder.due_at = due_at;
            slot.reminder.cooldown_until = cooldown_until;
            slot.attempt = Attempt::After429 {
                reset_at: Some(reset),
            };
            slot
        };
        let mut first = retry("a", early);
        let mut second = retry("b", boundary);
        assert_eq!(first.reminder.reminder_id, second.reminder.reminder_id);

        // Both deadlines have elapsed. Only B's reset reaches the later one.
        assert!(!first.observe(&a, boundary, Complete));
        assert!(second.observe(&b, boundary, Complete));
        assert!(!first.observe(&a, boundary + TICK, Complete));
        assert_eq!((first.attempts, first.completions), (0, 0));

        // Correct A's history without changing the occurrence or either deadline.
        first.attempt = Attempt::After429 {
            reset_at: Some(boundary),
        };
        assert!(first.observe(&a, boundary + TICK, Complete));
        assert!(!first.observe(&a, boundary + TICK + TICK, Complete));
        assert!(!second.observe(&b, boundary + TICK + TICK, Complete));
        assert_eq!((first.attempts, first.completions), (1, 1));
        assert_eq!((second.attempts, second.completions), (1, 1));
    }
}
