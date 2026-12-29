# Paid public guild pages

## Status

Proposed. TJX requested an independent paid capability. Its catalogue
identity, access decisions, storage and public delivery need approval.
Registration and publication remain blocked under the
[decision process](../../implementation/18-architecture-decision-records.md).

## Context

A server administrator wants to show prospective members a branded
welcome page with optional steps for joining, verification and role
selection. A page may explain how to verify or select a role. Viewing
it must never verify a member or grant a role.

The [catalogue](../../tests/fixtures/catalogue.rs) already has 34 launch
targets and roadmap-only Music. Neither the welcome module nor a
[leaderboard vanity link](../../modules/11-bot-personalizer-and-leaderboard.md#local-acceptance--leaderboard-link)
establishes a right to publish a page.

## Decision proposed for review

Keep pages private and disabled by default. Require an authenticated
server admin, a current page-specific decision and a separately verified
paid entitlement for the exact guild. Bind preview and explicit
confirmation to the same editor, guild, revision and content. Recheck
the rights to each logo and banner and the approved links on every
attempt. Keep public output separate from account and dashboard models.

A public reader should see only the approved revision. Missing or
ambiguous evidence, withdrawal, entitlement loss or a stale binding
should reveal neither a draft nor the reason for refusal. Decide how to
remove cached copies before enabling any public route.

## Alternatives considered

- Extend Onboarding or Bot Personalizer. Both have independent grants
  and existing purposes. Reusing either grant would widen access.
- Register a separate paid module after reviewing its ID, manifest,
  access mapping and publication contract. This keeps existing grants
  intact and requires a deliberate catalogue revision.

## Evidence and consequences

The [offline model](../../apps/bot/tests/fixtures/guild_landing.rs) uses
the existing guild Admin evaluator plus synthetic, operation-specific
approval and paid coverage. These are test inputs. No provider,
beneficiary, trial, lifetime or founder mapping is implied. The
[registration checks](../../apps/bot/tests/guild_landing_registration.rs)
keep an unknown test label disabled even with apparent grants.

The [preview tests](../../apps/bot/tests/guild_landing_preview.rs) render
a custom name, accessible colours, welcome copy and ordered guidance.
The optional navigation widget uses approved in-page links. Owned
image selections show only approved descriptions. No media files,
remote URLs or private identifiers are resolved. The model requires
trusted complete inputs and uses no storage, jobs or network transport.

## Impacted areas and approval

Before implementation in the API, worker or dashboard, TJX and the
platform owner must review the following decisions.

- Which catalogue identity and exact paid grant cover each server,
  and which current admin decisions authorize preview and confirmation?
- How are public addresses, immutable revisions, withdrawal, rollback,
  audit, retention and cache invalidation bound to one guild?
- How are ownership, scanning, moderation, alt text and public renditions
  verified for each asset? Which link destinations and widgets are safe?
- How are private previews separated from anonymous reads, including
  metadata, caches, rate limits, abuse reports and error responses?

Until then, keep all examples synthetic. No public endpoint, database
migration, billing change or live bot action is authorized by this proposal.
