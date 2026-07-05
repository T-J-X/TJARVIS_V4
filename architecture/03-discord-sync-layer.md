# 03 — Discord Sync Layer

## Purpose

Eliminate ID-pasting and make dashboard setup feel native.

## Sync targets

- Guild name, icon, owner, features.
- Logged-in user guild membership, roles, permissions.
- Channels: text, voice, stage, forum, announcement, categories.
- Roles: names, positions, colours, permissions, managed state.
- Permission overwrites.
- Scheduled events.
- TJARVIS-created webhooks.
- Invites where permission allows.

## Sync modes

```txt
Initial full sync after install
Manual Sync Discord Data button
Automatic stale-cache refresh
Gateway-driven incremental updates
```

## UI rule

Normal users select `#events`, `@Moderator`, or `Raid Night` from searchable dropdowns. Raw IDs are hidden in advanced/debug views.

## Broken reference handling

If a channel/role/event is deleted after configuration, TJARVIS marks the reference broken and shows the exact module requiring attention.
