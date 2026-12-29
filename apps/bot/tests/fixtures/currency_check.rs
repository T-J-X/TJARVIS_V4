//! Test-only transaction proposals bound externally to synthetic message metadata.
//! No activity earns currency here. No key generation, wallet writes or delivery.
use std::cell::RefCell;

use super::{
    dispatch_compiled, frame, json, plan, rows, BTreeSet, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_modules::economy::{
    matches_ledger_change, validate_transaction, AdminOptIn, KeyCheck, KeyState, LedgerEntry,
    LedgerObservation, ProposedTransaction, TransactionBlock, WalletBalance,
};

const MODULE: &str = "advanced-economy-and-mini-games";
const KEY: &str = "Opaque fixture 007";

#[derive(Clone, Copy)]
struct Binding {
    message: &'static str,
    actor: &'static str,
    opt_in: Option<AdminOptIn<'static>>,
    wallet: WalletBalance<'static>,
    transaction: ProposedTransaction<'static>,
    key: Option<KeyCheck<'static>>,
}

fn binding(guild_id: &'static str, user_id: &'static str, message: &'static str) -> Binding {
    Binding {
        message,
        actor: user_id,
        opt_in: Some(AdminOptIn {
            guild_id,
            confirmed: true,
        }),
        wallet: WalletBalance {
            guild_id,
            user_id,
            balance: 6,
        },
        transaction: ProposedTransaction {
            guild_id,
            user_id,
            amount: -2,
            idempotency_key: KEY,
        },
        key: Some(KeyCheck {
            guild_id,
            idempotency_key: KEY,
            state: KeyState::Unused,
        }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    Unrouted,
    Unbound,
    Checked(Result<(), TransactionBlock>),
}
use Observation::*;

struct Probe {
    binding: Binding,
    consumed: RefCell<BTreeSet<(&'static str, &'static str)>>,
    seen: Cell<Observation>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // No Discord action.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert_eq!(self.seen.replace(Unbound), Unrouted);
        let b = self.binding;
        if event.event_type.as_str() != "MESSAGE_CREATE"
            || event.payload["id"].as_str() != Some(b.message)
            || event.payload["author"]["id"].as_str() != Some(b.actor)
        {
            return DispatchResult::Ignored;
        }
        // One sequential mock lookup across all actors in the guild. Neither
        // the actor nor the gateway sequence contributes to the unique pair.
        let guild = context.guild_id.as_deref().unwrap();
        let mut consumed = self.consumed.borrow_mut();
        let key = b.key.map(|mut check| {
            if matches!(check.state, KeyState::Unused)
                && check.guild_id == guild
                && check.idempotency_key == b.transaction.idempotency_key
                && consumed.contains(&(check.guild_id, check.idempotency_key))
            {
                check.state = KeyState::Duplicate;
            }
            check
        });
        let result =
            validate_transaction(guild, b.actor, b.opt_in, Some(b.wallet), b.transaction, key);
        self.seen.set(Checked(result));
        if result.is_ok() {
            assert!(consumed.insert((b.transaction.guild_id, b.transaction.idempotency_key)));
            DispatchResult::Dispatched
        } else {
            DispatchResult::Ignored
        }
    }
}

impl Probe {
    #[track_caller]
    fn check(&self, config: &CompiledRuntimeConfig, event: &Event, expected: Observation) {
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        let result = dispatch_compiled(config, self, event, &context);
        assert_eq!(self.seen.replace(Unrouted), expected);
        if event.guild_id != context.guild_id {
            assert!(matches!(result, DispatchResult::Error(_)));
        } else if expected == Checked(Ok(())) {
            assert!(matches!(result, DispatchResult::Dispatched));
        } else {
            assert!(matches!(result, DispatchResult::Ignored));
        }
    }
}

fn message(sequence: u64, guild: &str, id: &str, actor: &str) -> Event {
    let raw = json!({
        "op":0, "t":"MESSAGE_CREATE", "s": sequence,
        "d":{"guild_id":guild, "channel_id":"fixture", "id":id, "author":{"id":actor}}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

#[test]
fn one_bound_key_per_guild_survives_gateway_sequence_changes() {
    use TransactionBlock::{DuplicateKey, KeyUnknown, OptInRequired, ScopeMismatch};

    let mut input = rows("a", 1, "live", &["active"]);
    let a = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows("a", 1, "disabled", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let original = binding("a", "actor-a", "message-a");
    let mut probe = Probe {
        binding: original,
        consumed: RefCell::default(),
        seen: Cell::new(Unrouted),
    };
    let first = message(17, "a", original.message, original.actor);
    let replay = message(18, "a", original.message, original.actor);
    assert!(first.payload == replay.payload);
    assert_ne!(first.dedupe_key, replay.dedupe_key);
    for denied in [&locked, &disabled, &b] {
        probe.check(denied, &first, Unrouted);
        probe.check(denied, &replay, Unrouted);
    }
    probe.check(
        &a,
        &frame("INTERACTION_CREATE", first.payload.clone()),
        Unrouted,
    );
    probe.check(&a, &message(17, "a", original.message, "actor-b"), Unbound);
    probe.check(&a, &message(17, "a", "message-b", original.actor), Unbound);

    probe.binding.transaction.user_id = "actor-b";
    probe.check(&a, &first, Checked(Err(ScopeMismatch)));
    probe.binding = original;
    probe.binding.transaction.guild_id = "b";
    probe.check(&a, &first, Checked(Err(ScopeMismatch)));
    probe.binding = original;
    probe.binding.opt_in = None;
    probe.check(&a, &first, Checked(Err(OptInRequired)));
    probe.binding = original;
    let key = original.key.unwrap();
    for (evidence, reason) in [
        (None, KeyUnknown),
        (
            Some(KeyCheck {
                state: KeyState::Unknown,
                ..key
            }),
            KeyUnknown,
        ),
        (
            Some(KeyCheck {
                guild_id: "b",
                ..key
            }),
            ScopeMismatch,
        ),
        (
            Some(KeyCheck {
                idempotency_key: "Opaque fixture 7",
                ..key
            }),
            ScopeMismatch,
        ),
    ] {
        probe.binding.key = evidence;
        probe.check(&a, &first, Checked(Err(reason)));
    }
    assert!(probe.consumed.borrow().is_empty());

    probe.binding = original;
    probe.check(&a, &first, Checked(Ok(())));
    // A retry cannot reuse the prior opt-in or substitute missing key evidence.
    probe.binding.opt_in.as_mut().unwrap().confirmed = false;
    probe.check(&a, &replay, Checked(Err(OptInRequired)));
    probe.binding = original;
    probe.binding.key = None;
    probe.check(&a, &replay, Checked(Err(KeyUnknown)));
    probe.binding = original;
    probe.check(&a, &replay, Checked(Err(DuplicateKey)));
    probe.binding = binding("a", "actor-b", "message-b");
    probe.check(
        &a,
        &message(19, "a", "message-b", "actor-b"),
        Checked(Err(DuplicateKey)),
    );
    assert_eq!(probe.consumed.borrow().len(), 1);
    // The identical opaque key is independent in another eligible guild.
    probe.binding = binding("b", "actor-a", "message-c");
    probe.check(
        &b,
        &message(20, "b", "message-c", "actor-a"),
        Checked(Ok(())),
    );
    assert!(*probe.consumed.borrow() == BTreeSet::from([("a", KEY), ("b", KEY)]));
}

#[test]
fn neither_matching_nor_conflicting_history_reopens_a_consumed_key() {
    let active = plan(rows("a", 1, "live", &["active"]));
    let original = binding("a", "actor-a", "message-a");
    let probe = Probe {
        binding: original,
        consumed: RefCell::default(),
        seen: Cell::new(Unrouted),
    };
    let event = |sequence| message(sequence, "a", original.message, original.actor);
    probe.check(&active, &event(1), Checked(Ok(())));

    // These are independent synthetic observations, never generated by
    // dispatch. The original key evidence describes the pre-change lookup.
    let record = LedgerEntry {
        guild_id: "a",
        user_id: "actor-a",
        amount: -2,
        idempotency_key: KEY,
    };
    let other = LedgerEntry {
        user_id: "actor-b",
        ..record
    };
    for (sequence, records, expected) in [
        (2, &[record][..], true),
        (3, &[record, other][..], false),
        (4, &[][..], false),
        (5, &[record][..], true),
    ] {
        let observed = LedgerObservation {
            complete_and_isolated: true,
            before: Some(original.wallet),
            key_before: original.key,
            after: Some(WalletBalance {
                balance: 4,
                ..original.wallet
            }),
            records,
        };
        assert_eq!(
            matches_ledger_change(
                "a",
                original.actor,
                original.opt_in,
                original.transaction,
                Some(observed)
            ),
            expected
        );
        probe.check(
            &active,
            &event(sequence),
            Checked(Err(TransactionBlock::DuplicateKey)),
        );
        assert_eq!(*probe.consumed.borrow(), BTreeSet::from([("a", KEY)]));
    }
}

#[test]
fn a_wildcard_never_consumes_a_key_or_collides_with_an_interior_star() {
    use TransactionBlock::{DuplicateKey, InvalidKey};

    let active = plan(rows("a", 1, "live", &["active"]));
    let proposal = |message, key| {
        let mut bound = binding("a", "actor-a", message);
        bound.transaction.idempotency_key = key;
        bound.key.as_mut().unwrap().idempotency_key = key;
        bound
    };
    let wildcard = proposal("wildcard", "*");
    let plain = proposal("plain", KEY);
    let literal = proposal("literal", "Opaque fixture *007");
    let mut probe = Probe {
        binding: wildcard,
        consumed: RefCell::default(),
        seen: Cell::new(Unrouted),
    };
    let mut expected = BTreeSet::new();
    // Each proposal keeps its own key and message across gateway retries.
    for (sequence, bound, outcome) in [
        (17, wildcard, Err(InvalidKey)),
        (18, plain, Ok(())),
        (19, wildcard, Err(InvalidKey)),
        (20, literal, Ok(())),
        (21, literal, Err(DuplicateKey)),
        (22, wildcard, Err(InvalidKey)),
        (23, plain, Err(DuplicateKey)),
    ] {
        probe.binding = bound;
        let event = message(sequence, "a", bound.message, bound.actor);
        probe.check(&active, &event, Checked(outcome));
        if outcome.is_ok() {
            assert!(expected.insert(("a", bound.transaction.idempotency_key)));
        }
        assert!(*probe.consumed.borrow() == expected);
    }
}
