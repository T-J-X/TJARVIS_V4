<picture>
  <source media="(max-width: 640px)" srcset="docs/readme-assets/tjarvis-narrow.svg">
  <img src="docs/readme-assets/tjarvis-wide.svg" width="100%" alt="TJARVIS V4 by TJX, modular Discord community administration.">
</picture>

<h1 align="center">TJARVIS V4</h1>

<p align="center">
  <strong>Modular Discord community administration by TJX</strong><br>
  Rust · Axum · Next.js
</p>

<p align="center">
  <a href="#dashboard-preview">Preview</a> ·
  <a href="#module-catalogue">Modules</a> ·
  <a href="#how-access-works">Access</a> ·
  <a href="#run-locally">Setup</a>
</p>

Choose the capabilities your community needs, without paying for every
module. TJARVIS V4 is the modular SaaS under development by TJX: a server
could add **Translations**, then keep its existing event, moderation and
support workflow.

**Product direction:** 34 launch-target modules, one roadmap entry, and
independent module access. No pricing, checkout, public bot installation
or live billing is enabled in this source build.

## Development status

You can run the dashboard and disconnected bot locally with synthetic data.
Public bot installation and checkout are unavailable in this build.
See the [local module checks](TASKS.md#local-module-checks) for behavior
you can test today and the [build order](#build-order-lock) for the planned rollout.

| Area | What you can verify |
| --- | --- |
| [Bot](apps/bot) | A disconnected bootstrap and [routing tests](docs/compiled-gateway.md) use synthetic Discord events. The live gateway loop is pending. |
| [Worker](apps/worker) | A [configuration compiler](apps/worker/src/runtime_config_compiler.rs) builds per-server plans. The CLI does not start a publisher. |
| [API](apps/api) | The [OpenAPI contract](apps/api/openapi/openapi.yaml) describes the scaffold. Anonymous setup stays blocked. The seven action routes return HTTP 501. |
| [Dashboard](apps/dashboard) | Search the catalogue and try [the local examples](implementation/28-codex-workspace-setup.md#reproduce-checks). Sign-in, saved settings and publishing are pending. |

## How a module reaches a server

```mermaid
flowchart LR
    C["Server selection"] --> E["Module entitlement + configuration"]
    E --> P["Member access and intent"]
    P --> R["Scoped event routing"]
    R --> D["Review / preview"]
    D -. "Live execution not enabled" .-> X["Discord"]
```

This is the current source boundary: every layer must agree before a real action is allowed. The isolated examples exercise these rules without customer payment, real Discord messages or live publishing.

## Dashboard preview

In **Acme Operations**, choose `#announcements` in
[Events](modules/07-events.md#inspect-an-event-destination). Its webhook
alias is available there. Try the same channel in
[Translations & Language Mesh](modules/08-translations-and-language-mesh.md#inspect-a-webhook-destination)
and the alias disappears. Choose `#alerts` to find the translation alias.

You can also [compare welcome and goodbye messages](modules/03-onboarding-welcome-and-goodbye.md#preview-a-welcome-or-goodbye)
or [try the role hierarchy check](modules/04-moderation-and-auto-mod.md#try-the-ban-check-example).
Switch to **Creator Hub** to see the catalogue without a setup snapshot.
Both servers use synthetic data. Nothing is saved or sent to Discord.
The captures below are authentic earlier local build screenshots; they are
not a claim that current active module work or public SaaS is finished.

<picture>
  <source media="(max-width: 640px)" srcset="docs/images/modules-mobile.png">
  <img src="docs/images/modules-desktop.png" width="100%" alt="Acme Operations in the TJARVIS Module Control Centre, with search, status filters and a Translations card marked Attention.">
</picture>

<p align="center">
  <a href="docs/images/modules-desktop.png">Desktop preview</a> ·
  <a href="docs/images/modules-mobile.png">Mobile preview</a>
</p>

## Module catalogue

**35 entries · 34 launch targets · 1 roadmap entry.** These links describe
planned features. Registration alone does not mean a feature is available.

- **[Events](modules/07-events.md)** — Plan recurring events, reminders,
  signups and waitlists around a shared calendar.
- **[Translations & Language Mesh](modules/08-translations-and-language-mesh.md)**
  — Connect channels across languages and keep replies and edits in sync.
- **[Tickets & Transcripts](modules/02-tickets-and-transcripts.md)** — Route
  requests to staff, assign an owner and keep private notes separate.
- **[Moderation & Auto-Mod](modules/04-moderation-and-auto-mod.md)** — Review
  actions with permission and role hierarchy checks.

<details>
<summary><strong>Explore the other 30 launch targets</strong></summary>

**Server setup and automation**

- [Server Management & Automation](modules/01-server-management-and-automation.md)
- [Onboarding, Welcome & Goodbye](modules/03-onboarding-welcome-and-goodbye.md)
- [Utilities](modules/06-utilities.md)
- [Bot Personalizer & Leaderboard](modules/11-bot-personalizer-and-leaderboard.md)
- [Auto-Responder & Triggers](modules/13-auto-responder-and-triggers.md)
- [Sticky Messages](modules/17-sticky-messages.md)
- [Tags & Canned Responses](modules/24-tags-and-canned-responses.md)
- [Thread Management](modules/25-thread-management.md)
- [Dynamic Channel Names](modules/35-dynamic-channel-names.md)

**Trust and staff workflows**

- [Activity & Audit Logging](modules/05-activity-and-audit-logging.md)
- [Verification & Anti-Raid](modules/12-verification-and-anti-raid.md)
- [Suggestions & Community Reports](modules/14-suggestions-and-community-reports.md)
- [Applications & Staff Recruitment](modules/15-applications-and-staff-recruitment.md)
- [Confession & Anonymous Inbox](modules/18-confession-and-anonymous-inbox.md)
- [Trust & Watchlist System](modules/28-trust-and-watchlist-system.md)
- [Role Quiz & Onboarding Questionnaire](modules/31-role-quiz-and-onboarding-questionnaire.md)

**Community and participation**

- [Engagement & Fun](modules/10-engagement-and-fun.md)
- [Booster Perks](modules/16-booster-perks.md)
- [Counting, Trivia & Mini-Games](modules/19-counting-trivia-and-mini-games.md)
- [Voice Features](modules/21-voice-features.md)
- [Community Goals & Milestones](modules/27-community-goals-and-milestones.md)
- [Time Capsule](modules/30-time-capsule.md)
- [Advanced Economy & Mini-Games](modules/33-advanced-economy-and-mini-games.md)
- [Collaborative Story](modules/34-collaborative-story.md)

**Growth and communication**

- [Social Alerts](modules/09-social-alerts.md)
- [Server Analytics & Insights](modules/20-server-analytics-and-insights.md)
- [Invite Tracking & Rewards](modules/22-invite-tracking-and-rewards.md)
- [Bump Reminders](modules/23-bump-reminders.md)
- [Member Spotlight & Server Digest](modules/29-member-spotlight-and-server-digest.md)
- [Cross-Server Alliance Tools](modules/32-cross-server-alliance-tools.md)

</details>

[Music](modules/26-music.md) stays on the [roadmap](architecture/15-roadmap.md).
It has no launch access or playback. The [Rust registry](crates/modules/src/lib.rs)
and [independent launch list](tests/fixtures/catalogue.rs) pin the roster.

## How access works

A server can have a module without every member being allowed to edit it.
A staff member can have permission to publish without the bot having the
Discord capabilities to carry out the action.

1. **Server and module.** The [compiler](docs/access-boundaries.md) requires a
   launch ID, live configuration and one unambiguous active or trial entitlement
   row for that server and module. Missing or conflicting grants leave it locked.
2. **Person and action.** [Access rules](architecture/04-auth-access-rbac.md)
   distinguish viewing, editing and publishing. The [anonymous API](docs/anonymous-api-access.md)
   denies authority. Verified customer linkage and membership are still required.
3. **Bot and event.** The [router](apps/bot/src/gateway/routing.rs) checks the
   server, event subscription and required capabilities before a callback.
   Handlers still need [rate limits and duplicate protection](implementation/04-rate-limit-idempotency-contract.md)
   before sending anything.

The [selective access test](apps/bot/tests/selective_dispatch.rs) changes a
Translations grant in one synthetic server. Utilities keeps receiving events
in both servers. The test uses supplied grants and mock handlers. It processes
no payments or real messages. A standalone wildcard cannot select a server
in the dashboard client or identify a permission recipient.

## Run locally

Use an isolated checkout with no service credentials. These checks need
a recent stable Rust toolchain, Node.js and the pnpm version pinned in
[package.json](apps/dashboard/package.json). The preview was checked with
Rust 1.96.1, Node 24 and pnpm 10.34.10.

**Check the Rust workspace** from the repository root.

```sh
cargo test --locked --workspace --all-features -- --test-threads=1
cargo run --locked -p tjarvis-bot
```

The bot prints a bootstrap summary and exits. The sample READY event
is ignored. No Discord token, customer account or live database is needed.
Run these checks before the dashboard suite so its offline API test has
the Rust dependencies cached.

**Open the dashboard** in a separate shell from the repository root.

```sh
cd apps/dashboard
pnpm install --frozen-lockfile --ignore-scripts
pnpm run typecheck
pnpm run lint
pnpm run test
pnpm run build
pnpm run start --hostname 127.0.0.1 --port 3000
```

Visit [localhost on port 3000](http://127.0.0.1:3000) and select a sample
server, then open **Modules**. Try searching for `translations` or
filtering by **Attention**. Stop the local server with **Ctrl+C**.
The initial dependency download needs registry access. With populated
caches, use the offline flags for Cargo and pnpm install. See the
[workspace guide](implementation/28-codex-workspace-setup.md#reproduce-checks)
for the separate browser checks.

<details>
<summary>Which build do the screenshots show?</summary>

Both images show the same local Next.js build at 1440×960 and 390×844.
The original dashboard tree was `76d7a8828f5d914db116d9030492f9afd3ea27b1`.
The build of `4d7fa80b5ef69f280949050bff6d43f5c6268585` reproduced both
PNG files byte for byte. Use `git rev-parse HEAD:apps/dashboard` to
identify your checkout.
The [browser tests](apps/dashboard/tests/dashboard-guild-smoke.cjs)
also exercise a small phone and tablet, keyboard navigation, server
switching and access to the correct setup details.

</details>

## Build order lock

The [architecture pack](ARCHITECTURE-PACK.md#build-order-lock) puts shared
services first. The first eight modules have local checks for audit
logging, tickets, moderation and onboarding, then events, translations,
verification and auto-response. Each module has its own [specification](modules/), branch,
review and [acceptance checklist](implementation/15-module-acceptance-checklist.md).

[Architecture](architecture/01-platform-architecture.md) ·
[Development guide](implementation/28-codex-workspace-setup.md) ·
[Testing strategy](implementation/09-test-strategy.md) ·
[Contributor instructions](AGENTS.md) ·
[Project skills](skills/README.md)

## Copyright and licensing

TJARVIS V4 original source and documentation owned by TJX are all rights reserved. Public GitHub visibility is not an open-source or commercial-use license. See [the copyright notice](LICENSE.md); third-party materials remain under their own applicable terms.
