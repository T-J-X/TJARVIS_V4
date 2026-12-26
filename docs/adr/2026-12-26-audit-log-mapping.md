# ADR · Slice 40 audit record mapping

## Status

**Accepted on 2026-12-26 by the owner for repository-only implementation.** This decision covers the platform repository only. It grants no authority to wire callers or change schema, retention, authentication or deployment.

## Context

[Migration 0005](../../migrations/0005_webhooks_and_audit.sql#L16) requires an event type and name. It has no target column. The [Rust rows](../../crates/db/src/rows.rs#L19) have a required action and an optional target. The July handover suggested using the target as the event name, but labelled that mapping tentative.

Two existing contracts resolve the meaning of a name. The [audit taxonomy](../../implementation/21-audit-event-taxonomy.md#L163) separates the dotted name from the target. [Webhook events](../../crates/webhooks/src/audit.rs#L31) already return names such as `webhook.alias_created` independently of alias and target scope. The [activity logging design](../../implementation/high-risk-schemas/activity-audit-logging-schema.md#L30) also separates them. Its future tables are outside this slice.

The database permits a null actor after user deletion. Both Rust rows require a string. Dropping that record, attributing it to a system user or failing the entire list would distort history.

## Decision

1. Store the canonical action in `event_name` and its prefix in `event_type`. For `ticket.closed`, those values are `ticket.closed` and `ticket`. Require an exact name from the common or module-specific event lists in contract 21.
2. Put a required text value under `details` and an optional text value under `target` in `event_payload`. For a missing or blank target, omit the key. For missing or blank details, store the empty string. A string that looks like JSON stays a string. Return only these two string fields. Each missing, null or non-string key yields `None`. This preserves plain-text round trips and keeps other metadata out of the row.
3. Reject a blank actor on append. On reads only, project SQL `NULL` as `""`, meaning **actor unavailable**. Treat an empty legacy value the same way. This marker carries no identity, permission or system attribution. Never accept it as input or use it for authorization. Keep both Rust row types unchanged.
4. Preserve the original guild and actor identifiers exactly. The actor references the internal `users.user_id`. Guild and actor foreign keys cannot prove membership or authorization. Only a trusted, authorized producer may eventually supply minimized metadata. Never copy actor identity, secrets or private message content into free text. Treat returned strings as untrusted when rendering. Caller integration is a separate decision.

## Alternatives considered

| Choice | Tradeoff |
| --- | --- |
| Put the optional target in `event_name` | Loses canonical identity, forces a fabricated value when absent and makes event searches depend on targets. |
| Duplicate the action in both event columns | Preserves the name but gives up the category field. |
| Return the entire payload as text | Permitted by the handover, but changes the meaning of `details` and can leak unrelated keys. |
| Make only the output actor `Option<String>` | Represents absence directly. Prefer this if an explicit row-contract change is approved. It affects consumers and serialization, so the current decision preserves the interface. |

## Consequences and impacted areas

The database repository uses the [two statements in the plan](../slice-40-audit-log-plan.md#approved-statements) without changing a migration or adding a dependency. The reserved actor value and the payload shape must be documented for future consumers. No API, bot, worker, dashboard or module behavior changes here.

The [retention policy](../../implementation/07-retention-and-cleanup-jobs.md) sets 90 days for audit logs. The [classification policy](../../implementation/24-data-classification-policy.md#L48) sets 180 days for security/audit events. The schema also cascades guild deletion. Resolve classification, retention, deletion and holds before operational use. Decide pagination and indexing separately before exposing history. These decisions remain open.

## Approval

On 2026-12-26 the owner selected “Approve the proposed mapping and repository-only work” for this ADR and the [revised slice scope](../slice-40-audit-log-plan.md). The approval covers the V4 database repository, tests and docs. It does not approve operating on any live system.
