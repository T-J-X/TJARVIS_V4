//! Synthetic final-answer preflight only. The fixture assumes authentication,
//! signed-component validation and branch resolution outside the callback.
//! No answer text, persisted progress, interaction claim or role assignment.
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::{
    dispatch_compiled, frame, json, plan, rows, Capability, Cell, CompiledRuntimeConfig,
    DispatchContext, DispatchResult, Dispatcher, Event, RawGatewayEvent,
};
use tjarvis_modules::quiz::{
    eligible_for_completion, AnswerVerdict, FinalAnswer, InteractionCheck, QuizAccess, QuizProgress,
};

const MODULE: &str = "role-quiz-and-onboarding-questionnaire";
const FINAL: FinalAnswer<'static> = FinalAnswer {
    guild_id: "a",
    quiz_id: "quiz",
    quiz_version: 2,
    attempt_id: "attempt",
    question_id: "final",
    subject_user_id: "subject",
    interaction_id: "interaction",
    target_role_id: "configured-role",
};

fn interaction(answer: FinalAnswer<'_>, sequence: u64) -> Event {
    let raw = json!({
        "op":0, "t":"INTERACTION_CREATE", "s":sequence,
        "d":{"guild_id":answer.guild_id,"id":answer.interaction_id,
             "member":{"user":{"id":answer.subject_user_id}}}
    });
    Event::from_raw(RawGatewayEvent::from_json_str(&raw.to_string()).unwrap()).unwrap()
}

struct Probe {
    answer: FinalAnswer<'static>,
    now: SystemTime,
    verdict: AnswerVerdict<'static>,
    progress: QuizProgress<'static>,
    access: QuizAccess<'static>,
    claimed: Option<&'static str>,
    observed: Cell<Option<bool>>,
}

impl Dispatcher for Probe {
    fn module_id(&self) -> &'static str {
        MODULE
    }

    fn required_capabilities(&self) -> &[Capability] {
        &[Capability::DiscordRolesManage]
    }

    fn dispatch(&self, event: &Event, context: &DispatchContext) -> DispatchResult {
        let answer = self.answer;
        if event.event_type.as_str() != "INTERACTION_CREATE"
            || event.payload["id"].as_str() != Some(answer.interaction_id)
            || event.payload["member"]["user"]["id"].as_str() != Some(answer.subject_user_id)
        {
            return DispatchResult::Ignored;
        }
        // The fixture supplies one previous global interaction claim, if any.
        let replay = InteractionCheck {
            answer,
            as_of: self.now,
            unclaimed: self.claimed != Some(answer.interaction_id),
        };
        let eligible = eligible_for_completion(
            context.guild_id.as_deref().unwrap(),
            answer,
            self.now,
            Some(self.verdict),
            Some(self.progress),
            Some(self.access),
            Some(replay),
        );
        assert!(self.observed.replace(Some(eligible)).is_none());
        DispatchResult::Dispatched
    }
}

impl Probe {
    fn fresh(answer: FinalAnswer<'static>, as_of: SystemTime) -> Self {
        Self {
            answer,
            now: as_of,
            verdict: AnswerVerdict {
                answer,
                as_of,
                accepted: true,
            },
            progress: QuizProgress {
                answer,
                as_of,
                final_question_pending: true,
            },
            access: QuizAccess {
                answer,
                as_of,
                module_authorized: true,
                participant_authorized: true,
                can_manage_role: true,
                role_assignable: true,
                target_position: Some(3),
                bot_position: Some(4),
            },
            claimed: None,
            observed: Cell::new(None),
        }
    }

    fn run(
        &self,
        config: &CompiledRuntimeConfig,
        event: &Event,
        capability: Capability,
    ) -> (DispatchResult, Option<bool>) {
        let context = DispatchContext {
            guild_id: Some(config.guild_id.clone()),
            shard_id: event.source_shard,
            event_sequence: event.sequence,
            capabilities: vec![capability],
        };
        let result = dispatch_compiled(config, self, event, &context);
        (result, self.observed.take())
    }

    #[track_caller]
    fn check(&self, config: &CompiledRuntimeConfig, event: &Event, expected: bool) {
        let (result, observation) = self.run(config, event, Capability::DiscordRolesManage);
        assert!(matches!(result, DispatchResult::Dispatched));
        assert_eq!(observation, Some(expected));
    }
}

#[test]
fn approval_needs_a_matching_participant_current_progress_and_safe_role() {
    use Capability::DiscordRolesManage;
    use DispatchResult::{BlockedByCapability, Error, Ignored};
    let a = plan(rows("a", 1, "live", &["active"]));
    let b = plan(rows("b", 1, "live", &["active"]));
    let event = interaction(FINAL, 17);
    let now = UNIX_EPOCH + Duration::from_secs(1);
    let mut probe = Probe::fresh(FINAL, now);
    let named = Capability::Custom(DiscordRolesManage.as_str().into());
    assert!(matches!(
        probe.run(&a, &event, named),
        (BlockedByCapability, None)
    ));
    assert!(matches!(
        probe.run(&b, &event, DiscordRolesManage),
        (Error(_), None)
    ));
    for denied in [
        plan(rows("a", 2, "live", &[])),
        plan(rows("a", 3, "live", &["expired"])),
        plan(rows("a", 4, "disabled", &["active"])),
    ] {
        assert!(matches!(
            probe.run(&denied, &event, DiscordRolesManage),
            (Ignored, None)
        ));
    }
    for wire in ["GUILD_MEMBER_ADD", "MESSAGE_REACTION_ADD"] {
        let other = frame(wire, event.payload.clone());
        assert!(matches!(
            probe.run(&a, &other, DiscordRolesManage),
            (Ignored, None)
        ));
    }
    let swapped = FinalAnswer {
        subject_user_id: "other",
        ..FINAL
    };
    assert!(matches!(
        probe.run(&a, &interaction(swapped, 18), DiscordRolesManage),
        (Ignored, None)
    ));
    probe.progress.answer = swapped;
    probe.check(&a, &event, false);
    probe.progress.answer = FINAL;
    probe.progress.as_of = UNIX_EPOCH;
    probe.check(&a, &event, false);
    probe.progress.as_of = now;
    probe.verdict.accepted = false;
    probe.check(&a, &event, false);
    probe.verdict.accepted = true;
    probe.access.participant_authorized = false;
    probe.check(&a, &event, false);
    probe.access.participant_authorized = true;
    probe.access.can_manage_role = false;
    probe.check(&a, &event, false);
    probe.access.can_manage_role = true;
    for position in [None, Some(4), Some(5)] {
        probe.access.target_position = position;
        probe.check(&a, &event, false);
    }
    probe.access.target_position = Some(3);
    probe.check(&a, &event, true);
    let foreign = FinalAnswer {
        guild_id: "b",
        ..FINAL
    };
    Probe::fresh(foreign, now).check(&a, &event, false);
    Probe::fresh(foreign, now).check(&b, &interaction(foreign, 17), true);
}

#[test]
fn a_new_sequence_or_subject_cannot_reopen_a_claimed_interaction() {
    let a = plan(rows("a", 1, "live", &["active"]));
    let first = interaction(FINAL, 17);
    let replay = interaction(FINAL, 18);
    assert_ne!(first.dedupe_key, replay.dedupe_key);
    Probe::fresh(FINAL, UNIX_EPOCH).check(&a, &first, true);
    let later = UNIX_EPOCH + Duration::from_secs(1);
    // A synthetic external claim is now known. Keep progress pending to
    // isolate the replay check from the independent progress check.
    let claimed = Some(FINAL.interaction_id);
    let mut retry = Probe::fresh(FINAL, later);
    retry.claimed = claimed;
    retry.check(&a, &replay, false);
    let swapped = FinalAnswer {
        subject_user_id: "other",
        ..FINAL
    };
    let mut different = Probe::fresh(swapped, later);
    different.claimed = claimed;
    different.check(&a, &interaction(swapped, 19), false);
    let b = plan(rows("b", 1, "live", &["active"]));
    let elsewhere = FinalAnswer {
        guild_id: "b",
        ..FINAL
    };
    let mut foreign = Probe::fresh(elsewhere, later);
    foreign.claimed = claimed;
    foreign.check(&b, &interaction(elsewhere, 19), false);
    let next = FinalAnswer {
        interaction_id: "new-click",
        ..FINAL
    };
    let mut closed = Probe::fresh(next, later);
    closed.claimed = claimed;
    closed.progress.final_question_pending = false;
    closed.check(&a, &interaction(next, 20), false);
}
