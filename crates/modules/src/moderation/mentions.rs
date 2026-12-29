//! Private comparison of externally verified mention counts for one actor.
//! No message text, recipient lists, parsing, rule execution or enforcement.

use super::content_check::ContentRule;
use std::{
    cmp::Ordering,
    collections::HashSet,
    fmt,
    time::{Duration, SystemTime},
};

/// Trusted selection for this preview, independent of the rule and read.
/// The actor is the verified message author in the selected channel.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MentionWindow<'a> {
    pub guild_id: &'a str,
    pub channel_id: &'a str,
    pub actor_user_id: &'a str,
    pub rule_id: &'a str,
    pub threshold: i64,
    pub window_seconds: i64,
    pub as_of: SystemTime,
}

/// Current projection of one configured condition. Never infer defaults
/// from the example values in the flagship schema.
#[derive(Clone, Copy)]
pub struct MentionRule<'a> {
    pub rule: ContentRule<'a>,
    pub condition_type: &'a str,
    pub threshold: i64,
    pub window_seconds: i64,
    pub as_of: SystemTime,
}

/// Independently resolved platform checks for this exact comparison.
/// Unknown access stays denied. The caller authenticates the requester.
#[derive(Clone, Copy)]
pub struct MentionAccess<'a> {
    pub window: MentionWindow<'a>,
    pub module_id: &'a str,
    pub module_enabled: bool,
    pub entitled: bool,
    pub preview_authorized: bool,
    pub read_authorized: bool,
    pub exempt: Option<bool>,
}

/// Preserve the original scope and evaluation instant of each observation.
/// A missing or unverified count cannot be represented by zero.
#[derive(Clone, Copy)]
pub struct MentionObservation<'a> {
    pub window: MentionWindow<'a>,
    pub message_id: &'a str,
    pub created_at: SystemTime,
    pub verified_count: Option<u64>,
    pub exempt: Option<bool>,
}

/// One bounded, authenticated source read covering both creation boundaries.
#[derive(Clone, Copy)]
pub struct MentionSnapshot<'a> {
    pub window: MentionWindow<'a>,
    pub authenticated: bool,
    pub current_and_complete: bool,
    pub rows: &'a [MentionObservation<'a>],
}

/// All four mention counts are private. The total covers both boundaries,
/// while the interior excludes both. Equality has no action semantics.
#[derive(PartialEq, Eq)]
pub struct MentionComparison {
    pub messages: usize,
    pub observed: u64,
    pub at_start: u64,
    pub inside: u64,
    pub at_review: u64,
    pub observed_vs_threshold: Ordering,
    pub inside_vs_threshold: Ordering,
}

impl fmt::Debug for MentionComparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MentionComparison([redacted])")
    }
}

/// Apply the same concrete identifier check to the selected frame and every observation.
pub fn valid_observation_id(id: &str) -> bool {
    crate::valid_key_segment(id) && !id.contains(['*', '@', '<', '>', ','])
}

/// Supply all matching candidates, including denials, at the trusted instant.
/// Recheck source authority, exemptions and the configured condition on retry.
/// The caller verifies how each count was obtained. This comparison neither
/// chooses what constitutes a mention nor determines whether a rule fired.
pub fn compare_mentions<'a>(
    window: MentionWindow<'_>,
    rules: &[MentionRule<'_>],
    approvals: &[MentionAccess<'_>],
    lookup: impl FnOnce(MentionWindow<'_>) -> &'a [MentionSnapshot<'a>],
) -> Option<MentionComparison> {
    let ([condition], [access]) = (rules, approvals) else {
        return None;
    };
    let ids = [
        window.guild_id,
        window.channel_id,
        window.actor_user_id,
        window.rule_id,
    ];
    if !ids.into_iter().all(valid_observation_id)
        || window.threshold <= 0
        || window.window_seconds <= 0
        || condition.rule.guild_id != window.guild_id
        || condition.rule.rule_id != window.rule_id
        || !condition.rule.enabled
        || condition.condition_type != "excessive_mentions"
        || condition.threshold != window.threshold
        || condition.window_seconds != window.window_seconds
        || condition.as_of != window.as_of
        || access.window != window
        || access.module_id != "moderation-and-auto-mod"
        || !access.module_enabled
        || !access.entitled
        || !access.preview_authorized
        || !access.read_authorized
        || access.exempt != Some(false)
    {
        return None;
    }
    let threshold = u64::try_from(window.threshold).ok()?;
    let duration = Duration::from_secs(u64::try_from(window.window_seconds).ok()?);
    let start = window.as_of.checked_sub(duration)?;
    let [snapshot] = lookup(window) else {
        return None;
    };
    if snapshot.window != window || !snapshot.authenticated || !snapshot.current_and_complete {
        return None;
    }

    let mut messages = HashSet::new();
    let mut at_start = 0_u64;
    let mut inside = 0_u64;
    let mut at_review = 0_u64;
    for row in snapshot.rows {
        if row.window != window
            || row.exempt != Some(false)
            || !valid_observation_id(row.message_id)
            || !messages.insert(row.message_id)
            || !(start..=window.as_of).contains(&row.created_at)
        {
            return None;
        }
        let total = if row.created_at == start {
            &mut at_start
        } else if row.created_at == window.as_of {
            &mut at_review
        } else {
            &mut inside
        };
        *total = total.checked_add(row.verified_count?)?;
    }
    let observed = at_start.checked_add(inside)?.checked_add(at_review)?;
    Some(MentionComparison {
        messages: messages.len(),
        observed,
        at_start,
        inside,
        at_review,
        observed_vs_threshold: observed.cmp(&threshold),
        inside_vs_threshold: inside.cmp(&threshold),
    })
}
