//! Synthetic callback only. The fixture supplies a resolved panel and actor,
//! bypassing unimplemented authentication and signed component verification.
//! No Discord responses, durable reservations, publication or ticket writes.
use std::{cell::RefCell, time::UNIX_EPOCH};

use super::{
    dispatch_compiled, json, plan, rows, Capability, Cell, CompiledRuntimeConfig, DispatchContext,
    DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_modules::tickets::{
    forms::{missing_required_positions, FormField, FormPresence, TicketForm},
    preflight_intake, IntakeKeys, TicketInteraction, TicketPanel,
};

const MODULE: &str = "tickets-and-transcripts";
const GUILD: &str = "guild-a";

// Synthetic selection independent of the event and the supplied field IDs.
#[derive(Clone, Copy)]
struct SelectedForm {
    id: &'static str,
    definition: TicketForm<'static>,
    submission: Option<FormPresence<'static>>,
}

struct Intake {
    selected: Option<SelectedForm>,
    panel: TicketPanel<'static>,
    calls: Cell<usize>,
    admitted: RefCell<Vec<IntakeKeys>>,
}

impl Dispatcher for Intake {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        // Same synthetic gate as the catalogue probe. No Tickets policy is assigned.
        &[Capability::DiscordModeration]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        self.calls.set(self.calls.get() + 1);
        // Tickets also subscribes to messages. A message ID cannot reserve a ticket.
        if event.event_type.as_str() != "INTERACTION_CREATE" {
            return DispatchResult::Ignored;
        }
        let (Some(opener_user_id), Some(interaction_id)) = (
            event.payload["member"]["user"]["id"].as_str(),
            event.payload["id"].as_str(),
        ) else {
            return DispatchResult::Ignored;
        };
        let request = TicketInteraction {
            guild_id: event.guild_id.as_deref().unwrap(),
            panel_id: self.panel.panel_id,
            opener_user_id,
            interaction_id,
        };
        let guild = context.guild_id.as_deref().unwrap();
        if let Some(selected) = &self.selected {
            let missing = missing_required_positions(
                guild,
                self.panel,
                request,
                selected.id,
                UNIX_EPOCH,
                &[selected.definition],
                selected.submission.as_slice(),
            );
            if !matches!(missing.as_deref(), Some([])) {
                return DispatchResult::Ignored;
            }
        }

        let Ok(keys) = preflight_intake(guild, self.panel, request) else {
            return DispatchResult::Ignored;
        };
        // One mock transaction checks both keys before reserving either.
        // Ignored represents a replay in this test, without a real acknowledgement.
        let mut ledger = self.admitted.borrow_mut();
        if ledger.iter().any(|entry| {
            entry.interaction_key() == keys.interaction_key()
                || entry.creation_key() == keys.creation_key()
        }) {
            return DispatchResult::Ignored;
        }
        ledger.push(keys);
        DispatchResult::Dispatched
    }
}

fn interaction(sequence: u64, guild: &str, actor: &str, id: &str) -> Event {
    let frame = json!({
        "op": 0, "t": "INTERACTION_CREATE", "s": sequence,
        "d": {"id": id, "guild_id": guild, "member": {"user": {"id": actor}}}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&frame.to_string()).unwrap()).unwrap()
}

fn send(
    config: &CompiledRuntimeConfig,
    handler: &Intake,
    event: &Event,
    capable: bool,
) -> DispatchResult {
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
    dispatch_compiled(config, handler, event, &context)
}

#[test]
fn ticket_intake_rejects_unentitled_routes_and_reserves_each_interaction_once() {
    use DispatchResult::{BlockedByCapability, Dispatched, Error, Ignored};

    let mut input = rows(GUILD, 1, "live", &["active"]);
    let active = plan(input.clone());
    let disabled = plan(rows(GUILD, 1, "disabled", &["active"]));
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let denied = plan(input);
    let mut intake = Intake {
        selected: None,
        panel: TicketPanel {
            guild_id: GUILD,
            panel_id: "panel-a",
            enabled: true,
        },
        calls: Cell::new(0),
        admitted: RefCell::default(),
    };

    let first = interaction(17, GUILD, "opener-a", "ix-1");
    let foreign = interaction(17, "guild-b", "opener-a", "ix-1");
    assert!(matches!(send(&active, &intake, &foreign, true), Error(_)));
    assert!(matches!(send(&denied, &intake, &first, true), Ignored));
    assert!(matches!(send(&disabled, &intake, &first, true), Ignored));
    assert!(matches!(
        send(&active, &intake, &first, false),
        BlockedByCapability
    ));
    assert_eq!(intake.calls.get(), 0);
    assert!(intake.admitted.borrow().is_empty());

    let mut missing_id = first.clone();
    missing_id.payload["id"] = json!(null);
    let mut missing_opener = first.clone();
    missing_opener.payload["member"] = json!(null);
    for bad in [
        super::frame("MESSAGE_CREATE", first.payload.clone()),
        missing_id,
        missing_opener,
        interaction(17, GUILD, "opener-a", "ix:1"),
    ] {
        assert!(matches!(send(&active, &intake, &bad, true), Ignored));
    }
    intake.panel.enabled = false;
    assert!(matches!(send(&active, &intake, &first, true), Ignored));
    intake.panel.enabled = true;
    assert_eq!(intake.calls.get(), 5);
    assert!(intake.admitted.borrow().is_empty());

    let replay = interaction(18, GUILD, "opener-a", "ix-1");
    assert_ne!(first.dedupe_key, replay.dedupe_key);
    assert!(matches!(send(&active, &intake, &first, true), Dispatched));
    assert!(matches!(send(&active, &intake, &replay, true), Ignored));
    let changed_actor = interaction(19, GUILD, "opener-b", "ix-1");
    assert!(matches!(
        send(&active, &intake, &changed_actor, true),
        Ignored
    ));
    intake.panel.panel_id = "panel-b";
    let changed_panel = interaction(20, GUILD, "opener-a", "ix-1");
    assert!(matches!(
        send(&active, &intake, &changed_panel, true),
        Ignored
    ));
    assert_eq!(intake.calls.get(), 9);
    assert_eq!(intake.admitted.borrow().len(), 1);

    let fresh = interaction(21, GUILD, "opener-b", "ix-2");
    assert!(matches!(send(&active, &intake, &fresh, true), Dispatched));
    let ledger = intake.admitted.borrow();
    assert_eq!(ledger.len(), 2);
    assert!(ledger[0].interaction_key() == "interaction:ix-1");
    assert!(ledger[0].creation_key() == "ticket:create:guild-a:panel-a:opener-a:ix-1");
    assert!(ledger[1].interaction_key() == "interaction:ix-2");
    assert!(ledger[1].creation_key() == "ticket:create:guild-a:panel-b:opener-b:ix-2");
}

#[test]
fn a_selected_form_must_be_complete_before_either_intake_key_is_reserved() {
    use DispatchResult::{BlockedByCapability, Dispatched, Ignored};

    const REQUIRED: FormField<'static> = FormField {
        form_id: "form-a",
        field_id: "required",
        position: 8,
        required: true,
    };
    const FORM: TicketForm<'static> = TicketForm {
        guild_id: GUILD,
        panel_id: "panel-a",
        form_id: REQUIRED.form_id,
        enabled: true,
        as_of: UNIX_EPOCH,
        fields: &[
            REQUIRED,
            FormField {
                field_id: "optional",
                position: 2,
                required: false,
                ..REQUIRED
            },
        ],
    };
    const COMPLETE: FormPresence<'static> = FormPresence {
        interaction: TicketInteraction {
            guild_id: GUILD,
            panel_id: "panel-a",
            opener_user_id: "opener-a",
            interaction_id: "ix-form",
        },
        form_id: "form-a",
        as_of: UNIX_EPOCH,
        answered_field_ids: &[REQUIRED.field_id],
    };
    const SELECTED: SelectedForm = SelectedForm {
        id: "form-a",
        definition: FORM,
        submission: Some(COMPLETE),
    };

    let mut input = rows(GUILD, 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let denied = plan(input);
    let mut intake = Intake {
        panel: TicketPanel {
            guild_id: GUILD,
            panel_id: "panel-a",
            enabled: true,
        },
        selected: Some(SELECTED),
        calls: Cell::new(0),
        admitted: RefCell::default(),
    };
    let first = interaction(17, GUILD, "opener-a", "ix-form");
    assert!(matches!(send(&denied, &intake, &first, true), Ignored));
    assert!(matches!(
        send(&active, &intake, &first, false),
        BlockedByCapability
    ));
    assert_eq!(intake.calls.get(), 0);
    assert!(intake.admitted.borrow().is_empty());

    // Missing evidence is different from a panel with no form.
    let mut unavailable = SELECTED;
    unavailable.submission = None;
    let mut partial = SELECTED;
    partial.submission = Some(FormPresence {
        answered_field_ids: &["optional"],
        ..COMPLETE
    });
    let mut foreign = SELECTED;
    foreign.definition.guild_id = "guild-b";
    let swapped = interaction(17, GUILD, "opener-b", "ix-form");
    for (selected, event) in [
        (unavailable, &first),
        (partial, &first),
        (foreign, &first),
        (SELECTED, &swapped),
    ] {
        intake.selected = Some(selected);
        assert!(matches!(send(&active, &intake, event, true), Ignored));
        assert!(intake.admitted.borrow().is_empty());
    }
    assert_eq!(intake.calls.get(), 4);

    intake.selected = Some(SELECTED);
    let replay = interaction(18, GUILD, "opener-a", "ix-form");
    assert!(matches!(send(&active, &intake, &first, true), Dispatched));
    assert!(matches!(send(&active, &intake, &replay, true), Ignored));
    assert_eq!(intake.calls.get(), 6);
    let ledger = intake.admitted.borrow();
    assert_eq!(ledger.len(), 1);
    assert!(ledger[0].interaction_key() == "interaction:ix-form");
    assert!(ledger[0].creation_key() == "ticket:create:guild-a:panel-a:opener-a:ix-form");
}
