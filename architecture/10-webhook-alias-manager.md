# 10 — Webhook and Alias Manager

## Purpose

Centralise all webhook creation, reuse, token storage, alias rendering, and delivery safety.

## Alias examples

```txt
Event Host
Arcade Host
Narrator
TJARVIS Mod
Social Feed
Translation-native user rendering
```

## Modules using aliases/webhooks

- Events
- Translations
- Tickets
- Social Alerts
- Logs
- Starboard
- Digests
- Cross-server relay
- Collaborative Story
- Games

## Security

Webhook tokens are encrypted. Modules request sends through the platform service; they do not store tokens.

## Allowed mentions

Every webhook send must use safe mention handling to prevent mass-ping abuse.
