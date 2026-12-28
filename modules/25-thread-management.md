# Module 25 — Thread Management

## Launch status

**Launch**

## Pricing decision

**Pro; lifetime eligible**

## Purpose

Auto-thread creation, naming templates, archive rules, forum tags, thread index.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Partial

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Preferred**
- Alias support: **Yes**

Webhook and alias use must go through the platform Webhook & Alias Manager. Modules never store raw webhook tokens.

## Preview decision

**Discord preview:** Useful

Preview should show exactly how the module output will look in Discord where useful.

## Access/RBAC

Owner and Discord Administrator have full authority. Delegated Discord roles can be granted module-specific `view`, `edit`, and `publish` access from the TJARVIS Access Control page.

## Health checks

- Missing bot permissions.
- Missing role hierarchy.
- Missing channel access.
- Broken synced channel/role/event references.
- Missing webhook capability where required.
- Entitlement/trial/lifetime state.
- Draft/live mismatch.

## Storage and retention

Use typed tables for hot operational records and JSONB for flexible config. Store minimal content where privacy or volume matters. Retention must be explicit in the module implementation.

## MVP quality bar

This module must satisfy the global product bar: no ID-pasting, clean setup, mobile/iPad usable, permission-aware, and not cluttered.

## Local acceptance · thread index

The [thread observer](../apps/bot/src/threads.rs) compares a routed
create, update or delete with one known index entry. A create requires
confirmed absence. A delete ends the entry. Updates require an existing
thread and a Boolean [archive flag](../docs/gateway-normalization.md#thread-metadata)
from an unambiguous frame. The output contains only a changed state.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Visibility | Run `cargo test --locked -p tjarvis-bot --lib threads::`. Resolve parent access and private thread visibility separately. Withhold evidence on intent loss, a sync gap or uncertain ordering. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch thread_index`. Replay updates and deletion after refreshing the index. Check tenant isolation and late updates. |
| Revocation | No observation grants read access. Hide existing entries on access loss and reconcile stale state before reuse. |

For an authorized read, `visible_thread_state` compares the exact guild,
parent and thread against the retained entry. Supply the current shard
and a nonsecret gateway epoch independently. An equal sequence on a new
stream cannot restore access. Both visibility checks and the thread
intent must still pass. Keep the entry hidden until sync is healthy and
the index has been reconciled through the checked sequence. Absent and
deleted entries stay hidden.

The caller must verify shard and session continuity. Live synchronization,
index storage, dashboard visibility and writes with current
[`discord.threads.manage`](../implementation/03-discord-capability-policy.md)
and idempotent delivery remain open.
