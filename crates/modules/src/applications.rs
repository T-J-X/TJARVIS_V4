//! Offline metadata checks for application drafts and initial private review.
//! The caller keeps applicant answers and reviewer notes outside both checks.

pub mod draft;

use std::{fmt, time::SystemTime};

/// Trusted intake context for one authenticated Discord interaction. Resolve the
/// applicant and submission binding independently of any form answers. Pin the
/// original review destination at intake, never from the interaction's channel
/// or by rereading the current form on retry.
#[derive(Clone, Copy)]
pub struct SubmissionInteraction<'a> {
    pub guild_id: &'a str,
    pub form_id: &'a str,
    pub submission_id: &'a str,
    pub applicant_user_id: &'a str,
    pub interaction_id: &'a str,
    pub expected_review_channel_id: &'a str,
}

/// Current guild-scoped form metadata.
#[derive(Clone, Copy)]
pub struct ApplicationForm<'a> {
    pub guild_id: &'a str,
    pub form_id: &'a str,
    pub status: &'a str,
    pub review_channel_id: Option<&'a str>,
}

/// Current guild-scoped submission metadata.
#[derive(Clone, Copy)]
pub struct ApplicationSubmission<'a> {
    pub guild_id: &'a str,
    pub form_id: &'a str,
    pub submission_id: &'a str,
    pub applicant_user_id: &'a str,
    pub status: &'a str,
}

/// The platform must independently establish review privacy and the bot's
/// ability to post in this exact channel. Unknown facts cannot count as true.
#[derive(Clone, Copy)]
pub struct ReviewChannelCheck<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub private_confirmed: bool,
    pub postable_confirmed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewBlock {
    InvalidIdentifier,
    ScopeMismatch,
    FormNotLive,
    SubmissionNotPending,
    MissingReviewChannel,
    MissingChannelCheck,
    PrivacyRequired,
    PostingRequired,
}

/// Current platform evidence for the initial post only. Resolve the global
/// interaction key independently of the first post for this guild and
/// submission. A new interaction or a changed channel cannot reset the latter.
/// A prior claim, delivery or uncertain outcome cannot establish clearance.
#[derive(Clone, Copy)]
pub struct InitialReviewCheck<'a> {
    pub guild_id: &'a str,
    pub submission_id: &'a str,
    pub interaction_key: &'a str,
    pub as_of: SystemTime,
    pub interaction_unclaimed: bool,
    pub initial_post_unclaimed: bool,
}

/// The checked destination and a global duplicate-check key. No key has been
/// reserved and the result confers no authority to disclose a submission.
#[derive(PartialEq, Eq)]
pub struct ReviewDestination<'a> {
    guild_id: &'a str,
    form_id: &'a str,
    submission_id: &'a str,
    review_channel_id: &'a str,
    interaction_key: String,
}

impl ReviewDestination<'_> {
    pub fn guild_id(&self) -> &str {
        self.guild_id
    }

    pub fn form_id(&self) -> &str {
        self.form_id
    }

    pub fn submission_id(&self) -> &str {
        self.submission_id
    }

    pub fn review_channel_id(&self) -> &str {
        self.review_channel_id
    }

    /// Contract 25 uses the Discord interaction ID across all guilds and
    /// modules. Keep the raw key out of logs.
    pub fn interaction_key(&self) -> &str {
        &self.interaction_key
    }

    /// Check both duplicate boundaries after a fresh destination preflight.
    /// Supply every matching check at the trusted evaluation instant, or an
    /// empty slice for incomplete evidence. This reserves nothing. The platform
    /// must revalidate and guard both claims atomically before delivery.
    #[must_use]
    pub fn initial_review_unclaimed(
        &self,
        as_of: SystemTime,
        checks: &[InitialReviewCheck<'_>],
    ) -> bool {
        let [check] = checks else {
            return false;
        };
        check.as_of == as_of
            && check.guild_id == self.guild_id
            && check.submission_id == self.submission_id
            && check.interaction_key == self.interaction_key()
            && check.interaction_unclaimed
            && check.initial_post_unclaimed
    }
}

impl fmt::Debug for ReviewDestination<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReviewDestination([redacted])")
    }
}

/// Check one live form and its pending submission against the original intake.
///
/// The caller authenticates the interaction and its source, establishes the
/// trusted guild, checks access and entitlements, and supplies current records.
/// Pass `None` for a stale, incomplete or missing channel check. Revalidate
/// before delivery. The platform still owns durable duplicate suppression,
/// rate limits and private delivery. This function cannot authorize reviewers.
pub fn preflight_review<'a>(
    trusted_guild_id: &str,
    interaction: SubmissionInteraction<'_>,
    form: ApplicationForm<'a>,
    submission: ApplicationSubmission<'a>,
    current_channel: Option<ReviewChannelCheck<'_>>,
) -> Result<ReviewDestination<'a>, ReviewBlock> {
    // Every other identifier must exactly match one of these concrete IDs.
    if ![
        trusted_guild_id,
        interaction.form_id,
        interaction.submission_id,
        interaction.applicant_user_id,
        interaction.interaction_id,
        interaction.expected_review_channel_id,
    ]
    .into_iter()
    .all(|id| id != "*" && crate::valid_key_segment(id))
    {
        return Err(ReviewBlock::InvalidIdentifier);
    }
    if interaction.guild_id != trusted_guild_id
        || form.guild_id != trusted_guild_id
        || submission.guild_id != trusted_guild_id
        || form.form_id != interaction.form_id
        || submission.form_id != interaction.form_id
        || submission.submission_id != interaction.submission_id
        || submission.applicant_user_id != interaction.applicant_user_id
    {
        return Err(ReviewBlock::ScopeMismatch);
    }
    if form.status != "live" {
        return Err(ReviewBlock::FormNotLive);
    }
    if submission.status != "pending" {
        return Err(ReviewBlock::SubmissionNotPending);
    }

    let review_channel_id = form
        .review_channel_id
        .ok_or(ReviewBlock::MissingReviewChannel)?;
    if review_channel_id != interaction.expected_review_channel_id {
        return Err(ReviewBlock::ScopeMismatch);
    }
    let check = current_channel.ok_or(ReviewBlock::MissingChannelCheck)?;
    if check.guild_id != trusted_guild_id || check.channel_id != review_channel_id {
        return Err(ReviewBlock::ScopeMismatch);
    }
    if !check.private_confirmed {
        return Err(ReviewBlock::PrivacyRequired);
    }
    if !check.postable_confirmed {
        return Err(ReviewBlock::PostingRequired);
    }
    Ok(ReviewDestination {
        guild_id: form.guild_id,
        form_id: form.form_id,
        submission_id: submission.submission_id,
        review_channel_id,
        interaction_key: format!("interaction:{}", interaction.interaction_id),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Copy)]
    struct Fixture {
        guild: &'static str,
        interaction: SubmissionInteraction<'static>,
        form: ApplicationForm<'static>,
        submission: ApplicationSubmission<'static>,
        channel: ReviewChannelCheck<'static>,
    }

    impl Fixture {
        fn check(self) -> Result<ReviewDestination<'static>, ReviewBlock> {
            preflight_review(
                self.guild,
                self.interaction,
                self.form,
                self.submission,
                Some(self.channel),
            )
        }
    }

    const VALID: Fixture = Fixture {
        guild: "Guild-A",
        interaction: SubmissionInteraction {
            guild_id: "Guild-A",
            form_id: "Form-B",
            submission_id: "Submission-C",
            applicant_user_id: "Applicant-D",
            interaction_id: "00042",
            expected_review_channel_id: "Private-E",
        },
        form: ApplicationForm {
            guild_id: "Guild-A",
            form_id: "Form-B",
            status: "live",
            review_channel_id: Some("Private-E"),
        },
        submission: ApplicationSubmission {
            guild_id: "Guild-A",
            form_id: "Form-B",
            submission_id: "Submission-C",
            applicant_user_id: "Applicant-D",
            status: "pending",
        },
        channel: ReviewChannelCheck {
            guild_id: "Guild-A",
            channel_id: "Private-E",
            private_confirmed: true,
            postable_confirmed: true,
        },
    };

    #[test]
    fn replay_preserves_the_exact_destination_and_global_key() {
        let destination = VALID.check().unwrap();
        assert_eq!(destination.guild_id(), "Guild-A");
        assert_eq!(destination.form_id(), "Form-B");
        assert_eq!(destination.submission_id(), "Submission-C");
        assert_eq!(destination.review_channel_id(), "Private-E");
        assert_eq!(destination.interaction_key(), "interaction:00042");
        assert_eq!(VALID.check().unwrap(), destination);

        let mut next = VALID;
        next.interaction.interaction_id = "42";
        assert_eq!(next.check().unwrap().interaction_key(), "interaction:42");
    }

    const CLEAR: InitialReviewCheck<'static> = InitialReviewCheck {
        guild_id: VALID.guild,
        submission_id: VALID.submission.submission_id,
        interaction_key: "interaction:00042",
        as_of: SystemTime::UNIX_EPOCH,
        interaction_unclaimed: true,
        initial_post_unclaimed: true,
    };

    #[test]
    fn a_new_interaction_cannot_reopen_the_initial_post() {
        let original = VALID.check().unwrap();
        assert!(original.initial_review_unclaimed(CLEAR.as_of, &[CLEAR]));
        let claimed = InitialReviewCheck {
            interaction_unclaimed: false,
            ..CLEAR
        };
        assert!(!original.initial_review_unclaimed(CLEAR.as_of, &[claimed]));

        let mut next = VALID;
        next.interaction.interaction_id = "42";
        let destination = next.check().unwrap();
        let fresh = InitialReviewCheck {
            interaction_key: "interaction:42",
            ..CLEAR
        };
        assert!(!destination.initial_review_unclaimed(CLEAR.as_of, &[CLEAR]));
        assert!(destination.initial_review_unclaimed(CLEAR.as_of, &[fresh]));
        let posted = InitialReviewCheck {
            initial_post_unclaimed: false,
            ..fresh
        };
        assert!(!destination.initial_review_unclaimed(CLEAR.as_of, &[posted]));
    }

    #[test]
    fn replay_evidence_must_be_unique_current_and_scoped() {
        use std::time::Duration;

        let destination = VALID.check().unwrap();
        let clear = |checks: &[InitialReviewCheck<'_>]| {
            destination.initial_review_unclaimed(CLEAR.as_of, checks)
        };
        assert!(!clear(&[]));
        assert!(!clear(&[CLEAR, CLEAR]));
        let denied = InitialReviewCheck {
            initial_post_unclaimed: false,
            ..CLEAR
        };
        assert!(!clear(&[denied, CLEAR]));
        assert!(!clear(&[CLEAR, denied]));
        assert!(!clear(&[InitialReviewCheck {
            guild_id: "Guild-a",
            ..CLEAR
        }]));
        assert!(!clear(&[InitialReviewCheck {
            submission_id: "Submission-c",
            ..CLEAR
        }]));
        let later = CLEAR.as_of + Duration::from_secs(1);
        assert!(!destination.initial_review_unclaimed(later, &[CLEAR]));
        assert!(!clear(&[InitialReviewCheck {
            as_of: later,
            ..CLEAR
        }]));
    }

    #[test]
    fn every_source_must_agree_with_the_trusted_guild_and_intake() {
        fn mismatched(change: impl FnOnce(&mut Fixture)) {
            let mut case = VALID;
            change(&mut case);
            assert_eq!(case.check(), Err(ReviewBlock::ScopeMismatch));
        }

        mismatched(|case| case.guild = "Guild-a");
        mismatched(|case| case.interaction.guild_id = "Guild-a");
        mismatched(|case| case.form.guild_id = "Guild-a");
        mismatched(|case| case.submission.guild_id = "Guild-a");
        mismatched(|case| case.channel.guild_id = "Guild-a");
        mismatched(|case| case.interaction.form_id = "Form-b");
        mismatched(|case| case.form.form_id = "Form-b");
        mismatched(|case| case.submission.form_id = "Form-b");
        mismatched(|case| case.submission.submission_id = "Submission-c");
        mismatched(|case| case.submission.applicant_user_id = "Applicant-d");
    }

    #[test]
    fn only_exact_live_and_pending_states_are_eligible() {
        for status in ["draft", "archived", "LIVE", "live ", "", "unknown"] {
            let mut case = VALID;
            case.form.status = status;
            assert_eq!(case.check(), Err(ReviewBlock::FormNotLive));
        }
        for status in [
            "under_review",
            "accepted",
            "denied",
            "waitlisted",
            "more_info_requested",
            "withdrawn",
            "Pending",
            "pending ",
            "",
            "unknown",
        ] {
            let mut case = VALID;
            case.submission.status = status;
            assert_eq!(case.check(), Err(ReviewBlock::SubmissionNotPending));
        }
    }

    #[test]
    fn a_new_private_channel_cannot_redirect_an_existing_submission() {
        let mut case = VALID;
        case.form.review_channel_id = None;
        assert_eq!(case.check(), Err(ReviewBlock::MissingReviewChannel));
        case.form.review_channel_id = Some("Private-F");
        assert_eq!(case.check(), Err(ReviewBlock::ScopeMismatch));
        case.channel.channel_id = "Private-F";
        assert_eq!(case.check(), Err(ReviewBlock::ScopeMismatch));
        case.form = VALID.form;
        assert_eq!(case.check(), Err(ReviewBlock::ScopeMismatch));
    }

    #[test]
    fn current_privacy_and_posting_checks_are_independent() {
        assert_eq!(
            preflight_review(
                VALID.guild,
                VALID.interaction,
                VALID.form,
                VALID.submission,
                None
            ),
            Err(ReviewBlock::MissingChannelCheck)
        );
        let mut case = VALID;
        case.channel.private_confirmed = false;
        assert_eq!(case.check(), Err(ReviewBlock::PrivacyRequired));
        case.channel.postable_confirmed = false;
        assert!(case.check().is_err());
        case.channel.private_confirmed = true;
        assert_eq!(case.check(), Err(ReviewBlock::PostingRequired));
    }

    #[test]
    fn identifiers_must_be_concrete_even_when_all_sources_agree() {
        fn invalid(change: impl FnOnce(&mut Fixture)) {
            let mut case = VALID;
            change(&mut case);
            assert_eq!(case.check(), Err(ReviewBlock::InvalidIdentifier));
        }

        for bad in ["", "*", " id", "id ", "a:b", "a\0b", "a\u{a0}b"] {
            invalid(|case| case.interaction.interaction_id = bad);
            invalid(|case| {
                case.guild = bad;
                case.interaction.guild_id = bad;
                case.form.guild_id = bad;
                case.submission.guild_id = bad;
                case.channel.guild_id = bad;
            });
            invalid(|case| {
                case.interaction.form_id = bad;
                case.form.form_id = bad;
                case.submission.form_id = bad;
            });
            invalid(|case| {
                case.interaction.submission_id = bad;
                case.submission.submission_id = bad;
            });
            invalid(|case| {
                case.interaction.applicant_user_id = bad;
                case.submission.applicant_user_id = bad;
            });
            invalid(|case| {
                case.interaction.expected_review_channel_id = bad;
                case.form.review_channel_id = Some(bad);
                case.channel.channel_id = bad;
            });
        }
    }

    #[test]
    fn debug_does_not_include_identifiers_or_keys() {
        let destination = VALID.check().unwrap();
        assert_eq!(format!("{destination:?}"), "ReviewDestination([redacted])");
        assert_eq!(format!("{destination:#?}"), "ReviewDestination([redacted])");
    }
}
