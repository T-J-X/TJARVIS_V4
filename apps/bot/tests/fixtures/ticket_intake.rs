//! Synthetic callback only. The authenticated opener, verified open action
//! and current panel are independent fixture inputs. No signature parser.
//! No Discord responses, durable reservations, publication or ticket writes.
use std::{
    cell::RefCell,
    time::{Duration, UNIX_EPOCH},
};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent, Value,
};
use tjarvis_bot::tickets::button::{match_posted_button, PostedPanel, VerifiedOpenButton};
use tjarvis_modules::tickets::{
    forms::{missing_required_positions, FormField, FormPresence, TicketForm},
    preflight_intake, IntakeKeys, TicketInteraction, TicketPanel,
};

const MODULE: &str = "tickets-and-transcripts";
const GUILD: &str = "guild-a";
const POST: PostedPanel<'static> = PostedPanel {
    panel: TicketPanel {
        guild_id: GUILD,
        panel_id: "panel-a",
        enabled: true,
    },
    channel_id: "support",
    message_id: Some("post"),
    as_of: UNIX_EPOCH,
};

// Synthetic selection independent of the event and the supplied field IDs.
#[derive(Clone, Copy)]
struct SelectedForm {
    id: &'static str,
    definition: TicketForm<'static>,
    submission: Option<FormPresence<'static>>,
}

#[derive(Clone, Copy)]
enum Selection<'a> {
    Unknown,
    NoForm,
    Selected(&'a SelectedForm),
}

struct Intake<'a> {
    guild: &'a str,
    opener: &'a str,
    verified: Vec<VerifiedOpenButton<'a>>,
    panels: Vec<PostedPanel<'a>>,
    selection: Selection<'a>,
    calls: Cell<usize>,
    selection_checks: Cell<usize>,
    admitted: RefCell<Vec<IntakeKeys>>,
}

impl<'a> Intake<'a> {
    fn new(id: &'a str) -> Self {
        Self {
            guild: GUILD,
            opener: "opener-a",
            verified: vec![VerifiedOpenButton {
                interaction: TicketInteraction {
                    guild_id: GUILD,
                    panel_id: "panel-a",
                    opener_user_id: "opener-a",
                    interaction_id: id,
                },
                channel_id: "support",
                message_id: "post",
                custom_id: "fixture:open",
                as_of: UNIX_EPOCH,
            }],
            panels: vec![POST],
            selection: Selection::NoForm,
            calls: Cell::new(0),
            selection_checks: Cell::new(0),
            admitted: RefCell::default(),
        }
    }
}

impl Dispatcher for Intake<'_> {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        // Same synthetic gate as the catalogue probe. No Tickets policy is assigned.
        &[Capability::DiscordModeration]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        self.calls.set(self.calls.get() + 1);
        let Some((panel, request)) = match_posted_button(
            self.guild,
            self.opener,
            event,
            context,
            UNIX_EPOCH,
            &self.verified,
            &self.panels,
        ) else {
            return DispatchResult::Ignored;
        };
        self.selection_checks.set(self.selection_checks.get() + 1);
        match self.selection {
            Selection::Unknown => return DispatchResult::Ignored,
            Selection::NoForm => {}
            Selection::Selected(selected) => {
                let missing = missing_required_positions(
                    self.guild,
                    panel,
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
        }

        let Ok(keys) = preflight_intake(self.guild, panel, request) else {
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

fn payload(guild: &str, actor: &str, id: &str) -> Value {
    json!({
        "type": 3, "id": id, "guild_id": guild, "member": {"user": {"id": actor}},
        "data": {"component_type": 2, "custom_id": "fixture:open"},
        "channel_id": "support", "message": {"id": "post"}
    })
}

fn interaction(sequence: u64, guild: &str, actor: &str, id: &str) -> Event {
    let frame = json!({
        "op": 0, "t": "INTERACTION_CREATE", "s": sequence,
        "d": payload(guild, actor, id)
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&frame.to_string()).unwrap()).unwrap()
}

fn send(
    config: &CompiledRuntimeConfig,
    handler: &Intake<'_>,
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
    let mut intake = Intake::new("ix-1");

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

    // The message subscription must never admit a lookalike interaction.
    let message = frame("MESSAGE_CREATE", first.payload.clone());
    assert!(matches!(send(&active, &intake, &message, true), Ignored));
    assert_eq!(intake.calls.get(), 1);
    assert_eq!(intake.selection_checks.get(), 0);
    assert!(intake.admitted.borrow().is_empty());

    let replay = interaction(18, GUILD, "opener-a", "ix-1");
    assert_ne!(first.dedupe_key, replay.dedupe_key);
    assert!(matches!(send(&active, &intake, &first, true), Dispatched));
    assert!(matches!(send(&active, &intake, &replay, true), Ignored));

    // Even a fully rebound source cannot bypass the global interaction key.
    intake.opener = "opener-b";
    intake.verified[0].interaction.opener_user_id = "opener-b";
    intake.verified[0].interaction.panel_id = "panel-b";
    intake.panels[0].panel.panel_id = "panel-b";
    let rebound = interaction(19, GUILD, "opener-b", "ix-1");
    assert!(matches!(send(&active, &intake, &rebound, true), Ignored));
    assert_eq!(intake.selection_checks.get(), 3);
    assert_eq!(intake.admitted.borrow().len(), 1);

    intake.verified[0].interaction.interaction_id = "ix-2";
    let fresh = interaction(21, GUILD, "opener-b", "ix-2");
    assert!(matches!(send(&active, &intake, &fresh, true), Dispatched));
    let ledger = intake.admitted.borrow();
    assert_eq!(ledger.len(), 2);
    assert!(ledger[0].interaction_key() == "interaction:ix-1");
    assert!(ledger[0].creation_key() == "ticket:create:guild-a:panel-a:opener-a:ix-1");
    assert!(ledger[1].interaction_key() == "interaction:ix-2");
    assert!(ledger[1].creation_key() == "ticket:create:guild-a:panel-b:opener-b:ix-2");
}

// Every source test starts with its own interaction and an empty ledger.
// Require an actual callback, then prove it stopped before form selection.
#[track_caller]
fn reject_source<'a>(
    active: &CompiledRuntimeConfig,
    id: &'a str,
    change: impl FnOnce(&mut Intake<'a>, &mut Value),
) {
    let mut intake = Intake::new(id);
    let mut data = payload(GUILD, "opener-a", id);
    change(&mut intake, &mut data);
    let event = frame("INTERACTION_CREATE", data);
    assert!(matches!(
        send(active, &intake, &event, true),
        DispatchResult::Ignored
    ));
    assert_eq!(intake.calls.get(), 1);
    assert_eq!(intake.selection_checks.get(), 0);
    assert!(intake.admitted.borrow().is_empty());
}

#[test]
fn a_reposted_or_moved_panel_rejects_the_previous_button_before_form_selection() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    // The click and its verification still agree. Only the panel row changed.
    reject_source(&active, "ix-repost", |probe, _| {
        probe.panels[0].message_id = Some("replacement");
    });
    reject_source(&active, "ix-moved", |probe, _| {
        probe.panels[0].channel_id = "new-support";
    });
    reject_source(&active, "ix-old-component", |probe, data| {
        probe.panels[0].message_id = Some("replacement");
        data["message"]["id"] = json!("replacement");
    });

    let mut current = Intake::new("ix-current");
    current.panels[0].message_id = Some("replacement");
    current.verified[0].message_id = "replacement";
    let mut data = payload(GUILD, "opener-a", "ix-current");
    data["message"]["id"] = json!("replacement");
    let click = frame("INTERACTION_CREATE", data);
    assert!(matches!(
        send(&active, &current, &click, true),
        DispatchResult::Dispatched
    ));
    assert_eq!(current.admitted.borrow().len(), 1);
}

#[test]
fn the_verified_action_actor_panel_and_routed_guild_must_agree_independently() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    reject_source(&active, "ix-actor", |probe, _| probe.opener = "opener-b");
    reject_source(&active, "ix-confirmed-actor", |probe, _| {
        probe.verified[0].interaction.opener_user_id = "opener-b";
    });
    reject_source(&active, "ix-action", |probe, _| {
        probe.verified[0].custom_id = "fixture:other"
    });
    reject_source(&active, "ix-confirmed-id", |probe, _| {
        probe.verified[0].interaction.interaction_id = "other";
    });
    reject_source(&active, "ix-panel", |probe, _| {
        probe.panels[0].panel.panel_id = "panel-b"
    });
    reject_source(&active, "ix-confirmed-panel", |probe, _| {
        probe.verified[0].interaction.panel_id = "panel-b";
    });
    reject_source(&active, "ix-tenant", |probe, _| probe.guild = "guild-b");
    reject_source(&active, "ix-panel-tenant", |probe, _| {
        probe.panels[0].panel.guild_id = "guild-b"
    });
    reject_source(&active, "ix-confirmed-tenant", |probe, _| {
        probe.verified[0].interaction.guild_id = "guild-b";
    });

    let other = plan(rows("guild-b", 1, "live", &["active"]));
    let foreign = interaction(17, "guild-b", "opener-a", "ix-foreign-route");
    let prior = Intake::new("ix-foreign-route");
    assert!(matches!(
        send(&other, &prior, &foreign, true),
        DispatchResult::Ignored
    ));
    assert_eq!(prior.calls.get(), 1);
    assert_eq!(prior.selection_checks.get(), 0);
    assert!(prior.admitted.borrow().is_empty());

    let mut local = Intake::new("ix-local");
    local.guild = "guild-b";
    local.verified[0].interaction.guild_id = "guild-b";
    local.panels[0].panel.guild_id = "guild-b";
    let valid = interaction(18, "guild-b", "opener-a", "ix-local");
    assert!(matches!(
        send(&other, &local, &valid, true),
        DispatchResult::Dispatched
    ));
    let ledger = local.admitted.borrow();
    assert_eq!(ledger.len(), 1);
    assert!(ledger[0].creation_key() == "ticket:create:guild-b:panel-a:opener-a:ix-local");
}

#[test]
fn only_unique_current_and_enabled_evidence_can_identify_a_post() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    reject_source(&active, "ix-disabled", |probe, _| {
        probe.panels[0].panel.enabled = false
    });
    reject_source(&active, "ix-unposted", |probe, _| {
        probe.panels[0].message_id = None
    });
    reject_source(&active, "ix-no-panel", |probe, _| probe.panels.clear());
    reject_source(&active, "ix-no-action", |probe, _| probe.verified.clear());
    reject_source(&active, "ix-double", |probe, _| probe.panels.push(POST));
    reject_source(&active, "ix-conflict", |probe, _| {
        probe.panels.push(PostedPanel {
            message_id: Some("other"),
            ..POST
        });
    });
    reject_source(&active, "ix-repeat", |probe, _| {
        probe.verified.push(probe.verified[0])
    });
    let second = Duration::from_secs(1);
    for (label, time) in [
        ("old", UNIX_EPOCH - second),
        ("future", UNIX_EPOCH + second),
    ] {
        reject_source(&active, &format!("ix-{label}-post"), |probe, _| {
            probe.panels[0].as_of = time
        });
        reject_source(&active, &format!("ix-{label}-button"), |probe, _| {
            probe.verified[0].as_of = time
        });
    }
}

#[test]
fn a_partial_or_different_interaction_cannot_stand_in_for_a_button() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    for (case, field, value) in [
        ("id", "id", json!(null)),
        ("modal", "type", json!(5)),
        ("missing-type", "type", json!(null)),
        ("member", "member", json!(null)),
        ("other-member", "member", json!({"user":{"id":"opener-b"}})),
        ("other-user", "user", json!({"id":"opener-b"})),
        ("other-user-id", "user_id", json!("opener-b")),
        ("channel", "channel_id", json!("elsewhere")),
        ("null-channel", "channel_id", json!(null)),
        ("other-message", "message", json!({"id":"old"})),
        ("null-message", "message", json!(null)),
        ("wrong-type", "message", json!({"id": 1})),
        ("conflicting-message", "message_id", json!("different")),
        ("no-component", "data", json!(null)),
        (
            "select",
            "data",
            json!({"component_type":3,"custom_id":"fixture:open"}),
        ),
        ("missing-custom-id", "data", json!({"component_type":2})),
    ] {
        reject_source(&active, &format!("ix-wire-{case}"), |_, data| {
            data[field] = value
        });
    }
    reject_source(&active, "ix-direct", |_, data| {
        data.as_object_mut().unwrap().remove("message");
        data["message_id"] = json!("post");
    });
    reject_source(&active, "ix:invalid", |_, _| {});
    reject_source(&active, "ix-invalid-post", |probe, data| {
        probe.panels[0].message_id = Some("*");
        probe.verified[0].message_id = "*";
        data["message"]["id"] = json!("*");
    });
    reject_source(&active, "ix-invalid-custom", |probe, data| {
        probe.verified[0].custom_id = " ";
        data["data"]["custom_id"] = json!(" ");
    });
}

#[test]
fn repeated_source_fields_fail_raw_decoding_before_the_intake_callback() {
    let active = plan(rows(GUILD, 1, "live", &["active"]));
    for (case, field, replacement) in [
        (
            "message",
            r#""message":{"id":"post"}"#,
            r#""message":null,"mess\u0061ge":{"id":"post"}"#,
        ),
        (
            "nested-id",
            r#""id":"post""#,
            r#""id":"old","i\u0064":"post""#,
        ),
        (
            "channel",
            r#""channel_id":"support""#,
            r#""channel_id":"support","channel_id":"support""#,
        ),
        (
            "opener",
            r#""id":"opener-a""#,
            r#""id":"other","id":"opener-a""#,
        ),
        ("kind", r#""type":3"#, r#""type":5,"t\u0079pe":3"#),
        ("data", r#""data":"#, r#""data":null,"d\u0061ta":"#),
        (
            "component",
            r#""component_type":2"#,
            r#""component_type":3,"component_type":2"#,
        ),
        (
            "action",
            r#""custom_id":"fixture:open""#,
            r#""custom_id":"other","custom_\u0069d":"fixture:open""#,
        ),
    ] {
        let id = format!("ix-raw-{case}");
        let intake = Intake::new(&id);
        let control = json!({
            "op": 0, "t": "INTERACTION_CREATE", "s": 17, "d": payload(GUILD, "opener-a", &id)
        });
        let original = control.to_string();
        assert_eq!(original.matches(field).count(), 1);
        let raw = original.replacen(field, replacement, 1);
        assert_eq!(serde_json::from_str::<Value>(&raw).unwrap(), control);
        let decoded = RawGatewayEvent::from_json_str(&raw).map(|frame| {
            let event = Event::from_raw(frame).unwrap();
            send(&active, &intake, &event, true)
        });
        assert!(decoded.is_err());
        assert_eq!(intake.calls.get(), 0);
        assert_eq!(intake.selection_checks.get(), 0);
        assert!(intake.admitted.borrow().is_empty());
        // The unambiguous original is independently eligible. Its keys
        // must still be available after the malformed frame was rejected.
        let raw = RawGatewayEvent::from_json_str(&original).unwrap();
        let event = Event::from_raw(raw).unwrap();
        assert!(matches!(
            send(&active, &intake, &event, true),
            DispatchResult::Dispatched
        ));
        assert_eq!(intake.calls.get(), 1);
        assert_eq!(intake.selection_checks.get(), 1);
        assert_eq!(intake.admitted.borrow().len(), 1);
    }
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
    let mut intake = Intake::new("ix-form");
    intake.selection = Selection::Selected(&SELECTED);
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
    for (id, opener, mut selected) in [
        ("ix-absent", "opener-a", unavailable),
        ("ix-partial", "opener-a", partial),
        ("ix-foreign", "opener-a", foreign),
        ("ix-swapped", "opener-b", SELECTED),
    ] {
        let mut rejected = Intake::new(id);
        if let Some(submission) = &mut selected.submission {
            submission.interaction.interaction_id = id;
        }
        rejected.opener = opener;
        rejected.verified[0].interaction.opener_user_id = opener;
        rejected.selection = Selection::Selected(&selected);
        let event = interaction(17, GUILD, rejected.opener, id);
        assert!(matches!(send(&active, &rejected, &event, true), Ignored));
        assert_eq!(rejected.selection_checks.get(), 1);
        assert!(rejected.admitted.borrow().is_empty());
    }
    let mut unknown = Intake::new("ix-unknown");
    unknown.selection = Selection::Unknown;
    let event = interaction(17, GUILD, "opener-a", "ix-unknown");
    assert!(matches!(send(&active, &unknown, &event, true), Ignored));
    assert_eq!(unknown.selection_checks.get(), 1);
    assert!(unknown.admitted.borrow().is_empty());

    let replay = interaction(18, GUILD, "opener-a", "ix-form");
    assert!(matches!(send(&active, &intake, &first, true), Dispatched));
    assert!(matches!(send(&active, &intake, &replay, true), Ignored));
    assert_eq!(intake.calls.get(), 2);
    let ledger = intake.admitted.borrow();
    assert_eq!(ledger.len(), 1);
    assert!(ledger[0].interaction_key() == "interaction:ix-form");
    assert!(ledger[0].creation_key() == "ticket:create:guild-a:panel-a:opener-a:ix-form");
}
