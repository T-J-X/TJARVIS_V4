//! Offline Utilities poll preview. This consumes aggregate selections only.
//! It never receives voter identities, question text, ballots or gateway events.

use std::collections::HashMap;
use std::time::SystemTime;

/// Independent reads must confirm the same poll message at the same
/// evaluation instant. A receipt time alone cannot establish freshness.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PollSnapshot<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    pub as_of: SystemTime,
}

/// Complete ordered answer keys from the poll definition, without labels.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PollAnswers<'a> {
    pub snapshot: PollSnapshot<'a>,
    pub answer_ids: &'a [&'a str],
}

/// One aggregate from a complete read. An explicit zero is meaningful.
#[derive(Clone, Copy)]
pub struct AnswerCount<'a> {
    pub snapshot: PollSnapshot<'a>,
    pub answer_id: &'a str,
    pub selections: u64,
}

/// Counts follow the definition's answer order. Multiple selections can
/// belong to one voter. The sum cannot establish unique participation.
pub struct PollTotals {
    pub selections: Vec<u64>,
    pub total_selections: u64,
    /// Positions tied for the highest positive count. No winner is declared.
    pub leader_indices: Vec<usize>,
}

pub struct PollPreview<'a> {
    poll: PollAnswers<'a>,
    totals: PollTotals,
}

impl PollPreview<'_> {
    /// Never attach positional results to another poll or reordered answers.
    pub fn totals_for(&self, poll: PollAnswers<'_>) -> Option<&PollTotals> {
        (self.poll == poll).then_some(&self.totals)
    }
}

fn concrete(key: &str) -> bool {
    key != "*" && crate::valid_key_segment(key)
}

/// Build a private view after the caller checks current module access and
/// permission to see this exact poll's results. Supply a trusted target,
/// independently resolved answer order and a bounded, complete count batch.
/// Pass no rows on uncertainty. Re-evaluate from scratch on every retry.
/// A preview cannot authorize publication or infer an outcome from a partial
/// snapshot. No vote ingestion, interaction registration or writes occur.
pub fn preview_poll<'a>(
    trusted: PollSnapshot<'_>,
    poll: PollAnswers<'a>,
    rows: &[AnswerCount<'_>],
) -> Option<PollPreview<'a>> {
    if poll.snapshot != trusted
        || ![trusted.guild_id, trusted.channel_id, trusted.message_id]
            .into_iter()
            .all(concrete)
        || poll.answer_ids.is_empty()
        || rows.len() != poll.answer_ids.len()
    {
        return None;
    }

    let mut counts = HashMap::new();
    let mut total_selections = 0u64;
    let mut highest = 0u64;
    for row in rows {
        if row.snapshot != trusted || counts.insert(row.answer_id, row.selections).is_some() {
            return None;
        }
        total_selections = total_selections.checked_add(row.selections)?;
        highest = highest.max(row.selections);
    }

    let mut selections = Vec::with_capacity(rows.len());
    let mut leader_indices = Vec::new();
    for (index, &id) in poll.answer_ids.iter().enumerate() {
        if !concrete(id) {
            return None;
        }
        // Equal lengths and one removal per answer reject missing, repeated
        // and unknown keys without silently treating omissions as zero.
        let count = counts.remove(id)?;
        selections.push(count);
        if count == highest && count > 0 {
            leader_indices.push(index);
        }
    }
    Some(PollPreview {
        poll,
        totals: PollTotals {
            selections,
            total_selections,
            leader_indices,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const TARGET: PollSnapshot<'static> = PollSnapshot {
        guild_id: "guild-A",
        channel_id: "channel-A",
        message_id: "message-A",
        as_of: UNIX_EPOCH,
    };
    const POLL: PollAnswers<'static> = PollAnswers {
        snapshot: TARGET,
        answer_ids: &["blue", "green", "red"],
    };

    fn count(answer_id: &str, selections: u64) -> AnswerCount<'_> {
        AnswerCount {
            snapshot: TARGET,
            answer_id,
            selections,
        }
    }

    #[test]
    fn answer_order_and_positive_ties_survive_reordered_snapshots() {
        let mut rows = [count("green", 3), count("red", 9), count("blue", 9)];
        for _ in 0..rows.len() {
            let preview = preview_poll(TARGET, POLL, &rows).unwrap();
            let totals = preview.totals_for(POLL).unwrap();
            assert_eq!(totals.selections, [9, 3, 9]);
            assert_eq!(totals.total_selections, 21);
            assert_eq!(totals.leader_indices, [0, 2]);
            rows.rotate_left(1);
        }
    }

    #[test]
    fn all_zero_has_no_leader_and_a_new_read_replaces_prior_totals() {
        let mut rows = [count("blue", 0), count("green", 0), count("red", 0)];
        let first = preview_poll(TARGET, POLL, &rows).unwrap();
        let totals = first.totals_for(POLL).unwrap();
        assert_eq!(totals.total_selections, 0);
        assert!(totals.leader_indices.is_empty());

        let later = PollSnapshot {
            as_of: UNIX_EPOCH + Duration::from_secs(1),
            ..TARGET
        };
        let current = PollAnswers {
            snapshot: later,
            ..POLL
        };
        assert!(first.totals_for(current).is_none());
        assert!(preview_poll(later, current, &rows).is_none());
        for row in &mut rows {
            row.snapshot = later;
        }
        rows[1].selections = 4;
        let updated = preview_poll(later, current, &rows).unwrap();
        let totals = updated.totals_for(current).unwrap();
        assert_eq!(totals.selections, [0, 4, 0]);
        assert_eq!(totals.leader_indices, [1]);
    }

    #[test]
    fn unknown_duplicate_and_missing_answers_never_produce_a_partial_preview() {
        let rows = [count("blue", 0), count("green", 1), count("red", 2)];
        assert!(preview_poll(TARGET, POLL, &rows[1..]).is_none());
        assert!(preview_poll(TARGET, POLL, &[rows[0], rows[1], rows[2], rows[2]]).is_none());
        for invalid in [rows[0], count("blue", 1), count("Red", 2)] {
            for batch in [[rows[0], rows[1], invalid], [invalid, rows[1], rows[0]]] {
                assert!(preview_poll(TARGET, POLL, &batch).is_none());
            }
        }
        let duplicate = PollAnswers {
            answer_ids: &["blue", "red", "blue"],
            ..POLL
        };
        assert!(preview_poll(TARGET, duplicate, &rows).is_none());
        let empty = PollAnswers {
            answer_ids: &[],
            ..POLL
        };
        assert!(preview_poll(TARGET, empty, &[]).is_none());
    }

    #[test]
    fn mixed_scopes_stale_rows_and_relabeling_cannot_reuse_totals() {
        let rows = [count("blue", 1), count("green", 0), count("red", 2)];
        let preview = preview_poll(TARGET, POLL, &rows).unwrap();
        let reversed = PollAnswers {
            answer_ids: &["red", "green", "blue"],
            ..POLL
        };
        assert!(preview.totals_for(reversed).is_none());
        for snapshot in [
            PollSnapshot {
                guild_id: "guild-a",
                ..TARGET
            },
            PollSnapshot {
                channel_id: "channel-B",
                ..TARGET
            },
            PollSnapshot {
                message_id: "message-B",
                ..TARGET
            },
            PollSnapshot {
                as_of: UNIX_EPOCH + Duration::from_nanos(1),
                ..TARGET
            },
        ] {
            let other = PollAnswers { snapshot, ..POLL };
            assert!(preview.totals_for(other).is_none());
            assert!(preview_poll(TARGET, other, &rows).is_none());
            let foreign = rows.map(|row| AnswerCount { snapshot, ..row });
            assert!(preview_poll(snapshot, other, &foreign).is_some());
            assert!(preview_poll(TARGET, other, &foreign).is_none());
            for (i, row) in foreign.into_iter().enumerate() {
                let mut mixed = rows;
                mixed[i] = row;
                assert!(preview_poll(TARGET, POLL, &mixed).is_none());
            }
        }
    }

    #[test]
    fn invalid_identifiers_fail_even_when_the_evidence_agrees() {
        let rows = [count("blue", 0), count("green", 1), count("red", 2)];
        for invalid in ["", "*", " padded", "a:b", "a\0b", "a\u{a0}b"] {
            for snapshot in [
                PollSnapshot {
                    guild_id: invalid,
                    ..TARGET
                },
                PollSnapshot {
                    channel_id: invalid,
                    ..TARGET
                },
                PollSnapshot {
                    message_id: invalid,
                    ..TARGET
                },
            ] {
                let poll = PollAnswers { snapshot, ..POLL };
                let batch = rows.map(|row| AnswerCount { snapshot, ..row });
                assert!(preview_poll(snapshot, poll, &batch).is_none());
            }
            let poll = PollAnswers {
                answer_ids: &["blue", "green", invalid],
                ..POLL
            };
            let batch = [rows[0], rows[1], count(invalid, 0)];
            assert!(preview_poll(TARGET, poll, &batch).is_none());
        }
    }

    #[test]
    fn selection_totals_never_wrap_or_saturate() {
        let mut rows = [
            count("blue", u64::MAX - 1),
            count("green", 1),
            count("red", 0),
        ];
        let preview = preview_poll(TARGET, POLL, &rows).unwrap();
        assert_eq!(preview.totals_for(POLL).unwrap().total_selections, u64::MAX);
        rows[2].selections = 1;
        assert!(preview_poll(TARGET, POLL, &rows).is_none());
    }
}
