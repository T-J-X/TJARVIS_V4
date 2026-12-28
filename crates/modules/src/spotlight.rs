//! Offline selection for one private digest preview or retry. No content,
//! names, mentions, links or rendering callbacks enter this boundary.

use std::collections::HashMap;
use std::time::SystemTime;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    Preview,
    Retry,
}

/// The caller establishes the exact audience and purpose independently.
/// `as_of` is the trusted instant for which each check confirms validity.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Evaluation<'a> {
    pub guild_id: &'a str,
    pub audience_id: &'a str,
    /// Supply a distinct opaque ID for each local evaluation, even for two
    /// retries at the same instant. This only associates checks with an
    /// attempt. It provides no consent, authorization or replay protection.
    pub attempt_id: &'a str,
    pub purpose: Purpose,
    pub as_of: SystemTime,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ScopedId<'a> {
    pub guild_id: &'a str,
    pub id: &'a str,
}

/// Opaque metadata for one immutable item and its single verified subject.
/// Omit items whose subjects or provenance cannot be established.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Highlight<'a> {
    pub item: ScopedId<'a>,
    pub source: ScopedId<'a>,
    pub subject: ScopedId<'a>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Check {
    SubjectConsent,
    SourceVisibility,
    AudienceVisibility,
}

/// Supply independent trusted decisions for this exact evaluation. The
/// platform resolves consent scope and visibility. An absent opt-out alone
/// cannot establish consent. Omit uncertain decisions or mark them denied.
#[derive(Clone, Copy)]
pub struct Evidence<'a> {
    pub highlight: Highlight<'a>,
    pub evaluation: Evaluation<'a>,
    pub check: Check,
    pub allowed: bool,
}

#[derive(Clone, Copy)]
pub struct Candidate<'a> {
    pub highlight: Highlight<'a>,
    pub evidence: &'a [Evidence<'a>],
}

fn concrete(id: &str) -> bool {
    id != "*" && crate::valid_key_segment(id)
}

impl Candidate<'_> {
    fn permitted(&self, at: Evaluation<'_>) -> bool {
        let Highlight {
            item,
            source,
            subject,
        } = self.highlight;
        if ![item, source, subject]
            .iter()
            .all(|key| key.guild_id == at.guild_id && concrete(key.id))
        {
            return false;
        }

        let required = [
            Check::SubjectConsent,
            Check::SourceVisibility,
            Check::AudienceVisibility,
        ];
        // Exact cardinality plus coverage of each distinct check rejects
        // duplicates, even identical positives or a denial after an allow.
        self.evidence.len() == required.len()
            && required.iter().all(|check| {
                self.evidence.iter().any(|row| {
                    row.check == *check
                        && row.allowed
                        && row.highlight == self.highlight
                        && row.evaluation == at
                })
            })
    }
}

/// After platform authorization, supply a bounded metadata batch and fresh
/// checks for every attempt. Duplicate item IDs within this guild make all
/// copies ambiguous. Return only original positions, in input order, for
/// private use with this exact batch. Never persist, log or reuse a selection.
/// It confers no authority to publish or deliver.
pub fn eligible_indices(at: Evaluation<'_>, candidates: &[Candidate<'_>]) -> Vec<usize> {
    if !concrete(at.guild_id) || !concrete(at.audience_id) || !concrete(at.attempt_id) {
        return Vec::new();
    }

    let mut counts = HashMap::new();
    for candidate in candidates {
        let item = candidate.highlight.item;
        if item.guild_id == at.guild_id {
            *counts.entry(item.id).or_insert(0usize) += 1;
        }
    }

    candidates
        .iter()
        .enumerate()
        .filter(|(_, candidate)| {
            let item = candidate.highlight.item;
            item.guild_id == at.guild_id
                && counts.get(item.id) == Some(&1)
                && candidate.permitted(at)
        })
        .map(|(index, _)| index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const PREVIEW: Evaluation<'static> = Evaluation {
        guild_id: "guild-A",
        audience_id: "audience-1",
        attempt_id: "preview-1",
        purpose: Purpose::Preview,
        as_of: UNIX_EPOCH,
    };

    fn local(id: &'static str) -> ScopedId<'static> {
        ScopedId {
            guild_id: PREVIEW.guild_id,
            id,
        }
    }

    fn highlight(id: &'static str) -> Highlight<'static> {
        Highlight {
            item: local(id),
            source: local("source-1"),
            subject: local("member-1"),
        }
    }

    fn checks<'a>(highlight: Highlight<'a>, evaluation: Evaluation<'a>) -> [Evidence<'a>; 3] {
        [
            Check::SubjectConsent,
            Check::SourceVisibility,
            Check::AudienceVisibility,
        ]
        .map(|check| Evidence {
            highlight,
            evaluation,
            check,
            allowed: true,
        })
    }

    fn candidate<'a>(highlight: Highlight<'a>, evidence: &'a [Evidence<'a>]) -> Candidate<'a> {
        Candidate {
            highlight,
            evidence,
        }
    }

    #[test]
    fn mixed_preview_excludes_revoked_restricted_and_foreign_items() {
        let first = highlight("first");
        let opted_out = Highlight {
            subject: local("member-2"),
            ..highlight("second")
        };
        let restricted = Highlight {
            source: local("private"),
            ..highlight("third")
        };
        let foreign = ScopedId {
            guild_id: "guild-B",
            id: "first",
        };
        let other = Highlight {
            item: foreign,
            source: foreign,
            subject: foreign,
        };
        let last = highlight("last");
        let a = checks(first, PREVIEW);
        let mut b = checks(opted_out, PREVIEW);
        b[0].allowed = false;
        let mut c = checks(restricted, PREVIEW);
        c[1].allowed = false;
        let d = checks(other, PREVIEW);
        let e = checks(last, PREVIEW);
        let rows = [
            candidate(first, &a),
            candidate(opted_out, &b),
            candidate(restricted, &c),
            candidate(other, &d),
            candidate(last, &e),
        ];
        assert_eq!(eligible_indices(PREVIEW, &rows), [0, 4]);
    }

    #[test]
    fn retry_requires_fresh_checks_even_at_the_same_instant() {
        let item = highlight("one");
        let preview = checks(item, PREVIEW);
        let retry = Evaluation {
            attempt_id: "retry-1",
            purpose: Purpose::Retry,
            ..PREVIEW
        };
        assert!(eligible_indices(retry, &[candidate(item, &preview)]).is_empty());
        let valid = checks(item, retry);
        assert_eq!(eligible_indices(retry, &[candidate(item, &valid)]), [0]);
        let later = Evaluation {
            attempt_id: "retry-2",
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..retry
        };
        for i in 0..3 {
            let mut current = checks(item, later);
            current[i] = valid[i];
            assert!(eligible_indices(later, &[candidate(item, &current)]).is_empty());
            let mut revoked = checks(item, later);
            revoked[i].allowed = false;
            assert!(eligible_indices(later, &[candidate(item, &revoked)]).is_empty());
        }
    }

    #[test]
    fn simultaneous_attempts_cannot_share_even_one_decision() {
        let item = highlight("one");
        for purpose in [Purpose::Preview, Purpose::Retry] {
            let first = Evaluation {
                purpose,
                attempt_id: "attempt-A",
                ..PREVIEW
            };
            let second = Evaluation {
                attempt_id: "attempt-a",
                ..first
            };
            let old = checks(item, first);
            let current = checks(item, second);
            assert_eq!(eligible_indices(second, &[candidate(item, &current)]), [0]);
            assert!(eligible_indices(second, &[candidate(item, &old)]).is_empty());
            for (index, prior) in old.into_iter().enumerate() {
                let mut mixed = current;
                mixed[index] = prior;
                assert!(eligible_indices(second, &[candidate(item, &mixed)]).is_empty());
            }
        }
    }

    #[test]
    fn no_missing_duplicate_or_conflicting_decisions() {
        let item = highlight("one");
        let mut valid = checks(item, PREVIEW);
        valid.reverse();
        assert_eq!(eligible_indices(PREVIEW, &[candidate(item, &valid)]), [0]);
        for i in 0..3 {
            let mut rows = valid.to_vec();
            rows.remove(i);
            assert!(eligible_indices(PREVIEW, &[candidate(item, &rows)]).is_empty());
            rows.push(valid[(i + 1) % 3]);
            assert!(eligible_indices(PREVIEW, &[candidate(item, &rows)]).is_empty());
            rows.push(valid[i]);
            assert!(eligible_indices(PREVIEW, &[candidate(item, &rows)]).is_empty());
            rows[2].allowed = false;
            rows.reverse();
            assert!(eligible_indices(PREVIEW, &[candidate(item, &rows)]).is_empty());
        }
    }

    #[test]
    fn each_decision_binds_every_identifier_and_the_evaluation() {
        let item = highlight("one");
        for i in 0..3 {
            for key in [
                highlight("One"),
                Highlight {
                    subject: local("member-2"),
                    ..item
                },
                Highlight {
                    source: local("source-2"),
                    ..item
                },
            ] {
                let mut rows = checks(item, PREVIEW);
                rows[i].highlight = key;
                assert!(eligible_indices(PREVIEW, &[candidate(item, &rows)]).is_empty());
            }
            for at in [
                Evaluation {
                    guild_id: "guild-a",
                    ..PREVIEW
                },
                Evaluation {
                    audience_id: "Audience-1",
                    ..PREVIEW
                },
                Evaluation {
                    as_of: UNIX_EPOCH + Duration::from_secs(1),
                    ..PREVIEW
                },
                Evaluation {
                    purpose: Purpose::Retry,
                    ..PREVIEW
                },
            ] {
                let mut rows = checks(item, PREVIEW);
                rows[i].evaluation = at;
                assert!(eligible_indices(PREVIEW, &[candidate(item, &rows)]).is_empty());
            }
        }
    }

    #[test]
    fn matching_evidence_cannot_rescue_foreign_or_ambiguous_identity() {
        let item = highlight("one");
        let mut other = item;
        other.subject.guild_id = "guild-B";
        let mut restricted = item;
        restricted.source.guild_id = "guild-B";
        for invalid in [other, restricted] {
            let rows = checks(invalid, PREVIEW);
            assert!(eligible_indices(PREVIEW, &[candidate(invalid, &rows)]).is_empty());
        }
        let valid = checks(item, PREVIEW);
        let first = candidate(item, &valid);
        for second in [first, candidate(other, &[])] {
            assert!(eligible_indices(PREVIEW, &[first, second]).is_empty());
            assert!(eligible_indices(PREVIEW, &[second, first]).is_empty());
        }
    }

    #[test]
    fn malformed_ids_do_not_select_even_when_all_checks_agree() {
        let item = highlight("one");
        for bad in ["", "*", " padded", "a:b", "a\0", "a\u{a0}b"] {
            let mut bad_guild = item;
            bad_guild.item.guild_id = bad;
            bad_guild.source.guild_id = bad;
            bad_guild.subject.guild_id = bad;
            for (key, at) in [
                (highlight(bad), PREVIEW),
                (
                    Highlight {
                        subject: local(bad),
                        ..item
                    },
                    PREVIEW,
                ),
                (
                    Highlight {
                        source: local(bad),
                        ..item
                    },
                    PREVIEW,
                ),
                (
                    bad_guild,
                    Evaluation {
                        guild_id: bad,
                        ..PREVIEW
                    },
                ),
                (
                    item,
                    Evaluation {
                        audience_id: bad,
                        ..PREVIEW
                    },
                ),
                (
                    item,
                    Evaluation {
                        attempt_id: bad,
                        ..PREVIEW
                    },
                ),
            ] {
                let rows = checks(key, at);
                assert!(eligible_indices(at, &[candidate(key, &rows)]).is_empty());
            }
        }
    }
}
