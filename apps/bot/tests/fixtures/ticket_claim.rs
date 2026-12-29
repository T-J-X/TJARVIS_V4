//! Synthetic staff action previews. Authentication and verification of the
//! signed, versioned staff component and its source are external fixtures.
//! No signature parser, reservation, assignment, audit write or response.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_modules::tickets::claim::{
    preview_staff_claim, ClaimAccess, ClaimInteraction, ClaimTarget, InteractionCheck, TicketState,
};

use tjarvis_modules::tickets::close::{preview_staff_close, CloseAccess, CloseRequest};

#[derive(Clone, Copy)]
enum VerifiedAction {
    Claim(ClaimInteraction<'static>),
    Close(CloseRequest<'static>),
}

const MODULE: &str = "tickets-and-transcripts";
const REQUEST: ClaimInteraction<'static> = ClaimInteraction {
    target: ClaimTarget {
        guild_id: "a",
        ticket_id: "ticket",
        channel_id: "channel",
    },
    staff_user_id: "staff",
    interaction_id: "009",
};

fn interaction(request: ClaimInteraction<'_>, sequence: u64) -> Event {
    let raw = json!({
        "op": 0, "t": "INTERACTION_CREATE", "s": sequence,
        "d": {"guild_id": request.target.guild_id, "channel_id": request.target.channel_id,
              "id": request.interaction_id, "message": {"id":"source"},
              "member": {"user": {"id": request.staff_user_id}}}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Observation {
    Unrouted,
    UnverifiedSource,
    NoLookup,
    ReadWithoutPreview,
    Previewed,
}
use Observation::*;

struct Probe {
    verified_component: Option<(VerifiedAction, &'static str)>,
    close_access: Option<CloseAccess<'static>>,
    authenticated_staff: &'static str,
    now: SystemTime,
    access: ClaimAccess<'static>,
    replay: InteractionCheck<'static>,
    state: TicketState<'static>,
    seen: Cell<Observation>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        // Same synthetic gate as ticket_intake, independent of staff authority.
        &[Capability::DiscordModeration]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        assert_eq!(self.seen.replace(UnverifiedSource), Unrouted);
        let Some((action, source)) = self.verified_component else {
            return DispatchResult::Ignored;
        };
        let request = match action {
            VerifiedAction::Claim(subject) => subject,
            VerifiedAction::Close(close) => close.subject,
        };
        let data = &event.payload;
        if event.event_type.as_str() != "INTERACTION_CREATE"
            || data["message"]["id"].as_str() != Some(source)
            || data["channel_id"].as_str() != Some(request.target.channel_id)
            || data["id"].as_str() != Some(request.interaction_id)
            || data["member"]["user"]["id"].as_str() != Some(request.staff_user_id)
        {
            return DispatchResult::Ignored;
        }
        self.seen.set(NoLookup);
        if let VerifiedAction::Close(close) = action {
            let preview = preview_staff_close(
                context.guild_id.as_deref().unwrap(),
                self.authenticated_staff,
                self.now,
                &[close],
                self.close_access.as_slice(),
                &[self.replay],
                |target| {
                    assert!(target == close.subject.target);
                    assert_eq!(self.seen.replace(ReadWithoutPreview), NoLookup);
                    std::slice::from_ref(&self.state)
                },
            );
            if let Some(proposal) = preview {
                assert_eq!(self.seen.replace(Previewed), ReadWithoutPreview);
                assert!(proposal.matches(close));
                assert!(proposal.interaction_key() == self.replay.interaction_key);
                assert_eq!(proposal.next_status(), "closed");
                assert_eq!(proposal.audit_event_name(), "ticket.closed");
            }
            return DispatchResult::Dispatched;
        }
        let preview = preview_staff_claim(
            context.guild_id.as_deref().unwrap(),
            self.authenticated_staff,
            request,
            self.now,
            &[self.access],
            &[self.replay],
            |target| {
                assert!(target == request.target);
                assert_eq!(self.seen.replace(ReadWithoutPreview), NoLookup);
                std::slice::from_ref(&self.state)
            },
        );
        if let Some(claim) = preview {
            assert_eq!(self.seen.replace(Previewed), ReadWithoutPreview);
            assert!(claim.matches(request));
            assert!(claim.claimed_by_user_id() == self.authenticated_staff);
            assert!(claim.interaction_key() == self.replay.interaction_key);
            assert_eq!(claim.next_status(), "claimed");
            assert_eq!(claim.audit_event_name(), "ticket.claimed");
        }
        DispatchResult::Dispatched
    }
}

impl Probe {
    fn current(request: ClaimInteraction<'static>, as_of: SystemTime) -> Self {
        Self {
            verified_component: Some((VerifiedAction::Claim(request), "source")),
            close_access: None,
            authenticated_staff: request.staff_user_id,
            now: as_of,
            access: ClaimAccess {
                request,
                as_of,
                staff_claim_authorized: true,
            },
            replay: InteractionCheck {
                interaction_key: "interaction:009",
                as_of,
                unclaimed: true,
            },
            state: TicketState {
                target: request.target,
                as_of,
                status: "open",
                claimed_by_user_id: None,
                closed_at: None,
            },
            seen: Cell::new(Unrouted),
        }
    }

    fn run(
        &self,
        config: &CompiledRuntimeConfig,
        event: &Event,
        capable: bool,
    ) -> (DispatchResult, Observation) {
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: if capable {
                vec![Capability::DiscordModeration]
            } else {
                vec![]
            },
        };
        let result = dispatch_compiled(config, self, event, &context);
        (result, self.seen.replace(Unrouted))
    }

    #[track_caller]
    fn check(&self, config: &CompiledRuntimeConfig, event: &Event, expected: Observation) {
        let (result, seen) = self.run(config, event, true);
        assert_eq!(seen, expected);
        match expected {
            Unrouted | UnverifiedSource => assert!(matches!(result, DispatchResult::Ignored)),
            NoLookup | ReadWithoutPreview | Previewed => {
                assert!(matches!(result, DispatchResult::Dispatched))
            }
        }
    }
}

#[test]
fn routing_and_lookalike_payloads_do_not_authorize_private_state() {
    let mut input = rows("a", 1, "live", &["active"]);
    let a = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let event = interaction(REQUEST, 17);
    let mut probe = Probe::current(REQUEST, UNIX_EPOCH);
    for denied in [
        plan(input),
        plan(rows("a", 2, "disabled", &["active"])),
        plan(rows("a", 3, "live", &["expired"])),
    ] {
        probe.check(&denied, &event, Unrouted);
    }
    assert!(matches!(
        probe.run(&a, &event, false),
        (DispatchResult::BlockedByCapability, Unrouted)
    ));
    for wire in ["MESSAGE_UPDATE", "MESSAGE_REACTION_ADD"] {
        probe.check(&a, &frame(wire, event.payload.clone()), Unrouted);
    }
    super::exercise(
        &a,
        MODULE,
        &frame("MESSAGE_REACTION_REMOVE", event.payload.clone()),
        "a",
        super::Unsupported,
    );
    probe.check(
        &a,
        &frame("MESSAGE_CREATE", event.payload.clone()),
        UnverifiedSource,
    );
    for (field, replacement) in [
        ("id", json!("9")),
        ("channel_id", json!("other")),
        ("message", json!({"id":"other"})),
    ] {
        let mut payload = event.payload.clone();
        payload[field] = replacement;
        probe.check(&a, &frame("INTERACTION_CREATE", payload), UnverifiedSource);
    }
    let swapped = ClaimInteraction {
        staff_user_id: "second",
        ..REQUEST
    };
    probe.check(&a, &interaction(swapped, 18), UnverifiedSource);
    probe.verified_component = None;
    probe.check(&a, &event, UnverifiedSource);
    probe.verified_component = Some((VerifiedAction::Claim(REQUEST), "source"));
    probe.authenticated_staff = swapped.staff_user_id;
    probe.check(&a, &event, NoLookup);
    probe.authenticated_staff = REQUEST.staff_user_id;
    probe.access.staff_claim_authorized = false;
    probe.check(&a, &event, NoLookup);
    probe.access.staff_claim_authorized = true;
    probe.check(&a, &event, Previewed);
}

#[test]
fn a_refreshed_claim_rechecks_tenant_state_and_global_interaction_history() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let first = interaction(REQUEST, 17);
    let retry = interaction(REQUEST, 18);
    assert!(first.dedupe_key != retry.dedupe_key);
    Probe::current(REQUEST, UNIX_EPOCH).check(&a, &first, Previewed);
    let later = UNIX_EPOCH + Duration::from_secs(1);
    let foreign = ClaimInteraction {
        target: ClaimTarget {
            guild_id: "b",
            ..REQUEST.target
        },
        ..REQUEST
    };
    let other = interaction(foreign, 18);
    let mut probe = Probe::current(REQUEST, later);
    assert!(matches!(
        probe.run(&a, &other, true),
        (DispatchResult::Error(_), Unrouted)
    ));
    probe.check(&b, &other, NoLookup);
    probe.access.as_of = UNIX_EPOCH;
    probe.check(&a, &retry, NoLookup);
    probe.access.as_of = later;
    probe.replay.as_of = UNIX_EPOCH;
    probe.check(&a, &retry, NoLookup);
    probe.replay.as_of = later;
    probe.state.as_of = UNIX_EPOCH;
    probe.check(&a, &retry, ReadWithoutPreview);
    probe.state.as_of = later;
    probe.state.target = foreign.target;
    probe.check(&a, &retry, ReadWithoutPreview);
    probe.state.target = REQUEST.target;
    probe.state.claimed_by_user_id = Some("second");
    probe.check(&a, &retry, ReadWithoutPreview);
    probe.state.claimed_by_user_id = None;
    // Previews consume nothing. Both controls pass until an external claim
    // on the same global key is confirmed, independent of guild or sequence.
    let mut lookalike = Probe::current(foreign, later);
    probe.check(&a, &retry, Previewed);
    lookalike.check(&b, &other, Previewed);
    probe.replay.unclaimed = false;
    probe.check(&a, &retry, NoLookup);
    lookalike.replay.unclaimed = false;
    lookalike.check(&b, &other, NoLookup);
}

#[test]
fn ambiguous_message_sources_stop_before_the_compiled_claim_lookup() {
    let active = plan(rows(REQUEST.target.guild_id, 1, "live", &["active"]));
    let probe = Probe::current(REQUEST, UNIX_EPOCH);
    let control = json!({
        "op": 0, "s": 17, "t": "INTERACTION_CREATE", "d": interaction(REQUEST, 17).payload
    });
    let frame = control.to_string();
    let source = r#""message":{"id":"source"}"#;
    assert_eq!(frame.matches(source).count(), 1);
    let deliver = |fields: &str| {
        // Insert the original fragment as text so duplicate keys reach the decoder.
        let raw = frame.replacen(source, fields, 1);
        RawGatewayEvent::from_json_str(&raw).map(|decoded| {
            let event = Event::from_raw(decoded).unwrap();
            probe.run(&active, &event, true)
        })
    };
    for fields in [
        source,
        r#""mess\u0061ge":{"\u0069d":"source","extra":{"id":null,"id":"opaque"}}"#,
    ] {
        assert!(matches!(
            deliver(fields),
            Ok((DispatchResult::Dispatched, Previewed))
        ));
    }
    for fields in [
        r#""message":null,"mess\u0061ge":{"id":"source"}"#,
        r#""message":{"id":"source"},"message":{"id":"source"}"#,
        r#""message":{"id":"other","i\u0064":"source"}"#,
        r#""message":{"id":"source","id":"source"}"#,
    ] {
        // A lossy JSON parse would produce the same lookup-eligible interaction.
        let collapsed: serde_json::Value =
            serde_json::from_str(&frame.replacen(source, fields, 1)).unwrap();
        assert!(collapsed == control);
        assert!(deliver(fields).is_err());
    }
}

#[test]
fn a_signed_close_needs_current_close_access_even_for_staff_who_can_claim() {
    let mut input = rows("a", 1, "live", &["active"]);
    let active = plan(input.clone());
    let event = interaction(REQUEST, 17);
    let mut probe = Probe::current(REQUEST, UNIX_EPOCH);
    let request = CloseRequest {
        subject: REQUEST,
        as_of: UNIX_EPOCH,
        reason_present: true,
    };
    let grant = CloseAccess {
        subject: REQUEST,
        as_of: UNIX_EPOCH,
        staff_close_authorized: true,
    };

    // Even a positive claim decision cannot stand in for a close decision.
    probe.verified_component = Some((VerifiedAction::Close(request), "source"));
    probe.check(&active, &event, NoLookup);
    probe.close_access = Some(grant);
    probe.access.staff_claim_authorized = false;
    probe.check(&active, &event, Previewed);
    assert!(matches!(
        probe.run(&active, &event, false),
        (DispatchResult::BlockedByCapability, Unrouted)
    ));
    let mut other = event.clone();
    other.payload["message"]["id"] = json!("another-post");
    probe.check(&active, &other, UnverifiedSource);
    probe.check(
        &active,
        &interaction(
            ClaimInteraction {
                staff_user_id: "other",
                ..REQUEST
            },
            18,
        ),
        UnverifiedSource,
    );
    probe.state.status = "closed";
    probe.check(&active, &event, ReadWithoutPreview);
    probe.state.status = "open";
    probe.replay.unclaimed = false;
    probe.check(&active, &event, NoLookup);
    probe.replay.unclaimed = true;
    probe.verified_component = Some((VerifiedAction::Claim(REQUEST), "source"));
    probe.check(&active, &event, NoLookup);

    probe.verified_component = Some((VerifiedAction::Close(request), "source"));
    input.current_runtime_config_version = Some(2);
    input.entitlements.retain(|row| row.module_id != MODULE);
    let locked = plan(input);
    assert!(locked.version > active.version);
    probe.check(&locked, &event, Unrouted);
}
