//! Offline completion check for one role-bearing questionnaire branch.
//! Only opaque references and decisions cross this boundary. No answer text,
//! scoring rules, retake policy or role assignment belongs here.

use std::time::SystemTime;

/// Identity of a final interaction. Authenticate the participant and verify
/// the signed component before constructing this projection. Resolve the
/// target from the trusted quiz branch, never from a supplied role ID.
/// Keep the attempt and Discord interaction IDs fixed across delivery retries.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FinalAnswer<'a> {
    pub guild_id: &'a str,
    pub quiz_id: &'a str,
    /// Positive version of the active quiz. Zero represents missing evidence.
    pub quiz_version: u64,
    pub attempt_id: &'a str,
    pub question_id: &'a str,
    pub subject_user_id: &'a str,
    pub interaction_id: &'a str,
    pub target_role_id: &'a str,
}

/// Independent evaluation of this exact answer against the active branch.
#[derive(Clone, Copy)]
pub struct AnswerVerdict<'a> {
    pub answer: FinalAnswer<'a>,
    pub as_of: SystemTime,
    pub accepted: bool,
}

/// Compare this interaction with the participant's progress before applying
/// it. Only an open attempt awaiting this exact final question can qualify.
#[derive(Clone, Copy)]
pub struct QuizProgress<'a> {
    pub answer: FinalAnswer<'a>,
    pub as_of: SystemTime,
    pub final_question_pending: bool,
}

/// Resolve each fact independently for this guild, participant and target.
/// Only a unique, current, safe role eligible for manual assignment qualifies.
#[derive(Clone, Copy)]
pub struct QuizAccess<'a> {
    pub answer: FinalAnswer<'a>,
    pub as_of: SystemTime,
    /// Live module, current quiz version and explicit entitlement.
    pub module_authorized: bool,
    /// Authenticated member may complete this attempt.
    pub participant_authorized: bool,
    /// Platform-resolved `discord.roles.manage` capability for this bot.
    pub can_manage_role: bool,
    pub role_assignable: bool,
    pub target_position: Option<u32>,
    /// Position of the bot's highest role.
    pub bot_position: Option<u32>,
}

/// Check the global `interaction:<discord_interaction_id>` key from contract 25.
/// A prior claim or uncertain outcome cannot establish clearance. Neither the
/// gateway sequence nor a change of quiz or participant resets the key.
#[derive(Clone, Copy)]
pub struct InteractionCheck<'a> {
    pub answer: FinalAnswer<'a>,
    pub as_of: SystemTime,
    pub unclaimed: bool,
}

/// Supply a trusted guild and evaluation instant independently of the request.
/// Each source must attest to this attempt at that instant. Pass None for
/// missing, ambiguous or unverified evidence.
///
/// A positive result is repeatable. It neither records completion nor grants
/// a role. Before any write, the platform must revalidate current evidence
/// and atomically guard both the interaction claim and the progress change.
/// Role delivery requires a separate authorized, idempotent operation.
#[must_use]
pub fn eligible_for_completion(
    trusted_guild_id: &str,
    answer: FinalAnswer<'_>,
    now: SystemTime,
    verdict: Option<AnswerVerdict<'_>>,
    progress: Option<QuizProgress<'_>>,
    access: Option<QuizAccess<'_>>,
    replay: Option<InteractionCheck<'_>>,
) -> bool {
    let (Some(verdict), Some(progress), Some(access), Some(replay)) =
        (verdict, progress, access, replay)
    else {
        return false;
    };
    answer.guild_id == trusted_guild_id
        && answer.quiz_version != 0
        && answer.target_role_id != trusted_guild_id
        && [
            trusted_guild_id,
            answer.quiz_id,
            answer.attempt_id,
            answer.question_id,
            answer.subject_user_id,
            answer.interaction_id,
            answer.target_role_id,
        ]
        .into_iter()
        .all(|id| id != "*" && crate::valid_key_segment(id))
        && verdict.answer == answer
        && verdict.as_of == now
        && verdict.accepted
        && progress.answer == answer
        && progress.as_of == now
        && progress.final_question_pending
        && access.answer == answer
        && access.as_of == now
        && access.module_authorized
        && access.participant_authorized
        && access.can_manage_role
        && access.role_assignable
        && matches!(
            (access.target_position, access.bot_position),
            (Some(target), Some(bot)) if target < bot
        )
        && replay.answer == answer
        && replay.as_of == now
        && replay.unclaimed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const ANSWER: FinalAnswer<'static> = FinalAnswer {
        guild_id: "guild-A",
        quiz_id: "quiz-B",
        quiz_version: 2,
        attempt_id: "attempt-C",
        question_id: "question-D",
        subject_user_id: "member-E",
        interaction_id: "00042",
        target_role_id: "role-F",
    };

    #[derive(Clone, Copy)]
    struct Checks {
        verdict: AnswerVerdict<'static>,
        progress: QuizProgress<'static>,
        access: QuizAccess<'static>,
        replay: InteractionCheck<'static>,
    }

    impl Checks {
        fn fresh(answer: FinalAnswer<'static>) -> Self {
            Self {
                verdict: AnswerVerdict {
                    answer,
                    as_of: UNIX_EPOCH,
                    accepted: true,
                },
                progress: QuizProgress {
                    answer,
                    as_of: UNIX_EPOCH,
                    final_question_pending: true,
                },
                access: QuizAccess {
                    answer,
                    as_of: UNIX_EPOCH,
                    module_authorized: true,
                    participant_authorized: true,
                    can_manage_role: true,
                    role_assignable: true,
                    target_position: Some(4),
                    bot_position: Some(5),
                },
                replay: InteractionCheck {
                    answer,
                    as_of: UNIX_EPOCH,
                    unclaimed: true,
                },
            }
        }

        fn allows(self, answer: FinalAnswer<'_>) -> bool {
            eligible_for_completion(
                answer.guild_id,
                answer,
                UNIX_EPOCH,
                Some(self.verdict),
                Some(self.progress),
                Some(self.access),
                Some(self.replay),
            )
        }
    }

    fn denied(change: impl FnOnce(&mut Checks)) {
        let mut checks = Checks::fresh(ANSWER);
        change(&mut checks);
        assert!(!checks.allows(ANSWER));
    }

    #[test]
    fn an_unclaimed_interaction_and_pending_progress_are_independent() {
        let mut checks = Checks::fresh(ANSWER);
        assert!(checks.allows(ANSWER));
        assert!(checks.allows(ANSWER));

        // A redelivery keeps its interaction ID even if the sequence changes.
        checks.replay.unclaimed = false;
        assert!(!checks.allows(ANSWER));

        // A second click has a fresh ID but cannot complete a closed attempt.
        let second = FinalAnswer {
            interaction_id: "00043",
            ..ANSWER
        };
        let mut next = Checks::fresh(second);
        next.progress.final_question_pending = false;
        assert!(!next.allows(second));
    }

    #[test]
    fn every_independent_check_must_match_the_entire_interaction() {
        fn mismatched(change: impl FnOnce(&mut FinalAnswer<'static>)) {
            let mut other = ANSWER;
            change(&mut other);
            denied(|c| c.verdict.answer = other);
            denied(|c| c.progress.answer = other);
            denied(|c| c.access.answer = other);
            denied(|c| c.replay.answer = other);
        }

        mismatched(|a| a.guild_id = "guild-a");
        mismatched(|a| a.quiz_id = "quiz-b");
        mismatched(|a| a.quiz_version = 1);
        mismatched(|a| a.attempt_id = "attempt-c");
        mismatched(|a| a.question_id = "question-d");
        mismatched(|a| a.subject_user_id = "member-e");
        mismatched(|a| a.interaction_id = "42");
        mismatched(|a| a.target_role_id = "role-f");
    }

    #[test]
    fn matching_sources_cannot_override_missing_evidence_or_a_different_tenant() {
        let checks = Checks::fresh(ANSWER);
        let verdict = Some(checks.verdict);
        let progress = Some(checks.progress);
        let access = Some(checks.access);
        let replay = Some(checks.replay);
        let allows =
            |guild, v, p, a, r| eligible_for_completion(guild, ANSWER, UNIX_EPOCH, v, p, a, r);
        let guild = ANSWER.guild_id;
        assert!(!allows("guild-B", verdict, progress, access, replay));
        assert!(!allows(guild, None, progress, access, replay));
        assert!(!allows(guild, verdict, None, access, replay));
        assert!(!allows(guild, verdict, progress, None, replay));
        assert!(!allows(guild, verdict, progress, access, None));
    }

    #[test]
    fn no_stale_or_future_decision_can_substitute_for_current_checks() {
        let tick = Duration::from_secs(1);
        for instant in [UNIX_EPOCH - tick, UNIX_EPOCH + tick] {
            denied(|c| c.verdict.as_of = instant);
            denied(|c| c.progress.as_of = instant);
            denied(|c| c.access.as_of = instant);
            denied(|c| c.replay.as_of = instant);
        }
    }

    #[test]
    fn acceptance_access_and_role_safety_are_separate_requirements() {
        denied(|c| c.verdict.accepted = false);
        denied(|c| c.access.module_authorized = false);
        denied(|c| c.access.participant_authorized = false);
        denied(|c| c.access.can_manage_role = false);
        denied(|c| c.access.role_assignable = false);
        denied(|c| c.access.target_position = None);
        denied(|c| c.access.bot_position = None);
        denied(|c| c.access.target_position = Some(5));
        denied(|c| c.access.target_position = Some(6));
    }

    #[test]
    fn agreeing_on_invalid_references_cannot_make_them_eligible() {
        fn invalid(change: impl FnOnce(&mut FinalAnswer<'static>)) {
            let mut answer = ANSWER;
            change(&mut answer);
            assert!(!Checks::fresh(answer).allows(answer));
        }

        invalid(|a| a.quiz_version = 0);
        invalid(|a| a.target_role_id = a.guild_id);
        for bad in ["", "*", " padded", "a:b", "a\0b", "a\u{a0}b"] {
            invalid(|a| a.guild_id = bad);
            invalid(|a| a.quiz_id = bad);
            invalid(|a| a.attempt_id = bad);
            invalid(|a| a.question_id = bad);
            invalid(|a| a.subject_user_id = bad);
            invalid(|a| a.interaction_id = bad);
            invalid(|a| a.target_role_id = bad);
        }
    }
}
