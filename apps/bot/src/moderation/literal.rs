//! Offline preview of one configured, case-sensitive literal after routing.
//! Keep the result private. It confers no authority and triggers no action.

use super::{check_event_content, ContentEvidence};
use std::time::SystemTime;
use tjarvis_discord::gateway::NormalizedGatewayEvent;
use tjarvis_modules::moderation::content_check::{ContentContext, ContentReadiness, ContentRule};

/// Current projection of one already resolved literal condition.
#[derive(Clone, Copy)]
pub struct LiteralRule<'a> {
    pub rule: ContentRule<'a>,
    pub as_of: SystemTime,
    pub literal: &'a str,
}

/// Platform decisions for this exact condition and message, independent of
/// the content read. Unknown access must stay denied. Only a confirmed
/// absence of applicable exemptions permits comparison.
#[derive(Clone, Copy)]
pub struct LiteralAccess<'a> {
    pub guild_id: &'a str,
    pub module_id: &'a str,
    pub rule_id: &'a str,
    pub literal: &'a str,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    pub as_of: SystemTime,
    pub entitled: bool,
    pub preview_authorized: bool,
    pub exempt: Option<bool>,
}

#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiteralPreview {
    Denied,
    Matched,
    NoMatch,
}

/// Supply every candidate, including denials, at the trusted instant on
/// each attempt. The caller verifies origin, current rule and access sources.
/// The hook observes a single deferred lookup without receiving the event,
/// substituting another body or learning the configured literal.
pub fn preview_literal(
    context: ContentContext<'_>,
    event: &NormalizedGatewayEvent,
    as_of: SystemTime,
    rules: &[LiteralRule<'_>],
    access: &[LiteralAccess<'_>],
    evidence: &[ContentEvidence<'_>],
    before_lookup: impl FnOnce(),
) -> LiteralPreview {
    let ([filter], [decision], [read]) = (rules, access, evidence) else {
        return LiteralPreview::Denied;
    };
    if filter.as_of != as_of
        || filter.literal.trim().is_empty()
        || decision.as_of != as_of
        || decision.module_id != "moderation-and-auto-mod"
        || decision.guild_id != read.guild_id
        || decision.rule_id != read.rule_id
        || decision.channel_id != read.channel_id
        || decision.message_id != read.message_id
        || decision.literal != filter.literal
        || !decision.entitled
        || !decision.preview_authorized
        || decision.exempt != Some(false)
    {
        return LiteralPreview::Denied;
    }

    let mut matched = None;
    let readiness = check_event_content(context, filter.rule, event, as_of, evidence, |bound| {
        before_lookup();
        let body = bound.payload.get("content")?.as_str()?;
        if !body.is_empty() {
            matched = Some(body.contains(filter.literal));
        }
        Some(body)
    });
    match (readiness, matched) {
        (ContentReadiness::Ready, Some(true)) => LiteralPreview::Matched,
        (ContentReadiness::Ready, Some(false)) => LiteralPreview::NoMatch,
        _ => LiteralPreview::Denied,
    }
}
