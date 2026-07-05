# Data Classification Policy

## Purpose

Modules store very different data types. Every table and field must have a data classification so retention, access, exports, and audits are consistent.

## Classes

```txt
public_config
internal_config
operational_metadata
user_generated_content
sensitive_user_content
moderation_sensitive
billing_sensitive
security_sensitive
personal_data
secret_material
```

## Examples

```txt
guild_modules: internal_config
module_settings: internal_config
webhook tokens: secret_material
translation message body: user_generated_content / do not store by default
ticket transcript: sensitive_user_content
confession submitter identity: moderation_sensitive
billing customer id: billing_sensitive
audit IP/security event: security_sensitive
Discord user id: personal_data
```

## Required Table Annotation

Every schema doc must include:

```txt
Data classification:
Retention:
Dashboard visibility:
Exportable:
Deletion behaviour:
```

## Default Retention

```txt
operational metadata: 90 days unless needed for config/history
translation mapping metadata: 30 days default
translation content: not stored by default
ticket transcripts: configurable retention
moderation infractions: retained until manually cleared or retention policy
security/audit events: 180 days default
billing records: according to legal/accounting requirements
```

## Secret Material

Secret material includes:

- Discord bot token
- OAuth client secret
- Stripe keys
- webhook tokens
- encrypted custom bot tokens

Secret material must never appear in logs, exports, screenshots, or Codex prompts.
