# Discord Command Versioning Contract

## Purpose

Slash commands and interactions must be versioned so command changes do not break active servers or stale UI components.

## Command Registry

Each command definition requires:

```txt
command_id
module_id
name
description
version
scope: global | guild
required_capabilities
entitlement_key
handler_version
```

## Custom ID Format

Interactive components must use signed, versioned custom IDs.

```txt
tjv:<module>:<component>:<version>:<nonce>:<signature>
```

Example:

```txt
tjv:tickets:claim:v1:abc123:sig
```

## Duplicate Interaction Handling

Every interaction must write/check an idempotency key:

```txt
interaction:<discord_interaction_id>
```

Duplicate interactions must return a safe already-handled response.

## Command Sync Policy

- Global command updates should be batched and reviewed.
- Guild command updates may be used for staging/test guilds.
- Removed commands should remain documented until old interactions expire.
- Component handlers must support at least one previous version during rolling deploys.

## Module Launch Requirement

No module may ship slash commands without:

- command manifest
- interaction dedupe handling
- permission/capability checks
- entitlement checks
- tests for stale/duplicate interaction paths
