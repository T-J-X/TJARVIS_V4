//! Offline check for one anonymous inbox abuse report. Neither the inputs nor
//! the result contain message content or submitter identity. Disclosure remains
//! unavailable. Architecture 04 and 13 require separate high permission,
//! confirmation and an audit record. Retention remains unresolved.

use std::time::SystemTime;

/// Opaque references supplied by the caller. A report belongs to one
/// submission in one guild. Never encode user identities in these references.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ReportTarget<'a> {
    pub guild_id: &'a str,
    pub submission_id: &'a str,
    pub report_id: &'a str,
}

/// Independent platform decision for this reviewer and this exact report.
/// Ordinary module view access alone cannot establish review eligibility.
#[derive(Clone, Copy)]
pub struct ReviewEligibility<'a> {
    pub target: ReportTarget<'a>,
    pub reviewer_user_id: &'a str,
    pub report_review_authorized: bool,
    pub as_of: SystemTime,
}

/// Minimal report linkage confirmed by the private source at evaluation time.
#[derive(Clone, Copy)]
pub struct ReportMetadata<'a> {
    pub target: ReportTarget<'a>,
    pub as_of: SystemTime,
}

/// Private indication for this evaluation only. Never log, publish or reuse
/// it as authority. It retains only the original target and evaluation instant.
pub struct ReportMatch<'a> {
    target: ReportTarget<'a>,
    as_of: SystemTime,
}

impl ReportMatch<'_> {
    /// Supply the current trusted evaluation instant independently. On retry,
    /// call `review_report` again with fresh eligibility and report metadata.
    pub fn matches(&self, target: ReportTarget<'_>, as_of: SystemTime) -> bool {
        self.as_of == as_of && self.target == target
    }
}

/// The platform checks module availability and entitlement, authenticates the
/// reviewer and resolves review eligibility afresh, independently of request
/// claims. Both sources must confirm validity at the same trusted instant,
/// not merely supply creation timestamps. Supply empty slices for unknown or
/// incomplete results. Pass all candidates without picking a preferred row.
///
/// Resolve private metadata only after verifying eligibility. A failed check
/// and an absent report both return nothing.
pub fn review_report<'a, 'b>(
    trusted_guild_id: &str,
    authenticated_reviewer_id: &str,
    target: ReportTarget<'a>,
    eligibility: &[ReviewEligibility<'_>],
    as_of: SystemTime,
    lookup: impl FnOnce(ReportTarget<'a>) -> &'b [ReportMetadata<'b>],
) -> Option<ReportMatch<'a>> {
    let [decision] = eligibility else {
        return None;
    };
    if !decision.report_review_authorized
        || decision.as_of != as_of
        || decision.reviewer_user_id != authenticated_reviewer_id
        || decision.target != target
        || target.guild_id != trusted_guild_id
        || ![
            trusted_guild_id,
            authenticated_reviewer_id,
            target.submission_id,
            target.report_id,
        ]
        .into_iter()
        .all(|id| id != "*" && crate::valid_key_segment(id))
    {
        return None;
    }

    let [report] = lookup(target) else {
        return None;
    };
    if report.target != target || report.as_of != as_of {
        return None;
    }
    Some(ReportMatch { target, as_of })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const TARGET: ReportTarget<'static> = ReportTarget {
        guild_id: "Guild-A",
        submission_id: "Submission-01",
        report_id: "Report-01",
    };
    const REVIEW: ReviewEligibility<'static> = ReviewEligibility {
        target: TARGET,
        reviewer_user_id: "Reviewer-01",
        report_review_authorized: true,
        as_of: UNIX_EPOCH,
    };
    const REPORT: ReportMetadata<'static> = ReportMetadata {
        target: TARGET,
        as_of: UNIX_EPOCH,
    };

    fn other_targets(value: &str) -> [ReportTarget<'_>; 3] {
        [
            ReportTarget {
                guild_id: value,
                ..TARGET
            },
            ReportTarget {
                submission_id: value,
                ..TARGET
            },
            ReportTarget {
                report_id: value,
                ..TARGET
            },
        ]
    }

    fn no_lookup(
        guild: &str,
        reviewer: &str,
        target: ReportTarget<'_>,
        decisions: &[ReviewEligibility<'_>],
    ) {
        let result = review_report(guild, reviewer, target, decisions, UNIX_EPOCH, |_| {
            panic!("unauthorized private lookup")
        });
        assert!(result.is_none());
    }

    fn check(rows: &[ReportMetadata<'_>]) -> Option<ReportMatch<'static>> {
        review_report(
            TARGET.guild_id,
            REVIEW.reviewer_user_id,
            TARGET,
            &[REVIEW],
            UNIX_EPOCH,
            |key| {
                assert!(key == TARGET);
                rows
            },
        )
    }

    #[test]
    fn a_match_is_bound_to_one_guild_submission_and_report() {
        let matched = check(&[REPORT]).unwrap();
        assert!(matched.matches(TARGET, UNIX_EPOCH));
        for target in other_targets("Other") {
            assert!(!matched.matches(target, UNIX_EPOCH));
            assert!(check(&[ReportMetadata { target, ..REPORT }]).is_none());
        }
    }

    #[test]
    fn a_retry_needs_a_fresh_match_even_for_the_same_target() {
        let first = check(&[REPORT]).unwrap();
        let retry = UNIX_EPOCH + Duration::from_micros(1);
        assert!(!first.matches(TARGET, retry));

        let decision = ReviewEligibility {
            as_of: retry,
            ..REVIEW
        };
        let rows = [ReportMetadata {
            as_of: retry,
            ..REPORT
        }];
        let current = review_report(
            TARGET.guild_id,
            REVIEW.reviewer_user_id,
            TARGET,
            &[decision],
            retry,
            |_| &rows,
        )
        .unwrap();
        assert!(current.matches(TARGET, retry));
        assert!(!current.matches(TARGET, UNIX_EPOCH));
    }

    #[test]
    fn view_only_missing_or_ambiguous_decisions_never_read_reports() {
        let view_only = ReviewEligibility {
            report_review_authorized: false,
            ..REVIEW
        };
        for decisions in [
            &[][..],
            &[view_only],
            &[REVIEW, REVIEW],
            &[REVIEW, view_only],
            &[view_only, REVIEW],
        ] {
            no_lookup(TARGET.guild_id, REVIEW.reviewer_user_id, TARGET, decisions);
        }
    }

    #[test]
    fn a_decision_cannot_move_to_another_reviewer_guild_or_report() {
        let reviewer = REVIEW.reviewer_user_id;
        no_lookup(TARGET.guild_id, "reviewer-01", TARGET, &[REVIEW]);
        no_lookup("Guild-B", reviewer, TARGET, &[REVIEW]);
        for target in other_targets("Other") {
            no_lookup(target.guild_id, reviewer, target, &[REVIEW]);
        }
    }

    #[test]
    fn matching_malformed_references_still_fail_before_lookup() {
        for invalid in ["", "*", " id", "id ", "a:b", "a\0b", "a\u{a0}b"] {
            let decision = ReviewEligibility {
                reviewer_user_id: invalid,
                ..REVIEW
            };
            no_lookup(TARGET.guild_id, invalid, TARGET, &[decision]);
            for target in other_targets(invalid) {
                let decision = ReviewEligibility { target, ..REVIEW };
                no_lookup(
                    target.guild_id,
                    REVIEW.reviewer_user_id,
                    target,
                    &[decision],
                );
            }
        }
    }

    #[test]
    fn both_sources_must_confirm_the_same_evaluation_instant() {
        let tick = Duration::from_secs(1);
        for as_of in [UNIX_EPOCH - tick, UNIX_EPOCH + tick] {
            let decision = ReviewEligibility { as_of, ..REVIEW };
            no_lookup(
                TARGET.guild_id,
                REVIEW.reviewer_user_id,
                TARGET,
                &[decision],
            );
            assert!(check(&[ReportMetadata { as_of, ..REPORT }]).is_none());
        }
    }

    #[test]
    fn missing_duplicate_or_mixed_private_rows_give_no_indication() {
        let foreign = ReportMetadata {
            target: other_targets("Guild-B")[0],
            ..REPORT
        };
        assert!(check(&[]).is_none());
        assert!(check(&[REPORT, REPORT]).is_none());
        assert!(check(&[REPORT, foreign]).is_none());
        assert!(check(&[foreign, REPORT]).is_none());
    }
}
