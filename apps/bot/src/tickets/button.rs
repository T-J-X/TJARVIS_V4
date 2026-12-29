//! Bind a direct ticket-opening button to the current panel post.

use super::concrete;
use std::time::SystemTime;
use tjarvis_core::is_valid_runtime_guild_id;
use tjarvis_discord::gateway::{DispatchContext, NormalizedGatewayEvent};
use tjarvis_modules::tickets::{TicketInteraction, TicketPanel};

/// Upstream has verified the signed, versioned open action and its exact
/// interaction and source. Keep the opaque custom ID and identities private.
#[derive(Clone, Copy)]
pub struct VerifiedOpenButton<'a> {
    pub interaction: TicketInteraction<'a>,
    pub channel_id: &'a str,
    pub message_id: &'a str,
    pub custom_id: &'a str,
    pub as_of: SystemTime,
}

/// One complete panel observation. The read instant is independent of
/// when the panel was last edited. A panel without a post cannot match.
#[derive(Clone, Copy)]
pub struct PostedPanel<'a> {
    pub panel: TicketPanel<'a>,
    pub channel_id: &'a str,
    pub message_id: Option<&'a str>,
    pub as_of: SystemTime,
}

/// Call after compiled dispatch and platform access checks. Authenticate
/// the opener independently and supply every matching verification and
/// current panel record. Pass empty slices on incomplete or ambiguous reads.
/// Refresh both inputs for each attempt, including retries.
///
/// A match only supplies metadata for the existing form and intake checks.
/// It grants no access and reserves neither key. Modal submissions require
/// their own verified source and must never fall back to this button path.
pub fn match_posted_button<'a>(
    trusted_guild_id: &str,
    authenticated_opener_id: &str,
    event: &NormalizedGatewayEvent,
    context: &DispatchContext,
    now: SystemTime,
    verified: &[VerifiedOpenButton<'a>],
    panels: &[PostedPanel<'a>],
) -> Option<(TicketPanel<'a>, TicketInteraction<'a>)> {
    let ([button], [post]) = (verified, panels) else {
        return None;
    };
    let request = button.interaction;
    if button.as_of != now
        || post.as_of != now
        || !post.panel.enabled
        || !is_valid_runtime_guild_id(trusted_guild_id)
        || ![
            trusted_guild_id,
            request.panel_id,
            authenticated_opener_id,
            request.interaction_id,
            button.channel_id,
            button.message_id,
        ]
        .into_iter()
        .all(concrete)
        || request.guild_id != trusted_guild_id
        || request.opener_user_id != authenticated_opener_id
        || post.panel.guild_id != trusted_guild_id
        || post.panel.panel_id != request.panel_id
        || post.channel_id != button.channel_id
        || post.message_id != Some(button.message_id)
    {
        return None;
    }

    // Discord interaction and component discriminants. Compare the opaque
    // value exactly, leaving signature parsing and version support upstream.
    const MESSAGE_COMPONENT: u64 = 3;
    const BUTTON: u64 = 2;
    let payload = &event.payload;
    let component = payload.get("data")?;
    if event.source_op != 0
        || event.event_type.as_str() != "INTERACTION_CREATE"
        || event.source_shard != context.shard_id
        || event.sequence != context.event_sequence
        || event.guild_id.as_deref() != Some(trusted_guild_id)
        || context.guild_id.as_deref() != Some(trusted_guild_id)
        || payload.get("guild_id")?.as_str()? != trusted_guild_id
        || payload.get("type")?.as_u64()? != MESSAGE_COMPONENT
        || component.get("component_type")?.as_u64()? != BUTTON
        || button.custom_id.is_empty()
        || button.custom_id == "*"
        || button
            .custom_id
            .chars()
            .any(|c| c.is_whitespace() || c.is_control())
        || component.get("custom_id")?.as_str()? != button.custom_id
        || payload.get("id")?.as_str()? != request.interaction_id
        || payload["member"]["user"]["id"].as_str()? != authenticated_opener_id
        || payload.get("channel_id")?.as_str()? != button.channel_id
        || payload["message"]["id"].as_str()? != button.message_id
        || payload
            .get("message_id")
            .is_some_and(|id| id.as_str() != Some(button.message_id))
        || payload
            .get("user_id")
            .is_some_and(|id| id.as_str() != Some(authenticated_opener_id))
        || payload
            .get("user")
            .is_some_and(|user| user["id"].as_str() != Some(authenticated_opener_id))
    {
        return None;
    }
    Some((post.panel, request))
}
