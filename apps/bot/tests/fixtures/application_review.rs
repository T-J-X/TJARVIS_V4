//! Synthetic intake only. The fixture assumes an authenticated interaction and a
//! resolved submission binding. No answers, notes, signed components or sends.
use std::{
    cell::RefCell,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_modules::applications::{
    preflight_review, ApplicationForm, ApplicationSubmission, InitialReviewCheck, ReviewBlock,
    ReviewChannelCheck, ReviewDestination, SubmissionInteraction,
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
    now: SystemTime,
    current: InitialReviewCheck<'static>,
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

        // Combine independent platform observations with prior outcomes of
        // this mock dispatcher. Neither check can clear an existing claim.
        let mut ledger = self.ledger.borrow_mut();
        let mut check = self.current;
        for recorded in ledger.iter() {
            check.interaction_unclaimed &= recorded.interaction_key() != check.interaction_key;
            check.initial_post_unclaimed &= recorded.guild_id() != check.guild_id
                || recorded.submission_id() != check.submission_id;
        }
        if !destination.initial_review_unclaimed(self.now, &[check]) {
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
    interaction_with_id(sequence, guild, actor, "ix-a")
}

fn interaction_with_id(sequence: u64, guild: &str, actor: &str, id: &str) -> Event {
    let raw = json!({
        "op": 0, "t": "INTERACTION_CREATE", "s": sequence,
        "d": {"id": id, "guild_id": guild, "channel_id": "public-intake",
              "member": {"user": {"id": actor}}}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

fn pending() -> Probe {
    Probe {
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
        now: UNIX_EPOCH,
        current: InitialReviewCheck {
            guild_id: GUILD,
            submission_id: "submission-a",
            interaction_key: "interaction:ix-a",
            as_of: UNIX_EPOCH,
            interaction_unclaimed: true,
            initial_post_unclaimed: true,
        },
        checked: Cell::new(None),
        ledger: RefCell::default(),
    }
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
    let mut probe = pending();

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

#[test]
fn an_interaction_claim_survives_a_change_of_submission() {
    use DispatchResult::{Dispatched, Ignored};

    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let mut probe = pending();
    let other = ApplicationSubmission {
        submission_id: "submission-b",
        ..probe.submission
    };
    let previous = preflight_review(
        GUILD,
        SubmissionInteraction {
            guild_id: GUILD,
            form_id: other.form_id,
            submission_id: other.submission_id,
            applicant_user_id: other.applicant_user_id,
            interaction_id: "ix-a",
            expected_review_channel_id: PRIVATE.channel_id,
        },
        probe.form,
        other,
        probe.channel,
    )
    .unwrap();
    probe.ledger.borrow_mut().push(previous);
    let replay = interaction(19, GUILD, "applicant-a");
    assert!(matches!(
        probe.send(&active, &replay),
        (Ignored, Some(Ok(())))
    ));
    assert_eq!(probe.ledger.borrow().len(), 1);

    // The current submission remains unclaimed under an unrelated interaction.
    probe.current.interaction_key = "interaction:ix-b";
    let fresh = interaction_with_id(20, GUILD, "applicant-a", "ix-b");
    assert!(matches!(
        probe.send(&active, &fresh),
        (Dispatched, Some(Ok(())))
    ));
    assert_eq!(probe.ledger.borrow().len(), 2);
}

#[test]
fn a_new_interaction_cannot_create_two_initial_posts_for_one_submission() {
    use DispatchResult::{Dispatched, Ignored};

    let active = plan(rows(GUILD, 1, "live", &["active"]));
    let event = |seq, id| interaction_with_id(seq, GUILD, "applicant-a", id);
    let mut probe = pending();

    // A global interaction claim alone blocks even an unposted submission.
    probe.current.interaction_unclaimed = false;
    assert!(matches!(
        probe.send(&active, &event(20, "ix-a")),
        (Ignored, Some(Ok(())))
    ));

    // Both claims are clear for this intake, but the observation must be current.
    let first = event(21, "ix-b");
    probe.current.interaction_key = "interaction:ix-b";
    probe.current.interaction_unclaimed = true;
    probe.now = UNIX_EPOCH + Duration::from_secs(1);
    assert!(matches!(
        probe.send(&active, &first),
        (Ignored, Some(Ok(())))
    ));
    assert!(probe.ledger.borrow().is_empty());
    probe.current.as_of = probe.now;
    probe.current.interaction_key = "interaction:unrelated";
    assert!(matches!(
        probe.send(&active, &first),
        (Ignored, Some(Ok(())))
    ));
    probe.current.interaction_key = "interaction:ix-b";
    assert!(matches!(
        probe.send(&active, &first),
        (Dispatched, Some(Ok(())))
    ));

    // The next interaction is unclaimed, but this submission already has a first post.
    let next = event(22, "ix-c");
    assert_ne!(first.dedupe_key, next.dedupe_key);
    probe.current.interaction_key = "interaction:ix-c";
    assert!(matches!(
        probe.send(&active, &next),
        (Ignored, Some(Ok(())))
    ));
    let ledger = probe.ledger.borrow();
    assert_eq!(ledger.len(), 1);
    assert!(ledger[0].interaction_key() == "interaction:ix-b");

    // An independent unposted submission fixture accepts the very same intake.
    let mut clear = pending();
    clear.now = probe.now;
    clear.current = probe.current;
    assert!(matches!(
        clear.send(&active, &next),
        (Dispatched, Some(Ok(())))
    ));
    assert!(clear.ledger.borrow()[0].interaction_key() == "interaction:ix-c");
}
