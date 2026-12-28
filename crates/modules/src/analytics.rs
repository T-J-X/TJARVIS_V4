//! Offline message activity for one caller-bounded observation batch.

use std::collections::HashSet;

/// Borrow only these fields from an already routed MESSAGE_CREATE.
#[derive(Clone, Copy)]
pub struct MessageCreate<'a> {
    pub guild_id: &'a str,
    pub message_id: &'a str,
}

/// Only mark the attached batch complete when the trusted caller confirms
/// GUILD_MESSAGES and uninterrupted collection for this guild. The counter
/// cannot detect dropped events or a stale or falsely confirmed batch.
#[derive(Clone, Copy)]
pub enum Coverage<'a> {
    Complete {
        guild_id: &'a str,
        rows: &'a [MessageCreate<'a>],
    },
    Partial,
    Missing,
    IntentDisabled,
}

fn concrete(id: &str) -> bool {
    id != "*" && crate::valid_key_segment(id)
}

/// Count only the rows carried by the coverage evidence. The caller
/// checks access and bounds the batch before confirming coverage.
/// Incomplete evidence or a single invalid row makes the count unavailable.
/// The temporary set borrows IDs only for this call. Overlapping batches
/// cannot be added together safely.
pub fn count_message_creates(trusted_guild_id: &str, coverage: Coverage<'_>) -> Option<usize> {
    let Coverage::Complete { guild_id, rows } = coverage else {
        return None;
    };
    if guild_id != trusted_guild_id || !concrete(trusted_guild_id) {
        return None;
    }

    let mut seen = HashSet::new();
    for row in rows {
        if row.guild_id != trusted_guild_id || !concrete(row.message_id) {
            return None;
        }
        seen.insert(row.message_id);
    }
    Some(seen.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: MessageCreate<'static> = MessageCreate {
        guild_id: "a",
        message_id: "m",
    };

    fn complete_a<'a>(rows: &'a [MessageCreate<'a>]) -> Coverage<'a> {
        Coverage::Complete {
            guild_id: "a",
            rows,
        }
    }

    #[test]
    fn a_later_empty_selection_cannot_replace_the_confirmed_rows() {
        let mut selected: &[MessageCreate<'_>] = &[FIRST];
        let original = complete_a(selected);
        selected = &[];
        let empty = complete_a(selected);
        assert_eq!(count_message_creates("a", empty), Some(0));
        assert_eq!(count_message_creates("a", original), Some(1));
    }

    #[test]
    fn duplicates_collapse_only_within_one_batch() {
        let second = MessageCreate {
            message_id: "M",
            ..FIRST
        };
        let rows = [FIRST, second, FIRST, second];
        assert_eq!(count_message_creates("a", complete_a(&rows)), Some(2));
        assert_eq!(count_message_creates("a", complete_a(&[FIRST])), Some(1));
    }

    #[test]
    fn only_confirmed_empty_coverage_yields_zero() {
        assert_eq!(count_message_creates("a", complete_a(&[])), Some(0));
        assert_eq!(count_message_creates("b", complete_a(&[])), None);
        for coverage in [
            Coverage::Missing,
            Coverage::Partial,
            Coverage::IntentDisabled,
        ] {
            assert_eq!(count_message_creates("a", coverage), None);
        }
    }

    #[test]
    fn a_duplicate_id_cannot_hide_a_foreign_row() {
        let foreign = MessageCreate {
            guild_id: "b",
            ..FIRST
        };
        let other = Coverage::Complete {
            guild_id: "b",
            rows: &[foreign],
        };
        assert_eq!(count_message_creates("b", other), Some(1));
        assert_eq!(count_message_creates("a", other), None);
        for rows in [[FIRST, foreign], [foreign, FIRST]] {
            assert_eq!(count_message_creates("a", complete_a(&rows)), None);
        }
    }

    #[test]
    fn malformed_keys_invalidate_the_whole_count() {
        for id in ["", "*", " a", "x:y", "x y", "a\0"] {
            let coverage = Coverage::Complete {
                guild_id: id,
                rows: &[],
            };
            assert_eq!(count_message_creates(id, coverage), None);
            let invalid = MessageCreate {
                message_id: id,
                ..FIRST
            };
            assert_eq!(
                count_message_creates("a", complete_a(&[FIRST, invalid])),
                None
            );
        }
    }
}
