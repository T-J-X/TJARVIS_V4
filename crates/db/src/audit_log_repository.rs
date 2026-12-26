use std::sync::Arc;

use async_trait::async_trait;
use tokio_postgres::{Client, Row};

use crate::{AuditLogRepository, AuditLogRow, NewAuditLogRow, RepositoryError};

/// Platform audit storage. Callers must authorize the guild and actor and
/// supply minimal metadata. A missing historical actor reads as an empty
/// string, which is never a valid identity for an append or authorization.
pub struct PostgresAuditLogRepository {
    client: Arc<Client>,
}

impl PostgresAuditLogRepository {
    pub fn new(client: Arc<Client>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl AuditLogRepository for PostgresAuditLogRepository {
    async fn append_audit_log(&self, row: &NewAuditLogRow) -> Result<AuditLogRow, RepositoryError> {
        let (target, details) = validate_append(row)?;

        // Never retry an ambiguous append. Each execution generates a new key.
        let result = self
            .client
            .query_one(
                APPEND_SQL,
                &[
                    &row.guild_id,
                    &row.actor_user_id,
                    &row.action,
                    &target,
                    &details,
                ],
            )
            .await
            .map_err(|_| RepositoryError::DbUnavailable)?;
        map_row(result)
    }

    async fn list_audit_log(&self, guild_id: &str) -> Result<Vec<AuditLogRow>, RepositoryError> {
        validate_guild(guild_id)?;
        self.client
            .query(LIST_SQL, &[&guild_id])
            .await
            .map_err(|_| RepositoryError::DbUnavailable)?
            .into_iter()
            .map(map_row)
            .collect()
    }
}

fn validate_guild(guild_id: &str) -> Result<(), RepositoryError> {
    if guild_id.trim().is_empty() {
        return Err(RepositoryError::MissingGuildId);
    }
    if guild_id.contains('\0') {
        return Err(RepositoryError::InvalidInput { field: "guild_id" });
    }
    Ok(())
}

fn validate_append(row: &NewAuditLogRow) -> Result<(Option<&str>, &str), RepositoryError> {
    validate_guild(&row.guild_id)?;
    if row.actor_user_id.trim().is_empty() || row.actor_user_id.contains('\0') {
        return Err(RepositoryError::InvalidInput {
            field: "actor_user_id",
        });
    }
    if AUDIT_ACTIONS.binary_search(&row.action.as_str()).is_err() {
        return Err(RepositoryError::InvalidInput { field: "action" });
    }

    let target = optional_text(row.target.as_deref(), "target")?;
    let details = optional_text(row.details.as_deref(), "details")?.unwrap_or_default();
    Ok((target, details))
}

fn optional_text<'a>(
    value: Option<&'a str>,
    field: &'static str,
) -> Result<Option<&'a str>, RepositoryError> {
    // PostgreSQL text cannot represent NUL. Preserve all other nonblank text verbatim.
    if value.is_some_and(|text| text.contains('\0')) {
        return Err(RepositoryError::InvalidInput { field });
    }
    Ok(value.filter(|text| !text.trim().is_empty()))
}

fn map_row(row: Row) -> Result<AuditLogRow, RepositoryError> {
    let decode_error = |_| RepositoryError::Internal;
    Ok(AuditLogRow {
        record_id: row.try_get("record_id").map_err(decode_error)?,
        guild_id: row.try_get("guild_id").map_err(decode_error)?,
        actor_user_id: row.try_get("actor_user_id").map_err(decode_error)?,
        action: row.try_get("action").map_err(decode_error)?,
        target: row.try_get("target").map_err(decode_error)?,
        details: row.try_get("details").map_err(decode_error)?,
        created_at: row.try_get("created_at").map_err(decode_error)?,
    })
}

// Bind text explicitly for the variadic JSON constructor. An absent target is
// omitted, while normalized empty details remain a JSON string.
const APPEND_SQL: &str = r#"INSERT INTO audit_logs AS a
    (audit_log_id, guild_id, actor_user_id, event_type, event_name, event_payload)
VALUES
    (gen_random_uuid()::text, $1, $2, split_part($3::text, '.', 1), $3::text,
     jsonb_strip_nulls(jsonb_build_object('details', $5::text, 'target', $4::text)))
RETURNING a.audit_log_id AS record_id,
          a.guild_id,
          COALESCE(a.actor_user_id, '') AS actor_user_id,
          a.event_name AS action,
          CASE WHEN jsonb_typeof(a.event_payload -> 'target') = 'string'
               THEN a.event_payload ->> 'target' END AS target,
          CASE WHEN jsonb_typeof(a.event_payload -> 'details') = 'string'
               THEN a.event_payload ->> 'details' END AS details,
          a.created_at::text AS created_at"#;

// Qualify the timestamp to order by timestamptz, before its text projection.
const LIST_SQL: &str = r#"SELECT a.audit_log_id AS record_id,
       a.guild_id,
       COALESCE(a.actor_user_id, '') AS actor_user_id,
       a.event_name AS action,
       CASE WHEN jsonb_typeof(a.event_payload -> 'target') = 'string'
            THEN a.event_payload ->> 'target' END AS target,
       CASE WHEN jsonb_typeof(a.event_payload -> 'details') = 'string'
            THEN a.event_payload ->> 'details' END AS details,
       a.created_at::text AS created_at
FROM audit_logs AS a
WHERE a.guild_id = $1
ORDER BY a.created_at DESC, a.audit_log_id DESC"#;

// Sorted for binary search. A test checks this against the canonical lists in
// implementation/21-audit-event-taxonomy.md without loading docs at runtime.
const AUDIT_ACTIONS: &[&str] = &[
    "config.broken_reference_detected",
    "config.draft_saved",
    "config.published",
    "config.rollback",
    "config.validation_failed",
    "cross_server.alliance_created",
    "cross_server.ban_sync_applied",
    "cross_server.ban_sync_recommended",
    "cross_server.emergency_disabled",
    "cross_server.relay_sent",
    "cross_server.server_join_approved",
    "cross_server.server_join_requested",
    "discord.delivery_failed",
    "discord.delivery_queued",
    "discord.delivery_succeeded",
    "discord.rate_limited",
    "entitlement.denied",
    "entitlement.expired",
    "entitlement.founder_applied",
    "entitlement.lifetime_active",
    "entitlement.trial_started",
    "event.created",
    "event.deleted",
    "event.digest_sent",
    "event.instance_generated",
    "event.reminder_sent",
    "event.rsvp_cancelled",
    "event.rsvp_created",
    "event.series_created",
    "event.updated",
    "event.waitlist_joined",
    "event.waitlist_promoted",
    "job.completed",
    "job.dead_lettered",
    "job.enqueued",
    "job.failed",
    "job.started",
    "moderation.action_created",
    "moderation.action_reversed",
    "moderation.escalation_applied",
    "moderation.infraction_added",
    "moderation.infraction_cleared",
    "moderation.rule_triggered",
    "module.disabled",
    "module.enabled",
    "module.feature_disabled",
    "module.feature_enabled",
    "module.kill_switch_activated",
    "module.kill_switch_lifted",
    "permission.intent_required",
    "permission.missing",
    "permission.restored",
    "permission.role_hierarchy_failed",
    "ticket.assigned",
    "ticket.claimed",
    "ticket.closed",
    "ticket.created",
    "ticket.note_added",
    "ticket.panel_created",
    "ticket.reopened",
    "ticket.transcript_deleted",
    "ticket.transcript_generated",
    "translation.delivered",
    "translation.failed",
    "translation.loop_blocked",
    "translation.quota_exceeded",
    "translation.retry_scheduled",
    "translation.route_created",
    "translation.route_disabled",
    "translation.route_updated",
    "translation.throttled",
    "webhook.alias_created",
    "webhook.alias_deleted",
    "webhook.alias_failed",
    "webhook.alias_updated",
    "webhook.alias_used",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> NewAuditLogRow {
        NewAuditLogRow {
            guild_id: "synthetic-guild".into(),
            actor_user_id: "synthetic-actor".into(),
            action: "ticket.closed".into(),
            target: None,
            details: None,
        }
    }

    #[test]
    fn both_statements_match_the_reviewed_sql() {
        let plan = include_str!("../../../docs/slice-40-audit-log-plan.md");
        let statements: Vec<_> = plan
            .split("```sql")
            .skip(1)
            .map(|block| {
                block
                    .split_once("```")
                    .unwrap()
                    .0
                    .trim()
                    .trim_end_matches(';')
            })
            .collect();
        assert_eq!(statements.len(), 2);
        for (actual, reviewed) in [APPEND_SQL, LIST_SQL].into_iter().zip(statements) {
            assert!(actual.lines().eq(reviewed.lines()));
        }
    }

    #[test]
    fn both_methods_require_a_guild() {
        for guild_id in ["", " \t\n", "\u{2003}"] {
            let mut row = entry();
            row.guild_id = guild_id.into();
            assert_eq!(
                validate_guild(guild_id),
                Err(RepositoryError::MissingGuildId)
            );
            assert_eq!(validate_append(&row), Err(RepositoryError::MissingGuildId));
        }
    }

    #[test]
    fn unavailable_actor_is_never_a_valid_writer() {
        for actor in ["", " \t\n", "\u{2003}"] {
            let mut row = entry();
            row.actor_user_id = actor.into();
            assert_eq!(
                validate_append(&row),
                Err(RepositoryError::InvalidInput {
                    field: "actor_user_id"
                })
            );
        }
    }

    #[test]
    fn rejects_noncanonical_actions_including_unknown_dotted_names() {
        for action in [
            "",
            " ",
            "ticket",
            "ticket.other",
            "ticket.closed ",
            "Ticket.Closed",
            "other.closed",
        ] {
            let mut row = entry();
            row.action = action.into();
            assert_eq!(
                validate_append(&row),
                Err(RepositoryError::InvalidInput { field: "action" })
            );
        }
    }

    #[test]
    fn all_and_only_documented_actions_are_accepted() {
        let taxonomy = include_str!("../../../implementation/21-audit-event-taxonomy.md");
        let (_, events) = taxonomy.split_once("## Required Common Events").unwrap();
        let (events, _) = events.split_once("## Audit Event Shape").unwrap();
        let mut names = Vec::new();
        let mut in_list = false;
        for line in events.lines() {
            match line {
                "```txt" => in_list = true,
                "```" => in_list = false,
                name if in_list && !name.is_empty() => names.push(name),
                _ => {}
            }
        }
        names.sort_unstable();
        assert_eq!(AUDIT_ACTIONS, names);
        for action in names {
            let mut row = entry();
            row.action = action.into();
            assert!(validate_append(&row).is_ok(), "{action}");
        }
    }

    #[test]
    fn rejects_nul_without_echoing_the_value() {
        for field in ["guild_id", "actor_user_id", "action", "target", "details"] {
            let mut row = entry();
            let value = "synthetic\0text".to_owned();
            match field {
                "guild_id" => row.guild_id = value,
                "actor_user_id" => row.actor_user_id = value,
                "action" => row.action = value,
                "target" => row.target = Some(value),
                "details" => row.details = Some(value),
                _ => unreachable!(),
            }
            let error = validate_append(&row).unwrap_err();
            assert_eq!(error, RepositoryError::InvalidInput { field });
            assert!(!error.to_string().contains("synthetic"));
        }
    }

    #[test]
    fn absent_and_whitespace_only_payloads_have_distinct_field_defaults() {
        for blank in [None, Some(""), Some(" \t\n"), Some("\u{2003}")] {
            let mut row = entry();
            row.target = blank.map(str::to_owned);
            row.details = blank.map(str::to_owned);
            assert_eq!(validate_append(&row), Ok((None, "")));
        }
    }

    #[test]
    fn preserves_nonblank_plain_text_without_treating_it_as_json() {
        for details in [
            "  plain text  ",
            "quotes \"' and \\slashes\nwith Unicode 🧪",
            r#"{"details":"nested","target":"other"}"#,
            "{unfinished",
            "null",
            "42",
        ] {
            let mut row = entry();
            let target = "  ticket-synthetic  ";
            row.target = Some(target.into());
            row.details = Some(details.into());
            assert_eq!(validate_append(&row), Ok((Some(target), details)));
        }
    }
}
