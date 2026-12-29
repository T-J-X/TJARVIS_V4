//! Private comparison of two UTC schedules in the existing calendar preview.

use super::recurrence::{preview_series, Occurrence, SeriesDraft};
use std::{fmt, time::SystemTime};

/// Independent platform observation for one schedule, including any
/// restrictions on viewing that draft. Never derive it from request claims.
#[derive(Clone, Copy)]
pub struct ScheduleAccess<'a> {
    pub guild_id: &'a str,
    pub viewer_user_id: &'a str,
    pub schedule_id: &'a str,
    pub as_of: SystemTime,
    pub view_authorized: bool,
}

/// One current schedule as read at `as_of`. Preserve the source's identity
/// and guild. A confirmed one-off can use `FREQ=DAILY;COUNT=1` for this
/// projection. Never substitute that rule for absent or unsupported data.
#[derive(Clone, Copy)]
pub struct ScheduleRow<'a> {
    pub schedule_id: &'a str,
    pub as_of: SystemTime,
    pub draft: SeriesDraft<'a>,
}

/// For this viewer and comparison only. No venue, signup, priority
/// or publication decision follows from the result.
#[derive(PartialEq, Eq)]
pub enum Comparison {
    /// At least one valid schedule has no starts in the preview window.
    NoVisiblePair,
    /// Both have visible starts and none of those intervals overlap.
    Disjoint,
    /// First intersecting pair, with the exclusive end of its intersection.
    Overlap {
        start_at: SystemTime,
        end_at: SystemTime,
    },
}

impl fmt::Debug for Comparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Comparison([redacted])")
    }
}

fn concrete(id: &str) -> bool {
    crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ','])
}

/// The platform verifies module access and supplies the authenticated
/// viewer, trusted clock and both current view decisions. Check both before
/// reading either schedule. Return all rows for each exact (guild, schedule)
/// lookup or an empty slice for any incomplete, cancelled or uncertain read.
/// Refresh both decisions and schedules on every attempt.
///
/// `None` withholds the entire comparison, including when a duration is
/// unknown. Only starts visible to [preview_series] participate. A start
/// before the lower bound stays outside even if its end crosses the bound.
pub fn preview_conflicts<'a>(
    trusted_guild_id: &str,
    viewer_user_id: &str,
    now: SystemTime,
    schedule_ids: [&str; 2],
    decisions: &[ScheduleAccess<'_>],
    mut lookup: impl FnMut(&str, &str) -> &'a [ScheduleRow<'a>],
) -> Option<Comparison> {
    let [first, second] = schedule_ids;
    if first == second
        || ![trusted_guild_id, viewer_user_id, first, second]
            .into_iter()
            .all(concrete)
        || decisions.len() != 2
        || !schedule_ids.into_iter().all(|id| {
            decisions.iter().any(|decision| {
                decision.schedule_id == id
                    && decision.guild_id == trusted_guild_id
                    && decision.viewer_user_id == viewer_user_id
                    && decision.as_of == now
                    && decision.view_authorized
            })
        })
    {
        return None;
    }

    let mut expand = |id: &str| {
        let [row] = lookup(trusted_guild_id, id) else {
            return None;
        };
        if row.schedule_id != id || row.as_of != now || row.draft.end_at.is_none() {
            return None;
        }
        preview_series(trusted_guild_id, row.draft, now)
    };
    let left = expand(first)?;
    let right = expand(second)?;
    compare(&left, &right)
}

fn compare(mut left: &[Occurrence], mut right: &[Occurrence]) -> Option<Comparison> {
    if left.is_empty() || right.is_empty() {
        return Some(Comparison::NoVisiblePair);
    }

    // Both lists are ordered by start. An interval ending at or before
    // the other start cannot intersect any later interval in that list.
    while let (Some((a, more_a)), Some((b, more_b))) = (left.split_first(), right.split_first()) {
        let (a_end, b_end) = (a.end_at?, b.end_at?);
        if a_end <= b.start_at {
            left = more_a;
        } else if b_end <= a.start_at {
            right = more_b;
        } else {
            return Some(Comparison::Overlap {
                start_at: a.start_at.max(b.start_at),
                end_at: a_end.min(b_end),
            });
        }
    }
    Some(Comparison::Disjoint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn short_series_agree_with_all_pairs_even_when_occurrences_span_several_starts() {
        let slots = |offset: u64, step: u64, length: u64| {
            (0..4_u64)
                .map(|index| {
                    let start_at = UNIX_EPOCH + Duration::from_secs(offset + index * step);
                    Occurrence {
                        start_at,
                        end_at: Some(start_at + Duration::from_secs(length)),
                    }
                })
                .collect::<Vec<_>>()
        };
        for offset in 0..=12_u64 {
            for length in 1..=6_u64 {
                let left = slots(0, 2, length);
                let right = slots(offset, 3, 2);
                let mut intersections = Vec::new();
                for a in &left {
                    for b in &right {
                        let start = a.start_at.max(b.start_at);
                        let end = a.end_at.unwrap().min(b.end_at.unwrap());
                        if start < end {
                            intersections.push((start, end));
                        }
                    }
                }
                let expected = match intersections.into_iter().min() {
                    Some((start_at, end_at)) => Comparison::Overlap { start_at, end_at },
                    None => Comparison::Disjoint,
                };
                assert_eq!(compare(&left, &right), Some(expected));
                assert_eq!(compare(&left, &right), compare(&right, &left));
            }
        }
    }
}
