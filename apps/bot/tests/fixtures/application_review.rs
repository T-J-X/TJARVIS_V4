//! Synthetic intake only. The fixture assumes an authenticated interaction and a
//! resolved submission binding. No answers, notes, signed components or sends.
use std::cell::RefCell;

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_modules::applications::{
    preflight_review, ApplicationForm, ApplicationSubmission, ReviewBlock, ReviewChannelCheck,
    ReviewDestination, SubmissionInteraction,
};

const MODULE: &str = "applications-and-staff-recruitment";
const GUILD: &str = "guild-a";
const PRIVATE: ReviewChannelCheck<'static> = ReviewChannelCheck {
    guild_id: GUILD,
    channel_id: "private-a",
    private_confirmed: true,
    postable_confirmed: true,
};

struct Probe {
    form: ApplicationForm<'static>,
    submission: ApplicationSubmission<'static>,
    channel: Option<ReviewChannelCheck<'static>>,
    checked: Cell<Option<Result<(), ReviewBlock>>>,
    ledger: RefCell<Vec<ReviewDestination<'static>>>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[] // Metadata only. Channel-specific posting evidence is supplied independently.
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        // The original form, submission and destination are pinned independently
        // of both the intake channel and the current (possibly edited) form.
        let intake = SubmissionInteraction {
            guild_id: event.guild_id.as_deref().unwrap(),
            form_id: "form-a",
            submission_id: "submission-a",
            applicant_user_id: event.payload["member"]["user"]["id"]
                .as_str()
                .unwrap_or_default(),
            interaction_id: event.payload["id"].as_str().unwrap_or_default(),
            expected_review_channel_id: "private-a",
        };
        let result = preflight_review(
            context.guild_id.as_deref().unwrap(),
            intake,
            self.form,
            self.submission,
            self.channel,
        );
        let checked = result.as_ref().map(|_| ()).map_err(|error| *error);
        assert!(self.checked.replace(Some(checked)).is_none());
        let Ok(destination) = result else {
            return DispatchResult::Ignored;
        };

        // One in-memory observation per interaction. No durable reservation or acknowledgement.
        let mut ledger = self.ledger.borrow_mut();
        if ledger
            .iter()
            .any(|entry| entry.interaction_key() == destination.interaction_key())
        {
            return DispatchResult::Ignored;
        }
        ledger.push(destination);
        DispatchResult::Dispatched
    }
}

impl Probe {
    fn send(
        &self,
        config: &CompiledRuntimeConfig,
        event: &Event,
    ) -> (DispatchResult, Option<Result<(), ReviewBlock>>) {
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![],
        };
        let result = dispatch_compiled(config, self, event, &context);
        (result, self.checked.take())
    }
}

fn interaction(sequence: u64, guild: &str, actor: &str) -> Event {
    let raw = json!({
        "op": 0, "t": "INTERACTION_CREATE", "s": sequence,
        "d": {"id": "ix-a", "guild_id": guild, "channel_id": "public-intake",
              "member": {"user": {"id": actor}}}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

#[test]
fn private_review_rechecks_current_scope_before_observing_one_interaction() {
    use DispatchResult::{Dispatched, Error, Ignored};
    use ReviewBlock::{
        InvalidIdentifier, MissingChannelCheck, PostingRequired, PrivacyRequired, ScopeMismatch,
    };

    let mut input = rows(GUILD, 1, "live", &["active"]);
    let active = plan(input.clone());
    input.entitlements.retain(|grant| grant.module_id != MODULE);
    let locked = plan(input);
    let disabled = plan(rows(GUILD, 1, "disabled", &["active"]));
    let mut probe = Probe {
        form: ApplicationForm {
            guild_id: GUILD,
            form_id: "form-a",
            status: "live",
            review_channel_id: Some("private-a"),
        },
        submission: ApplicationSubmission {
            guild_id: GUILD,
            form_id: "form-a",
            submission_id: "submission-a",
            applicant_user_id: "applicant-a",
            status: "pending",
        },
        channel: Some(PRIVATE),
        checked: Cell::new(None),
        ledger: RefCell::default(),
    };

    let first = interaction(17, GUILD, "applicant-a");
    let foreign = interaction(17, "guild-b", "applicant-a");
    let reaction = frame("MESSAGE_REACTION_ADD", first.payload.clone());
    assert!(matches!(probe.send(&active, &foreign), (Error(_), None)));
    assert!(matches!(probe.send(&active, &reaction), (Ignored, None)));
    for config in [&disabled, &locked] {
        assert!(matches!(probe.send(config, &first), (Ignored, None)));
    }

    let blocked = |probe: &Probe, event: &Event, reason| {
        let (result, checked) = probe.send(&active, event);
        assert!(matches!(result, Ignored));
        assert_eq!(checked, Some(Err(reason)));
    };
    let mut missing = first.clone();
    missing.payload["member"] = json!(null);
    blocked(&probe, &missing, InvalidIdentifier);
    blocked(
        &probe,
        &interaction(17, GUILD, "applicant-b"),
        ScopeMismatch,
    );
    probe.submission.guild_id = "guild-b";
    blocked(&probe, &first, ScopeMismatch);
    probe.submission.guild_id = GUILD;
    probe.submission.form_id = "form-b";
    blocked(&probe, &first, ScopeMismatch);
    probe.submission.form_id = "form-a";
    probe.submission.submission_id = "submission-b";
    blocked(&probe, &first, ScopeMismatch);
    probe.submission.submission_id = "submission-a";
    probe.channel = Some(ReviewChannelCheck {
        guild_id: "guild-b",
        ..PRIVATE
    });
    blocked(&probe, &first, ScopeMismatch);
    probe.channel = Some(ReviewChannelCheck {
        channel_id: "private-b",
        ..PRIVATE
    });
    blocked(&probe, &first, ScopeMismatch);
    // Even a matching private channel check cannot redirect the original intake.
    probe.form.review_channel_id = Some("private-b");
    blocked(&probe, &first, ScopeMismatch);
    probe.form.review_channel_id = Some("private-a");
    assert!(probe.ledger.borrow().is_empty());

    probe.channel = Some(PRIVATE);
    assert!(matches!(
        probe.send(&active, &first),
        (Dispatched, Some(Ok(())))
    ));
    let replay = interaction(18, GUILD, "applicant-a");
    assert_ne!(first.dedupe_key, replay.dedupe_key);
    // Assert exact blocks so duplicate suppression cannot mask an unsafe preflight.
    probe.channel = None;
    blocked(&probe, &replay, MissingChannelCheck);
    probe.channel = Some(ReviewChannelCheck {
        private_confirmed: false,
        ..PRIVATE
    });
    blocked(&probe, &replay, PrivacyRequired);
    probe.channel = Some(ReviewChannelCheck {
        postable_confirmed: false,
        ..PRIVATE
    });
    blocked(&probe, &replay, PostingRequired);
    probe.channel = Some(PRIVATE);
    assert!(matches!(
        probe.send(&active, &replay),
        (Ignored, Some(Ok(())))
    ));

    let ledger = probe.ledger.borrow();
    assert_eq!(ledger.len(), 1);
    assert!(ledger[0].interaction_key() == "interaction:ix-a");
    assert_eq!(ledger[0].guild_id(), GUILD);
    assert_eq!(ledger[0].form_id(), "form-a");
    assert_eq!(ledger[0].submission_id(), "submission-a");
    assert_eq!(ledger[0].review_channel_id(), "private-a");
}
