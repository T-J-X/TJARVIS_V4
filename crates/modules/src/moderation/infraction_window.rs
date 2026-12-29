//! Private observations for one target and one supplied moderation window.
//! No reasons, content, sanctions, escalation rules or history changes.

use super::case_links::{review_case_links, CaseIdentity, CaseSnapshot, InfractionIdentity};
use std::{
    fmt,
    time::{Duration, SystemTime},
};

/// Trusted scope and evaluation instant, independent of the read.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct InfractionWindow<'a> {
    pub guild_id: &'a str,
    pub target_user_id: &'a str,
    pub window_minutes: i32,
    pub as_of: SystemTime,
}

/// Current window and module access supplied independently by the platform.
#[derive(Clone, Copy)]
pub struct ModerationGrant<'a> {
    pub guild_id: &'a str,
    pub module_id: &'a str,
    pub window_minutes: i32,
    pub as_of: SystemTime,
    pub enabled: bool,
    pub entitled: bool,
}

/// Separate permission to inspect this target's private infraction history.
#[derive(Clone, Copy)]
pub struct ReviewPermission<'a> {
    pub window: InfractionWindow<'a>,
    pub reviewer_user_id: &'a str,
    pub authorized: bool,
}

#[derive(Clone, Copy)]
pub struct InfractionRow<'a> {
    pub identity: InfractionIdentity<'a>,
    /// Instant covered by this observation, independent of creation time.
    pub as_of: SystemTime,
    pub created_at: SystemTime,
    /// Only a confirmed null expiry can supply None.
    pub expires_at: Option<SystemTime>,
    /// Preserve the recorded signed integer. Missing points invalidate the read.
    pub points: Option<i32>,
}

/// One bounded projection with both creation boundaries and just the unique
/// referenced cases. Preserve the actual source scope, including on empty reads.
#[derive(Clone, Copy)]
pub struct InfractionRead<'a> {
    pub window: InfractionWindow<'a>,
    pub current_and_complete: bool,
    pub cases: &'a [CaseIdentity<'a>],
    pub rows: &'a [InfractionRow<'a>],
}

#[derive(Default, PartialEq, Eq)]
pub struct InfractionTotals {
    pub records: usize,
    pub points: i64,
}

impl InfractionTotals {
    fn add(&mut self, points: i32) -> Option<()> {
        self.points = self.points.checked_add(i64::from(points))?;
        // Each row contributes at most once to each total.
        self.records += 1;
        Some(())
    }
}

impl fmt::Debug for InfractionTotals {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfractionTotals([redacted])")
    }
}

/// Expiry groups partition all observations. Creation boundaries are subsets
/// of those same observations. Keep each total private, including zeroes.
#[derive(Default, PartialEq, Eq)]
pub struct InfractionSummary {
    /// All rows in the supplied read, including both creation boundaries.
    pub observed: InfractionTotals,
    /// Recorded expiry strictly before the review.
    pub expired: InfractionTotals,
    /// Recorded expiry strictly after the review.
    pub unexpired: InfractionTotals,
    pub expires_at_review: InfractionTotals,
    pub no_expiry: InfractionTotals,
    pub created_at_start: InfractionTotals,
    pub created_at_review: InfractionTotals,
}

impl fmt::Debug for InfractionSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfractionSummary([redacted])")
    }
}

/// Refresh both decisions independently for the authenticated reviewer on
/// each attempt. Supply every matching decision, including denials. Withhold
/// incomplete evidence. Only a complete empty read can yield zero records.
///
/// Report facts at the exact boundaries separately. No count or point sum
/// establishes eligibility for an action or grants access to another read.
pub fn summarize_infractions<'a>(
    window: InfractionWindow<'_>,
    authenticated_reviewer_id: &str,
    grants: &[ModerationGrant<'_>],
    permissions: &[ReviewPermission<'_>],
    lookup: impl FnOnce(InfractionWindow<'_>) -> &'a [InfractionRead<'a>],
) -> Option<InfractionSummary> {
    let ([grant], [permission]) = (grants, permissions) else {
        return None;
    };
    let ids = [
        window.guild_id,
        window.target_user_id,
        authenticated_reviewer_id,
    ];
    if !ids.into_iter().all(crate::valid_key_segment)
        || window.window_minutes <= 0
        || grant.guild_id != window.guild_id
        || grant.module_id != "moderation-and-auto-mod"
        || grant.window_minutes != window.window_minutes
        || grant.as_of != window.as_of
        || !grant.enabled
        || !grant.entitled
        || permission.window != window
        || permission.reviewer_user_id != authenticated_reviewer_id
        || !permission.authorized
    {
        return None;
    }
    let span = Duration::from_secs(60).checked_mul(u32::try_from(window.window_minutes).ok()?)?;
    let start = window.as_of.checked_sub(span)?;
    let [read] = lookup(window) else {
        return None;
    };
    if !read.current_and_complete || read.window != window {
        return None;
    }

    // Case history collapses identical links. A point sum requires one
    // observation per infraction ID and one copy of each referenced case.
    let identities: Vec<_> = read.rows.iter().map(|row| row.identity).collect();
    let links = review_case_links(
        window.guild_id,
        window.target_user_id,
        Some(CaseSnapshot {
            guild_id: read.window.guild_id,
            target_user_id: read.window.target_user_id,
            current_and_complete: read.current_and_complete,
            cases: read.cases,
            infractions: &identities,
        }),
    )?;
    if links.cases_with_infractions != read.cases.len()
        || links.linked_infractions + links.unlinked_infractions != read.rows.len()
    {
        return None;
    }

    let mut summary = InfractionSummary::default();
    for row in read.rows {
        if row.as_of != window.as_of || !(start..=window.as_of).contains(&row.created_at) {
            return None;
        }
        let points = row.points?;
        summary.observed.add(points)?;
        let expiry = match row.expires_at {
            Some(at) if at < row.created_at => return None,
            Some(at) if at < window.as_of => &mut summary.expired,
            Some(at) if at > window.as_of => &mut summary.unexpired,
            Some(_) => &mut summary.expires_at_review,
            None => &mut summary.no_expiry,
        };
        expiry.add(points)?;
        if row.created_at == start {
            summary.created_at_start.add(points)?;
        } else if row.created_at == window.as_of {
            summary.created_at_review.add(points)?;
        }
    }
    Some(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_sums_preserve_signed_points_and_withhold_overflow() {
        for (limit, change) in [(i64::MAX, 1), (i64::MIN, -1)] {
            let mut totals = InfractionTotals {
                records: 1,
                points: limit,
            };
            assert!(totals.add(change).is_none());
            assert_eq!(totals.points, limit);
            assert_eq!(totals.records, 1);
        }
    }
}
