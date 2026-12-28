//! Offline role diagnostics for a quiz and completion checks for one branch.
//! Only opaque references and decisions cross this boundary. No answer text,
//! scoring rules, retake policy or role assignment belongs here.

use std::collections::{HashMap, HashSet};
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
        && below_bot(access.target_position, access.bot_position) == Some(true)
        && replay.answer == answer
        && replay.as_of == now
        && replay.unclaimed
}

/// One independently selected questionnaire at the trusted evaluation instant.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct QuizRevision<'a> {
    pub guild_id: &'a str,
    pub quiz_id: &'a str,
    pub quiz_version: u64,
    pub as_of: SystemTime,
}

/// One configured role reference. Multiple branches may use the same role.
#[derive(Clone, Copy)]
pub struct QuizRoleTarget<'a> {
    pub quiz: QuizRevision<'a>,
    pub role_id: &'a str,
}

/// Current role metadata without names. The platform excludes managed roles
/// from manual assignment independently of hierarchy and bot permissions.
#[derive(Clone, Copy)]
pub struct SyncedQuizRole<'a> {
    pub guild_id: &'a str,
    pub role_id: &'a str,
    pub position: Option<u32>,
    pub manually_assignable: bool,
}

/// One current guild read with the bot's resolved role capability and highest
/// position. Preserve duplicate rows so an ambiguous read cannot appear healthy.
#[derive(Clone, Copy)]
pub struct QuizRoleSync<'a> {
    pub guild_id: &'a str,
    pub as_of: SystemTime,
    pub current_and_complete: bool,
    pub can_manage_roles: bool,
    pub bot_position: Option<u32>,
    pub roles: &'a [SyncedQuizRole<'a>],
}

/// Private setup counts only. Each distinct role contributes at most once
/// per issue. An unassignable role can also have a hierarchy problem.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct QuizRoleSummary {
    pub references: usize,
    pub distinct_roles: usize,
    pub ready: usize,
    pub missing: usize,
    pub unassignable: usize,
    pub hierarchy_unknown: usize,
    pub hierarchy_failed: usize,
    pub can_manage_roles: bool,
}

fn below_bot(target: Option<u32>, bot: Option<u32>) -> Option<bool> {
    Some(target? < bot?)
}

/// After verifying access to this quiz, supply every configured role reference
/// from one revision. Pass an empty slice on an incomplete configuration read.
/// Return no summary without a reliable comparison. Only a complete guild
/// snapshot can establish that a configured role is missing.
///
/// Refresh after configuration or Discord changes. No participant information
/// is needed. These counts cannot authorize completion, publishing or delivery.
#[must_use]
pub fn summarize_quiz_roles(
    trusted: QuizRevision<'_>,
    targets: &[QuizRoleTarget<'_>],
    sync: Option<QuizRoleSync<'_>>,
) -> Option<QuizRoleSummary> {
    let sync = sync?;
    if !sync.current_and_complete
        || sync.guild_id != trusted.guild_id
        || sync.as_of != trusted.as_of
        || trusted.quiz_version == 0
        || !crate::valid_key_segment(trusted.guild_id)
        || !crate::valid_key_segment(trusted.quiz_id)
        || targets.is_empty()
    {
        return None;
    }
    let mut distinct = HashSet::new();
    for target in targets {
        if target.quiz != trusted || !crate::valid_key_segment(target.role_id) {
            return None;
        }
        distinct.insert(target.role_id);
    }
    let mut roles = HashMap::new();
    for role in sync.roles {
        if role.guild_id != trusted.guild_id
            || !crate::valid_key_segment(role.role_id)
            || roles.insert(role.role_id, role).is_some()
        {
            return None;
        }
    }

    let mut summary = QuizRoleSummary {
        references: targets.len(),
        distinct_roles: distinct.len(),
        can_manage_roles: sync.can_manage_roles,
        ..QuizRoleSummary::default()
    };
    for id in distinct {
        let Some(role) = roles.get(id) else {
            summary.missing += 1;
            continue;
        };
        // Discord's default role has the same ID as the guild.
        let assignable = role.manually_assignable && id != trusted.guild_id;
        if !assignable {
            summary.unassignable += 1;
        }
        match below_bot(role.position, sync.bot_position) {
            None => summary.hierarchy_unknown += 1,
            Some(false) => summary.hierarchy_failed += 1,
            Some(true) if assignable && sync.can_manage_roles => summary.ready += 1,
            Some(true) => {}
        }
    }
    Some(summary)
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

    const QUIZ: QuizRevision<'static> = QuizRevision {
        guild_id: ANSWER.guild_id,
        quiz_id: ANSWER.quiz_id,
        quiz_version: ANSWER.quiz_version,
        as_of: UNIX_EPOCH,
    };

    fn target(role_id: &str) -> QuizRoleTarget<'_> {
        QuizRoleTarget {
            quiz: QUIZ,
            role_id,
        }
    }

    fn role(role_id: &str, position: Option<u32>) -> SyncedQuizRole<'_> {
        SyncedQuizRole {
            guild_id: QUIZ.guild_id,
            role_id,
            position,
            manually_assignable: true,
        }
    }

    fn sync<'a>(roles: &'a [SyncedQuizRole<'a>]) -> QuizRoleSync<'a> {
        QuizRoleSync {
            guild_id: QUIZ.guild_id,
            as_of: QUIZ.as_of,
            current_and_complete: true,
            can_manage_roles: true,
            bot_position: Some(5),
            roles,
        }
    }

    #[test]
    fn repeated_branches_count_once_per_role_and_independent_issue() {
        let targets = ["A", "A", "B", "C", "D", "gone", "gone", QUIZ.guild_id].map(target);
        let mut roles = [
            role("A", Some(4)),
            role("B", Some(5)),
            role("C", Some(6)),
            role("D", None),
            role(QUIZ.guild_id, Some(0)),
            role("unused", Some(7)),
        ];
        roles[2].manually_assignable = false;
        let expected = QuizRoleSummary {
            references: 8,
            distinct_roles: 6,
            ready: 1,
            missing: 1,
            unassignable: 2,
            hierarchy_unknown: 1,
            hierarchy_failed: 2,
            can_manage_roles: true,
        };
        for _ in 0..roles.len() {
            assert_eq!(
                summarize_quiz_roles(QUIZ, &targets, Some(sync(&roles))).unwrap(),
                expected
            );
            roles.rotate_left(1);
        }
    }

    #[test]
    fn role_changes_affect_setup_and_completion_without_granting_a_participant_access() {
        let targets = [target(ANSWER.target_role_id)];
        for (can_manage, position, bot) in [
            (true, Some(4), Some(5)),
            (false, Some(4), Some(5)),
            (true, Some(5), Some(5)),
            (true, Some(4), None),
            (true, None, Some(5)),
        ] {
            let rows = [role(ANSWER.target_role_id, position)];
            let mut snapshot = sync(&rows);
            snapshot.can_manage_roles = can_manage;
            snapshot.bot_position = bot;
            let report = summarize_quiz_roles(QUIZ, &targets, Some(snapshot)).unwrap();
            let mut checks = Checks::fresh(ANSWER);
            checks.access.can_manage_role = can_manage;
            checks.access.target_position = position;
            checks.access.bot_position = bot;
            assert_eq!(report.can_manage_roles, can_manage);
            assert_eq!(report.ready, usize::from(checks.allows(ANSWER)));
            checks.access.participant_authorized = false;
            assert!(!checks.allows(ANSWER));
        }
    }

    #[test]
    fn missing_roles_require_a_complete_unambiguous_guild_snapshot() {
        fn read(snapshot: Option<QuizRoleSync<'_>>) -> Option<QuizRoleSummary> {
            summarize_quiz_roles(QUIZ, &[target("A")], snapshot)
        }
        assert_eq!(read(Some(sync(&[]))).unwrap().missing, 1);
        assert!(read(None).is_none());
        let row = role("A", Some(4));
        let foreign = SyncedQuizRole {
            guild_id: "guild-B",
            ..row
        };
        for rows in [
            [row, row],
            [row, role("A", Some(7))],
            [row, foreign],
            [row, role("*", None)],
        ] {
            assert!(read(Some(sync(&rows))).is_none());
        }
        let snapshot = sync(&[]);
        assert!(read(Some(QuizRoleSync {
            current_and_complete: false,
            ..snapshot
        }))
        .is_none());
        assert!(read(Some(QuizRoleSync {
            guild_id: "guild-B",
            ..snapshot
        }))
        .is_none());
        assert!(read(Some(QuizRoleSync {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..snapshot
        }))
        .is_none());
    }

    #[test]
    fn one_stale_or_foreign_branch_invalidates_the_summary() {
        let first = target("A");
        for revision in [
            QuizRevision {
                guild_id: "guild-B",
                ..QUIZ
            },
            QuizRevision {
                quiz_id: "other",
                ..QUIZ
            },
            QuizRevision {
                quiz_version: 1,
                ..QUIZ
            },
            QuizRevision {
                as_of: UNIX_EPOCH + Duration::from_secs(1),
                ..QUIZ
            },
        ] {
            let other = QuizRoleTarget {
                quiz: revision,
                ..first
            };
            assert!(summarize_quiz_roles(QUIZ, &[first, other], Some(sync(&[]))).is_none());
        }
        assert!(summarize_quiz_roles(QUIZ, &[], Some(sync(&[]))).is_none());
        assert!(summarize_quiz_roles(QUIZ, &[target("*")], Some(sync(&[]))).is_none());
    }
}
