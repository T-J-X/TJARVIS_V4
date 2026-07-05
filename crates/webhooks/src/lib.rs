pub const PACKAGE_NAME: &str = "webhooks";

pub mod alias;
pub mod audit;

pub use crate::alias::{
    AliasScopeFilter, SecretRef, WebhookAlias, WebhookAliasId, WebhookAliasPublic,
    WebhookAliasScope, WebhookAliasScopeProjection, WebhookAliasScopeRule, WebhookTokenRef,
};
pub use crate::audit::{
    WebhookAuditEvent, WebhookAuditEventKind, WEBHOOK_ALIAS_CREATED, WEBHOOK_ALIAS_DELETED,
    WEBHOOK_ALIAS_FAILED, WEBHOOK_ALIAS_UPDATED, WEBHOOK_ALIAS_USED,
};
