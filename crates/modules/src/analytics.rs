//! Offline message activity for one caller-bounded observation batch.

use std::collections::HashSet;

/// Borrow only these fields from an already routed MESSAGE_CREATE.
#[derive(Clone, Copy)]
pub struct MessageCreate<'a> {
    pub guild_id: &'a str,
    pub message_id: &'a str,
}

/// The trusted caller confirms GUILD_MESSAGES and uninterrupted coverage
/// for this batch and guild, even when the feed produced no messages.
#[derive(Clone, Copy)]
pub enum Coverage<'a> {
    Complete { guild_id: &'a str },
    Partial,
    Missing,
    IntentDisabled,
}

fn concrete(id: &str) -> bool {
    id != "*" && crate::valid_key_segment(id)
}

/// Count exact message IDs after the caller checks access and bounds the batch.
/// Incomplete evidence or a single invalid row makes the count unavailable.
/// The temporary set borrows IDs only for this call. Overlapping batches
/// cannot be added together safely.
pub fn count_message_creates(
    trusted_guild_id: &str,
    coverage: Coverage<'_>,
    rows: &[MessageCreate<'_>],
) -> Option<usize> {
    let Coverage::Complete { guild_id } = coverage else {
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

    const COMPLETE: Coverage<'static> = Coverage::Complete { guild_id: "a" };
    const FIRST: MessageCreate<'static> = MessageCreate {
        guild_id: "a",
        message_id: "m",
    };

    #[test]
    fn duplicates_collapse_only_within_one_batch() {
        let second = MessageCreate {
            message_id: "M",
            ..FIRST
        };
        let rows = [FIRST, second, FIRST, second];
        assert_eq!(count_message_creates("a", COMPLETE, &rows), Some(2));
        assert_eq!(count_message_creates("a", COMPLETE, &[FIRST]), Some(1));
    }

    #[test]
    fn only_confirmed_empty_coverage_yields_zero() {
        assert_eq!(count_message_creates("a", COMPLETE, &[]), Some(0));
        assert_eq!(count_message_creates("b", COMPLETE, &[]), None);
        for coverage in [
            Coverage::Missing,
            Coverage::Partial,
            Coverage::IntentDisabled,
        ] {
            assert_eq!(count_message_creates("a", coverage, &[]), None);
            assert_eq!(count_message_creates("a", coverage, &[FIRST]), None);
        }
    }

    #[test]
    fn a_duplicate_id_cannot_hide_a_foreign_row() {
        let foreign = MessageCreate {
            guild_id: "b",
            ..FIRST
        };
        let other = Coverage::Complete { guild_id: "b" };
        assert_eq!(count_message_creates("b", other, &[foreign]), Some(1));
        assert_eq!(count_message_creates("a", other, &[FIRST]), None);
        for rows in [[FIRST, foreign], [foreign, FIRST]] {
            assert_eq!(count_message_creates("a", COMPLETE, &rows), None);
        }
    }

    #[test]
    fn malformed_keys_invalidate_the_whole_count() {
        for id in ["", "*", " a", "x:y", "x y", "a\0"] {
            let coverage = Coverage::Complete { guild_id: id };
            assert_eq!(count_message_creates(id, coverage, &[]), None);
            let invalid = MessageCreate {
                message_id: id,
                ..FIRST
            };
            assert_eq!(
                count_message_creates("a", COMPLETE, &[FIRST, invalid]),
                None
            );
        }
    }
}
