use crate::alias::{WebhookAliasId, WebhookAliasScope};

pub const WEBHOOK_ALIAS_CREATED: &str = "webhook.alias_created";
pub const WEBHOOK_ALIAS_UPDATED: &str = "webhook.alias_updated";
pub const WEBHOOK_ALIAS_DELETED: &str = "webhook.alias_deleted";
pub const WEBHOOK_ALIAS_USED: &str = "webhook.alias_used";
pub const WEBHOOK_ALIAS_FAILED: &str = "webhook.alias_failed";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebhookAuditEventKind {
    AliasCreated,
    AliasUpdated,
    AliasDeleted,
    AliasUsed,
    AliasFailed,
}

impl WebhookAuditEventKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::AliasCreated => WEBHOOK_ALIAS_CREATED,
            Self::AliasUpdated => WEBHOOK_ALIAS_UPDATED,
            Self::AliasDeleted => WEBHOOK_ALIAS_DELETED,
            Self::AliasUsed => WEBHOOK_ALIAS_USED,
            Self::AliasFailed => WEBHOOK_ALIAS_FAILED,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebhookAuditEvent {
    pub kind: WebhookAuditEventKind,
    pub guild_id: String,
    pub actor_user_id: Option<String>,
    pub module_id: Option<String>,
    pub webhook_alias_id: WebhookAliasId,
    pub target_scope: WebhookAliasScope,
    pub reason: Option<String>,
}

impl WebhookAuditEvent {
    pub fn new(
        kind: WebhookAuditEventKind,
        guild_id: impl Into<String>,
        webhook_alias_id: WebhookAliasId,
    ) -> Self {
        Self {
            kind,
            guild_id: guild_id.into(),
            actor_user_id: None,
            module_id: None,
            webhook_alias_id,
            target_scope: WebhookAliasScope::global(),
            reason: None,
        }
    }

    pub fn event_name(&self) -> &'static str {
        self.kind.as_str()
    }
}
