# Separate paid bot identity from leaderboard access

## Status

Proposed. TJX confirmed that bot personalization is paid. **Bot Identity**
is a working name. Runtime integration is blocked pending approval under
the [decision process](../../implementation/18-architecture-decision-records.md).

## Context

[Module 11](../../modules/11-bot-personalizer-and-leaderboard.md)
combines personalization and the leaderboard. The brief proposes Pro
and managed aliases. The [registry](../../crates/modules/src/lib.rs)
currently says Free with aliases and webhooks off. Changing that whole
entry would make an unconfirmed decision about leaderboard access.

## Proposed decision

Keep the current entry and grants unchanged. Resolve paid personalization
independently for the selected guild. For any preview, require a verified
actor, current operation-specific permission and a current alias and
channel match. Clear the previous result on every switch or failed check.
Keep the bot visibly identified. A vanity link or approval for a
[public page](2026-12-29-public-guild-pages.md) cannot supply identity rights.

The [offline example](../../apps/bot/tests/bot_identity_preview.rs)
exercises an owner with two fictional names. This persona does not settle
the existing administrator and delegated-user rules. The exercise uses the
real compiler, permission evaluator and alias matching logic on synthetic
facts. It installs no alias and cannot publish or change an account.

## Alternatives and consequences

- An independent paid capability within module 11 preserves the current
  catalogue but needs a separately approved access contract.
- A distinct paid module needs an approved identifier, module manifest
  and explicit decision about existing customer rights.

Neither option is active. Before integration, settle owner controls,
delegation, moderation of misleading names and aliases, rights to
avatar and banner media, the preview-to-approval binding and withdrawal.
Keep the [sensitive account workflow](../../implementation/high-risk-schemas/bot-personalizer-leaderboard-schema.md)
separate. Do not collect access material in the preview.

## Impact and approval

The catalogue, access checks, dashboard, billing and alias manager would
be affected by either choice. No storage or delivery changes are included.
TJX must approve a runtime design before implementation.
