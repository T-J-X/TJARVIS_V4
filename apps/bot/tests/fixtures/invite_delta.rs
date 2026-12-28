//! Synthetic metadata only. The callback assumes an authenticated member event
//! and independently supplied intent, join coverage and snapshots. No credit,
//! member linkage, persistence or reward decisions.
use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tjarvis_modules::invites::{match_invite, InviteSnapshot, InviteUsage, MemberJoin};

const MODULE: &str = "invite-tracking-and-rewards";
const GUILD: &str = "guild-a";
const JOIN: &str = "GUILD_MEMBER_ADD";
const LEAVE: &str = "GUILD_MEMBER_REMOVE";
const FIRST: InviteUsage<'static> = InviteUsage {
    guild_id: GUILD,
    invite_code: "fixture-one",
    inviter_user_id: Some("source-one"),
    uses: 4,
};
const SECOND: InviteUsage<'static> = InviteUsage {
    invite_code: "fixture-two",
    inviter_user_id: Some("source-two"),
    uses: 9,
    ..FIRST
};
const INCREASED: InviteUsage<'static> = InviteUsage { uses: 5, ..FIRST };
const BEFORE: InviteSnapshot<'static> = InviteSnapshot {
    guild_id: GUILD,
    as_of: UNIX_EPOCH,
    current_and_complete: true,
    rows: &[FIRST, SECOND],
};

#[derive(Clone, Copy)]
struct Evidence<'a> {
    intent: Option<bool>,
    only_join: bool,
    joined_at: SystemTime,
    before: Option<InviteSnapshot<'a>>,
    after: Option<InviteSnapshot<'a>>,
}

fn valid_evidence() -> Evidence<'static> {
    Evidence {
        intent: Some(true),
        only_join: true,
        joined_at: UNIX_EPOCH + Duration::from_secs(1),
        before: Some(BEFORE),
        after: Some(InviteSnapshot {
            as_of: UNIX_EPOCH + Duration::from_secs(2),
            rows: &[SECOND, INCREASED],
            ..BEFORE
        }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    Unrouted,
    Skipped,
    Uncertain,
    Candidate,
}
use Observation::*;

struct Probe<'a> {
    evidence: Evidence<'a>,
    observed: Cell<Observation>,
}

impl Dispatcher for Probe<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // Supplied snapshots only. No Discord read or write.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert_eq!(self.observed.replace(Skipped), Unrouted);
        if event.event_type.as_str() != JOIN || self.evidence.intent != Some(true) {
            return DispatchResult::Ignored;
        }
        let guild = context.guild_id.as_deref().unwrap();
        let join = MemberJoin {
            guild_id: event.guild_id.as_deref().unwrap(),
            joined_at: self.evidence.joined_at,
            only_join_confirmed: self.evidence.only_join,
        };
        let Some(candidate) = match_invite(guild, join, self.evidence.before, self.evidence.after)
        else {
            self.observed.set(Uncertain);
            return DispatchResult::Ignored;
        };
        assert!(candidate.guild_id() == guild);
        assert!(candidate.invite_code() == FIRST.invite_code);
        assert!(Some(candidate.inviter_user_id()) == FIRST.inviter_user_id);
        self.observed.set(Candidate);
        DispatchResult::Dispatched
    }
}

#[track_caller]
fn check(
    config: &CompiledRuntimeConfig,
    wire: &str,
    evidence: Evidence<'_>,
    expected: Observation,
) {
    // Same synthetic member across guilds. Only the scoped observations count.
    let event = frame(
        wire,
        json!({"guild_id": config.guild_id, "user":{"id":"fixture-member"}}),
    );
    let context = DispatchContext {
        guild_id: Some(config.guild_id.clone()),
        shard_id: event.source_shard,
        event_sequence: event.sequence,
        capabilities: vec![],
    };
    let probe = Probe {
        evidence,
        observed: Cell::new(Unrouted),
    };
    let result = dispatch_compiled(config, &probe, &event, &context);
    assert_eq!(probe.observed.get(), expected);
    if expected == Candidate {
        assert!(matches!(result, DispatchResult::Dispatched));
    } else {
        assert!(matches!(result, DispatchResult::Ignored));
    }
}

#[test]
fn only_a_single_join_with_consistent_guild_snapshots_has_a_candidate() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let foreign = plan(rows("guild-b", 1, "live", &["active"]));
    let valid = valid_evidence();
    let latest = valid.after.unwrap();
    // Identical frame and reads yield the same evidence. There is no credit ledger.
    for _ in 0..2 {
        check(&active, JOIN, valid, Candidate);
    }
    check(&foreign, JOIN, valid, Uncertain);
    let unknown = |evidence: Evidence<'_>| check(&active, JOIN, evidence, Uncertain);
    unknown(Evidence {
        only_join: false,
        ..valid
    });
    unknown(Evidence {
        before: None,
        ..valid
    });
    unknown(Evidence {
        after: None,
        ..valid
    });
    let stale = InviteSnapshot {
        current_and_complete: false,
        ..BEFORE
    };
    unknown(Evidence {
        before: Some(stale),
        ..valid
    });
    let delayed = InviteSnapshot {
        current_and_complete: false,
        ..latest
    };
    unknown(Evidence {
        after: Some(delayed),
        ..valid
    });
    // A second increase or any contradictory row invalidates an apparent match.
    for conflicting in [
        InviteUsage { uses: 10, ..SECOND },
        InviteUsage {
            inviter_user_id: FIRST.inviter_user_id,
            ..SECOND
        },
        InviteUsage {
            guild_id: "guild-b",
            ..SECOND
        },
    ] {
        let rows = [INCREASED, conflicting];
        let after = InviteSnapshot {
            rows: &rows,
            ..latest
        };
        unknown(Evidence {
            after: Some(after),
            ..valid
        });
    }
}

#[test]
fn an_earlier_interval_cannot_supply_evidence_for_a_later_join() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let original = valid_evidence();
    check(&active, JOIN, original, Candidate);
    let later = Evidence {
        joined_at: UNIX_EPOCH + Duration::from_secs(3),
        ..original
    };
    check(&active, JOIN, later, Uncertain);
    check(&active, JOIN, original, Candidate);
}

#[test]
fn only_routed_adds_with_member_intent_reach_snapshot_comparison() {
    let valid = valid_evidence();
    let mut input = rows(GUILD, 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|row| row.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows(GUILD, 1, "disabled", &["active"]));
    for config in [&disabled, &locked] {
        for wire in [JOIN, LEAVE] {
            check(config, wire, valid, Unrouted);
        }
    }
    for intent in [None, Some(false)] {
        check(&active, JOIN, Evidence { intent, ..valid }, Skipped);
    }
    check(&active, LEAVE, valid, Skipped);
    for wire in [
        "GUILD_MEMBER_UPDATE",
        "INVITE_CREATE",
        "INVITE_DELETE",
        "INTERACTION_CREATE",
    ] {
        check(&active, wire, valid, Unrouted);
    }
}
