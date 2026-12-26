# V4 slice 40 · Audit log repository

**Approved by the owner on 2026-12-26 for repository-only work.** The rejected design treated ordinary text as a JSON document. The [repository](../crates/db/src/audit_log_repository.rs) binds text and constructs the JSON object inside PostgreSQL. It keeps the event name independent of the target and preserves records after an actor is deleted.

## Approved scope

The owner approved the [mapping](adr/2026-12-26-audit-log-mapping.md) and this repository-only scope. The principal choices are the canonical action as the event name, an optional target in the payload, and an empty, non-authorizing read marker for a deleted actor.

The [full handover, section 12](https://docs.google.com/document/d/1fzJ5OTsekuH3b-hTdNahD9hNBunZn0O4/edit) and [implementation sync, document 17](https://docs.google.com/document/d/1iA5hWSpeRFZ_jagx84_X9E-1Z73vQ7fm/edit) require a revised plan before code. The handover reports main at `42f9bd6` after slice 39 and the existing branch `chore/db-audit-log-repository`. Verify the real branch and working tree when accessible. Do not recreate it or assume the export proves its current state.

## Confirmed source contract

[The trait](../crates/db/src/repositories.rs#L93) has two asynchronous methods. [The two row types](../crates/db/src/rows.rs#L19) use the following fields in declaration order.

| Row | Fields |
| --- | --- |
| `NewAuditLogRow` | `guild_id: String`, `actor_user_id: String`, `action: String`, `target: Option<String>`, `details: Option<String>` |
| `AuditLogRow` | `record_id: String`, `guild_id: String`, `actor_user_id: String`, `action: String`, `target: Option<String>`, `details: Option<String>`, `created_at: String` |

The implemented [audit_logs table](../migrations/0005_webhooks_and_audit.sql#L16) has exactly seven columns. The earlier design examples describe other shapes.

| Column | Database contract |
| --- | --- |
| `audit_log_id` | `TEXT PRIMARY KEY`, no default |
| `guild_id` | `TEXT NOT NULL REFERENCES guilds(guild_id) ON DELETE CASCADE` |
| `actor_user_id` | Nullable `TEXT REFERENCES users(user_id) ON DELETE SET NULL` |
| `event_type` | `TEXT NOT NULL` |
| `event_name` | `TEXT NOT NULL` |
| `event_payload` | `JSONB NOT NULL` |
| `created_at` | `TIMESTAMPTZ NOT NULL DEFAULT now()` |

## Repository boundary

The implementation adds `crates/db/src/audit_log_repository.rs`, its module and export in `crates/db/src/lib.rs`, and focused DB tests. It follows the [existing constructor](../crates/db/src/entitlement_read_repository.rs#L8) with `PostgresAuditLogRepository::new(client: Arc<tokio_postgres::Client>)`. It implements the existing async trait without a pool, environment lookup, new connection, extra runtime, blocking bridge or new dependency.

Validate before any query. Use the following bind order for append. List accepts only the first parameter.

| Bind | Field | Rule |
| --- | --- | --- |
| `$1` | `guild_id` | Blank yields `MissingGuildId` for either method. Preserve nonblank identifiers exactly. |
| `$2` | `actor_user_id` | Require a nonblank internal [user key](../migrations/0001_core_identity.sql#L1). A Discord ID is a separate field. |
| `$3` | `action` | Require an exact canonical action from [contract 21](../implementation/21-audit-event-taxonomy.md#L44). Reject arbitrary names, including unknown but well-formed names. Keep a focused test for agreement with the 76 entries in the current common and module-specific lists. |
| `$4` | `target` | Bind SQL null for `None` or whitespace-only text. Preserve other text exactly. |
| `$5` | `details` | Bind `""` for `None` or whitespace-only text. Preserve all other text exactly, including leading and trailing spaces, quoting, line breaks and JSON-looking strings. |

Determine blankness with Rust `trim().is_empty()`. Reject embedded NUL in any input because PostgreSQL cannot store that character in text. For invalid input other than a blank guild, return `InvalidInput { field }` using only the static field name. [PostgreSQL 18 character types](https://www.postgresql.org/docs/18/datatype-character.html)

## Approved statements

Only `append_audit_log` writes. Use one `query_one` call. PostgreSQL generates the text primary key in the same insert because the column lacks a default. No Rust UUID dependency or extension is needed on the specified PostgreSQL 18 target. [UUID functions](https://www.postgresql.org/docs/18/functions-uuid.html)

```sql
INSERT INTO audit_logs AS a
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
          a.created_at::text AS created_at;
```

The explicit text types give the variadic JSON constructor typed values during statement preparation. JSON escaping happens in the constructor. Only the absent target becomes a null member and is stripped. The two guarded projections prevent nested values from becoming display strings. [Prepared statements](https://www.postgresql.org/docs/18/sql-prepare.html), [JSON functions](https://www.postgresql.org/docs/18/functions-json.html)

Use one read-only `query` call for `list_audit_log`. Return an empty vector when no rows match.

```sql
SELECT a.audit_log_id AS record_id,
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
ORDER BY a.created_at DESC, a.audit_log_id DESC;
```

The qualified sort uses the timestamp before display conversion. The key breaks ties deterministically and conveys no additional chronology. [PostgreSQL ordering rules](https://www.postgresql.org/docs/18/queries-order.html)

Use a shared fallible `try_get` mapper for the seven output fields. Follow the [existing repository convention](../crates/db/src/entitlement_read_repository.rs) for `DbUnavailable` on database errors and `Internal` on decode failures. These intentionally coarse errors can include foreign-key failures. Never expose SQL, raw provider errors, rows or payloads in diagnostics. Never retry an ambiguous append automatically. A generated key cannot deduplicate a retry.

## Review and acceptance

This is a platform persistence task under [AGENTS.md](../AGENTS.md#L49) and the [platform database prompt](../codex-prompts/platform-foundation/03-platform-database-foundation.md). The [module 05 specification](../modules/05-activity-and-audit-logging.md#L11) assigns the core audit service to the platform. The following checklist applies the [universal acceptance criteria](../implementation/15-module-acceptance-checklist.md) to this single slice.

- [x] Verify the implemented schema, row contract, repository boundary, taxonomy and rejected plan.
- [x] Obtain separate database, architecture, security and QA reviews of the proposal. All required an explicit owner decision.
- [x] Record owner approval of the mapping and exact scope in the ADR.
- [ ] Recheck the actual remote base and open branch before integration.
- [x] Implement and review the concrete repository, export and DB tests. Prove trait, constructor and `Send + Sync` compatibility.
- [x] Verify each validation error before SQL. Test missing, blank and nonblank values, NUL, whitespace, quotes, backslashes, newlines, Unicode, malformed JSON-looking text, nested-looking strings, unknown actions and exact taxonomy membership.
- [x] In a disposable in-memory harness, call the concrete methods with two synthetic guilds sharing an actor. Use distinct internal and Discord IDs. Verify exact payload strings, absent targets, the same action with different targets, empty results, cross-guild isolation, unknown keys, non-string fields, deleted actors, tied timestamps, unique IDs, read-only repeats, foreign-key errors, redaction and no automatic retries.
- [x] Run formatting, strict DB lint, contract tests and workspace checks. Obtain separate database, architecture, security and QA implementation reviews.
- [ ] Clear the pre-existing workspace lint failures separately before a passing global CI claim.

### Cloud verification on 2026-12-26

| Check | Result |
| --- | --- |
| Rust 1.96.1, locked dependencies, offline validation | Formatting and workspace compilation passed. The DB library and its repository and migration-contract test targets passed Clippy with warnings denied. |
| Rust workspace | 44 tests passed, including 14 DB checks. The same filter excluded the pre-existing environment test `config_from_env_requires_database_url` in both runs. The recovered baseline passed 35. |
| In-memory protocol fixture | Six checks passed against both public methods, including exact binds, zero queries on invalid inputs, redaction, malformed replies and no retry after an invalid insert response. |
| PostgreSQL 18.7 in WASM | The Rust driver sent its actual statements over process pipes to an in-memory engine. Seven distinct inserts, two guilds with a shared actor, text preservation, JSONB key absence, synthetic actor deletion, tied timestamps and foreign-key errors passed. |
| Schema comparison | The PostgreSQL 18 parser matched the temporary table definitions to the columns, constraints and defaults in migrations 0001 and 0005. The repository migration smoke test checks nine filenames. No migration was executed. |
| Unconfigured API and bot | Two additional in-process router checks passed for empty guild-specific reads and rejected write methods. The existing API route tests and bot event fixtures passed. The bot entry point stayed idle with its built-in synthetic event. |
| Workspace Clippy | The same nine errors appeared before and after the change in telemetry, core, webhooks, Discord and the unchanged migration binary. |

The supplementary fixtures and logs travel with the private handoff. They add no project dependencies. Testing covered the synthetic fixture definitions and in-memory engine. Native database service behavior, durability, upstream branch state and production integrations remain unverified.

The implementation changes no schema, migrations, runtime composition, API, dashboard, Discord, worker or module behavior. It reads no environment variables and starts no services. Manifest, UI, mobile, delivery, permissions, entitlement and webhook changes are outside this repository-only scope. Existing safeguards remain in force. The API must keep its [empty placeholder](../apps/api/src/routes/v1/guilds.rs#L432).

Before any operational use, require trusted authorization for guild and actor, metadata minimization, role-gated reads, a retention decision and a bounded indexed read design. The current trait returns all rows and [migration 0008](../migrations/0008_indexes_and_triggers.sql) has no matching audit index. Leave those changes to separately approved work. Provider composition review follows acceptance of this slice.
