# 02 — Competitor gap analysis

## How to read the evidence

Reviewed 29 December 2026. Start with the [local acceptance board](../TASKS.md#local-module-checks)
for every launch module and the [registry](../crates/modules/src/lib.rs) for labels.
The comparisons below use official public documentation. The original comparison
used Sesh and Apollo as specialist references. A distinct Discord product
called EventsBot still needs a verified official link. Do not attribute
either specialist's behavior to it.

V4 evidence covers isolated Rust checks, synthetic worker and bot routes,
or a local browser preview. Each link identifies the scope. None
demonstrates a live deployment or commercial parity.

**Access defaults.** The 35 entries include 23 Free, ten Mixed and one Pro
launch entry, plus Music on the roadmap. The [worker](../docs/access-boundaries.md#compiler)
requires a live module setting and a single eligible entitlement even for
Free. A missing or ambiguous grant keeps the module locked. The
[Access fixture](../apps/dashboard/tests/server-access.test.cjs) separates
activation from inclusion. Events is enabled and included, Translations
is disabled and included, and Trust is disabled and locked in one sample.
The second server has no decisions. No label, founder chip or client
parameter is authority. Resolve [brief differences](../TASKS.md#catalogue-differences-to-resolve)
and customer identity separately.

## Events Studio and mesh

| Capability and public reference | V4 evidence | Remaining acceptance |
| --- | --- | --- |
| **Recurrence and local time.** [Sesh][sesh] can repeat at a local clock time through daylight saving. | The [UTC planner](../crates/modules/tests/event_recurrence.rs) covers daily and weekly rules, intervals, weekday lists and counts. The [browser workshop](../apps/dashboard/tests/event-series.test.cjs) keeps the event's local clock and elapsed duration across transitions. A skipped or repeated start [clears the preview](../apps/dashboard/tests/event-series.cjs). | Rust expansion still requires UTC. Local-zone worker rules, saved exceptions and detached instances remain open. |
| **Conflict checks.** V4 scheduling diagnostic. | [Two authorized schedules](../crates/modules/tests/event_conflicts.rs) can show their first overlap. Missing ends withhold the result. An empty window differs from disjoint intervals. | Wire this diagnostic to two fresh private reads. It says nothing about venue or member availability outside the selected starts. |
| **Editing and permissions.** [Apollo creation][create] can be limited by role. [Editing][edit] distinguishes creators and server managers. | [Two reset slots](../apps/bot/tests/fixtures/event_reset_slots.rs) keep separate rosters and reminders through edits and cancellation. [Scheduled links](../apps/bot/tests/fixtures/event_reference_sync.rs) are checked after sync. | Verify authenticated V4 edit, cancel and publish decisions separately. Persist the revision and invalidate old jobs. |
| **RSVP and eligibility.** [Apollo Premium][eligibility] supports role restrictions on events and signup choices. | [Existing responses](../crates/modules/tests/event_rsvp_change.rs) require current access and exact eligibility evidence. Reading private totals requires its own check. | Decide eligibility from trusted sources. Add first signup and an atomic conditional update. |
| **Capacity and queue.** [Sesh][sesh] describes per-choice limits and promotion when space opens. | [Waitlist comparison](../crates/modules/tests/event_waitlist.rs) distinguishes a recorded promotion from an unmatched entry. | Settle seat and queue policy. Prove one seat cannot be claimed twice under concurrency before promoting anyone. |
| **Reminders.** [Apollo][remind] defaults to 15 minutes, with one reminder on Free and up to five on Premium. | The [workshop](../modules/07-events.md#compare-reminder-times) selects one lead from 24 hours, one hour, 15 minutes or the start. [Retries](../apps/bot/tests/fixtures/event_reminder_retry.rs) recheck the channel and due instant. | Store actual choices, validate recipient preferences, reserve delivery once and reject stale completion. |
| **Templates and duplication.** [Sesh][sesh] supports reusable event settings. | Five [workshop views](../modules/07-events.md#explore-an-event) show a synthetic example. A reusable signup template remains open. | Define the copyable fields, recheck restricted destinations and exclude identities, grants, RSVPs and delivery history. |
| **Cross-language events.** [V4 mesh brief](../source/discord-bot-modules-requirements.md). | [Reset routing](../modules/07-events.md#check-two-teams-around-reset) checks target selection, UTC instants and Discord tokens independently. [Reply checks](../crates/modules/tests/translation_replies.rs) require the exact current parent copy in each destination. | Preserve timestamps through actual rendering, validate mention policy, opt-outs and destination permissions. No provider or posting is exercised. |
| **Translation directions.** V4 requires selective channel pairs and fan-out. | [Route evidence](../apps/bot/tests/fixtures/receipt_route.rs) checks the grant and alias before a reported source. [Mesh display](../crates/modules/tests/mesh_display.rs) isolates each selected alias and direction. | Verify provider discovery and quotas. Resolve mesh retry identity before enabling delivery or mirrored actions. |

## Guild pages and onboarding

| Capability and public reference | V4 evidence | Remaining acceptance |
| --- | --- | --- |
| **Public guild page · planned paid capability.** MEE6 documents a [public XP leaderboard][public-board] with an optional Premium join button. That source does not establish a general onboarding page. | The [test-only page](../apps/bot/tests/guild_landing_preview.rs) previews names, colours, welcome text, image descriptions, step links and role or verification guidance. Admin confirmation and paid coverage are separate checks. | Review the [proposal](../docs/adr/2026-12-29-public-guild-pages.md) before registering a new module. Real admin identity, entitlement resolution, approved media, publication, withdrawal and anonymous serving remain open. |
| **Welcome and roles.** Carl-bot documents [channel or DM greetings][carl-greetings] and [automatic roles and reaction-role modes][carl-roles]. | [Welcome checks](../apps/bot/tests/fixtures/welcome_join.rs) recheck membership and permissions. The page fixture shows guidance only. | Keep role assignment and verification behind their own checks. Never transfer either authority to a public visitor. |

## Moderation, automation and member workflows

| Capability and public reference | V4 evidence | Remaining acceptance |
| --- | --- | --- |
| **Moderation · Mixed.** MEE6 documents Premium [moderator commands][commands] and [word filters][words] with role and channel exceptions. | [Ban preflight](../crates/modules/tests/moderation_ban.rs) and [retry comparison](../crates/modules/tests/ban_retry.rs) are offline. [Auto-Mod dispatch](../apps/bot/tests/fixtures/automod_dispatch.rs) checks content access. [Private infraction review](../crates/modules/tests/infraction_window.rs) separates observed points by expiry. | Confirm policy at exact time boundaries before applying thresholds. Evaluate rules and exceptions. Require current hierarchy, a case record, a retry guard and audit evidence before any action. |
| **Automation.** [MEE6 Utilities][utilities] describes message, reaction and role triggers. [Command-based role grants][grant] require Premium. | [Literal rules](../apps/bot/tests/fixtures/trigger_check.rs) and [channel scope](../apps/bot/tests/fixtures/responder_channel.rs) cover a subset of message triggers. Auto-Responder is Free in the registry. | Exercise each trigger through its own binding. Keep cooldowns and action permissions independent of matching. |
| **Onboarding · Free.** [MEE6 welcome roles][welcome] require Premium and an appropriate role hierarchy. | [Welcome joins](../apps/bot/tests/fixtures/welcome_join.rs) and [delayed role checks](../modules/03-onboarding-welcome-and-goodbye.md#delayed-welcome-roles) use synthetic membership evidence. A [rejoin check](../apps/bot/src/onboarding/retry.rs) rejects the old membership. | Apply these checks when real jobs are scheduled and again before performing the role change. |
| **Staff logs · Free.** [MEE6 moderation][management] describes private channel notifications. | [Audit destination](../apps/bot/tests/fixtures/audit_destination.rs) rechecks the original staff channel after changes. No Audit callback is routed. | Confirm private access, current evidence and permitted retention before routing or delivering a notification. |
| **Tickets · Mixed.** [V4 ticket brief](../modules/02-tickets-and-transcripts.md). | [Panel intake](../apps/bot/tests/fixtures/ticket_intake.rs) checks the original post, member and form. [Staff claims](../apps/bot/tests/fixtures/ticket_claim.rs) have separate checks. | Authenticate components and reserve both intake keys atomically. Keep transcript access and retention separately authorized. |

## Further comparisons

Dyno, YAGPDB and Ticket Tool remain research leads from the
original brief. Validate their current documentation before using them
to prioritize rules, role assignment, staff workflows or transcripts.
Keep the [builder scorecard](03-module-pricing-and-builder-scorecard.md)
as design input. Product decisions and commercial access require owner
review.

[sesh]: https://sesh.fyi/manual/
[create]: https://docs.apollo.fyi/creating_events
[edit]: https://docs.apollo.fyi/modifying_events
[eligibility]: https://docs.apollo.fyi/signup_restrictions
[remind]: https://docs.apollo.fyi/reminders
[commands]: https://help.mee6.xyz/en/articles/615175-how-to-ban-kick-or-mute-with-mee6
[words]: https://help.mee6.xyz/en/articles/615177-how-to-automatically-remove-bad-words-with-mee6
[utilities]: https://mee6.xyz/en/plugins/utilities
[grant]: https://help.mee6.xyz/en/articles/615134-how-can-users-gain-roles-from-custom-commands
[welcome]: https://help.mee6.xyz/en/articles/615145-how-to-give-a-role-to-new-members-welcome-role
[management]: https://mee6.xyz/en/plugins/management
[public-board]: https://help.mee6.xyz/en/articles/616232-how-to-make-your-mee6-leaderboard-public
[carl-greetings]: https://docs.carl.gg/greetings.md
[carl-roles]: https://docs.carl.gg/roles.md
