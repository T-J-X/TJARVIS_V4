//! Local read-only facts shared by the two synthetic dashboard checks.
use std::time::UNIX_EPOCH;
use tjarvis_modules::translations::language_check::{
    CheckContext, LanguageInventory, ReportedDirection,
};
use tjarvis_webhooks::{WebhookAlias, WebhookAliasId, WebhookAliasScope};

pub const MODULE: &str = "translations-and-language-mesh";
pub const CONTEXT: CheckContext<'static> = CheckContext {
    guild_id: "guild-1111",
    provider_ref: "sample-list",
    draft_ref: "original",
    as_of: UNIX_EPOCH,
};

pub fn languages() -> LanguageInventory<'static> {
    let pairs = [
        ("en", "fr"),
        ("en", "de"),
        ("fr", "en"),
        ("fr", "de"),
        ("de", "fr"),
    ]
    .map(|(source, target)| ReportedDirection {
        context: CONTEXT,
        source,
        target,
    });
    LanguageInventory::from_complete(CONTEXT, &pairs).unwrap()
}

pub fn scope(guild: &str, id: &str, module: &str, channel: &str) -> bool {
    let (name, target, allowed) = match id {
        "wa-1" => (
            "primary-events",
            "c-2",
            WebhookAliasScope::with_module_and_channel("events", "c-2"),
        ),
        "wa-2" => (
            "translations-forward",
            "c-3",
            WebhookAliasScope::with_module_and_channel(MODULE, "c-3"),
        ),
        "wa-3" => ("global-fallback", "c-1", WebhookAliasScope::global()),
        _ => return false,
    };
    WebhookAlias::new(
        WebhookAliasId::new(id),
        CONTEXT.guild_id,
        name,
        "synthetic",
        target,
        allowed,
        true,
    )
    .matches_delivery_scope(guild, id, module, channel)
}
