# 01 — 2026 Validation Pass

## Discord platform

- Gateway intents remain central. Privileged intents affect whether apps receive specific Gateway events; apps must specify intents and be approved/configured for privileged intents where needed.
- Webhooks remain appropriate for polished message output. Discord distinguishes incoming webhooks for posting into channels and webhook events for receiving app notifications.
- Discord monetisation is built around SKUs, Entitlements, and Subscriptions. TJARVIS should keep its own entitlement engine and adapt Discord/Stripe into it.
- Application commands and interactions remain the native Discord UX surface for slash commands, buttons, selects, and modals.
- Scheduled Events require careful permission scanning, including event creation/management permissions.

## Impact on TJARVIS

The locked architecture remains valid for 2026:

```txt
manifest-driven intents
Discord Sync Layer
Webhook & Alias Manager
internal entitlement engine
permission scanner
role hierarchy scanner
compiled runtime config
```

## Sources reviewed

- Discord Gateway documentation: https://docs.discord.com/developers/events/gateway
- Discord Webhooks documentation: https://docs.discord.com/developers/resources/webhook
- Discord Monetization documentation: https://docs.discord.com/developers/monetization/overview
- Discord Application Commands documentation: https://docs.discord.com/developers/interactions/application-commands
- Discord Guild Scheduled Events documentation: https://docs.discord.com/developers/resources/guild-scheduled-event
