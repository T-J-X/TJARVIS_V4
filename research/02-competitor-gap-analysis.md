# 02 — Competitor gap analysis

Reviewed 29 December 2026 against [Apollo][apollo] and its [plans][apollo-plans],
[MEE6 plugins][plugins], [Premium][plans], [creation tools][maker] and [custom bot][custom],
and the [Carl-bot manual][carl]. TJX selected Apollo for Events. [Sesh][sesh] is
a supplementary scheduling reference. A feature listing establishes the
published claim only. A blank cell or icon without text leaves a tier unspecified.

## Read the evidence

| Status | What it establishes in V4 |
| --- | --- |
| Gap | No matching behavior found. A brief, demo switch or route name alone is a gap. |
| Partial | A tested prerequisite exists. The named user workflow still has missing steps. |
| Implemented | The named calculation or decision exists in source and has a focused test. |
| Qualified | The named **offline** path was exercised across components with synthetic inputs and isolation checks. |

The final column stays open even for a qualified preview. No row certifies a
live deployment, customer availability or parity. See [reproduction commands](../implementation/28-codex-workspace-setup.md#reproduce-checks)
and [per-module checks](../TASKS.md#local-module-checks).

**Inventory and access.** The [registry](../crates/modules/src/lib.rs) has
35 entries. The [independent roster](../tests/fixtures/catalogue.rs) pins
34 launch IDs, currently 23 Free, nine Mixed and two Pro. Music (26)
is roadmap-only. IDs do not count staff groups or completed modules.
[Mock dispatch](../apps/bot/tests/catalogue_dispatch.rs) tests routing,
including unsupported inputs. Audit and Bump Reminders have no supported
Discord wire. Mixed does not specify which actions cost money.

The [worker](../docs/access-boundaries.md#compiler) still needs valid
settings, activation and one applicable active or trial entitlement,
including for Free. The [sample dashboard](../apps/dashboard/tests/server-access.test.cjs)
shows Events enabled and included, Translations disabled and included,
and Trust disabled and locked. The second server has no decisions.
Missing or ambiguous evidence cannot grant access. Labels, badges and
client input cannot establish customer or founder identity, independent
Discord permissions or eligibility. See [catalogue differences](../TASKS.md#catalogue-differences-to-resolve).

## Events Studio and mesh

Events (07) is paid by owner direction. Its [brief](../modules/07-events.md)
and [public API](../apps/api/tests/catalogue_routing.rs) agree on Pro.
[Server access](../apps/dashboard/tests/server-access.test.cjs) shows
different decisions for two Pro entries. Translations (08) has its own
Mixed entry. Granting Events must never grant a mesh destination.

[Apollo Free][apollo-plans] lists unlimited events, signup presets, one
active recurring event, one reminder and two months of history.
[Premium][apollo-features] adds custom options and templates, colours,
attendee roles, signup restrictions, cutoff times, thread management,
unlimited recurrence, automatic calendar sync and digests. The [comparison][apollo-plans]
also specifies up to five reminders and unlimited history on Premium.
Premium Pro adds cross-server posting and bot branding. These are
competitor limits, independent of V4.

| Capability and public reference | V4 evidence | Remaining acceptance |
| --- | --- | --- |
| One-click Discord RSVP · [Apollo][apollo] | **Partial.** [First signup](../modules/07-events.md#preview-your-first-rsvp) requires verified absence. [Edits](../apps/bot/tests/fixtures/event_rsvp_access.rs) require the existing answer and update time. Both check the worker plan. | Authenticate the component and commit once against the current occurrence. |
| Custom choices, role restrictions and early close · [Apollo][eligibility] | **Partial.** [First signup](../crates/modules/tests/event_first_signup.rs) checks supplied role eligibility and open status for fixed responses. | Resolve roles, option limits, deadlines and exceptions at click time. |
| Per-option capacity and waitlist promotion · [Apollo][apollo] and [Sesh][sesh] | **Partial.** [Organizer review](../modules/07-events.md#compare-responses-with-capacity) compares Going responses with one occurrence limit. [Queue comparison](../crates/modules/tests/event_waitlist.rs) detects a recorded promotion or unmatched entry. | Define per-option limits and seat allocation. Prove concurrent requests cannot take the same place. |
| Scheduled posting · [Apollo Premium][scheduled] | **Partial.** The [channel check](../apps/bot/tests/fixtures/event_channel_dispatch.rs) and [scheduled link refresh](../apps/bot/tests/fixtures/event_reference_sync.rs) verify references. | Distinguish draft, publication time and event start. Reserve one post and reject stale retries. |
| Daily and weekly local recurrence · [Apollo][apollo] and [Sesh][sesh] | **Implemented for preview.** [Workshop tests](../apps/dashboard/tests/event-series.test.cjs) retain local clock time and elapsed duration. A [gap or fold](../apps/dashboard/tests/event-series.cjs) clears the series. [Rust](../crates/modules/tests/event_recurrence.rs) expands UTC only. | Match local rules in the worker before storing local series. |
| Change or cancel one instance · [Apollo][edit] | **Qualified for offline preview.** [One attached UTC instance](../modules/07-events.md#move-or-cancel-one-occurrence) requires the current worker plan and exact action approval. [Two reset slots](../apps/bot/tests/fixtures/event_reset_slots.rs) keep separate rosters and reminders across edits and the [London clock change](../apps/dashboard/tests/event-reset.test.cjs). | Persist exceptions, reconcile detached instances, invalidate earlier deliveries and distinguish whole-series edits. |
| Creator, manager and restricted audience · [Apollo creation][create], [edits][edit] and [roles][eligibility] | **Partial.** [Private totals](../crates/modules/tests/event_rsvp_change.rs) require separate permission. | Check visibility, create, edit, cancel and publish independently, including revocation. |
| Conflicts · V4 scheduling requirement | **Implemented for two supplied schedules.** [First overlap](../crates/modules/tests/event_conflicts.rs) distinguishes unavailable ends, empty windows and disjoint intervals. | Obtain fresh private reads. No venue or attendee availability is implied. |
| Custom reminders · [Apollo][remind] defaults to 15 minutes | **Partial.** The [editor](../modules/07-events.md#compare-reminder-times) previews a single lead of 24 hours, one hour, 15 minutes or zero. [Retry checks](../apps/bot/tests/fixtures/event_reminder_retry.rs) pin channel and due time. | Save selections, check recipients and content, claim each delivery and reject stale completion. |
| Attendance roles and event threads · [Apollo][attendees] and [Premium][apollo-features] | **Partial.** [Private role check](../modules/07-events.md#check-an-attendee-role) requires independent attendance, eligibility, membership and hierarchy. | Verify attendance at source. Define role assignment and removal, thread membership and per-occurrence retries. |
| Duplication, presets, signup templates and colours · [Apollo plans][apollo-plans] | **Partial.** [Copy a schedule](../modules/07-events.md#copy-a-schedule) locally with independent dates, no destination and no roster. | Persist approved presets and signup templates, support colours and recheck access and destinations on reuse. |
| Cross-server events · [Apollo Premium Pro][apollo-plans] | **Gap.** [Foreign signup counts](../crates/modules/tests/rsvp_check.rs) are rejected. | Define bilateral consent, revocation and audience boundaries before sharing any event or roster. |
| Auto-archive, history search and daily or weekly digests · [Apollo][apollo] and [Premium][apollo-features] | **Partial.** [Private upcoming starts](../modules/07-events.md#preview-upcoming-starts) sort preselected occurrences only after every visibility check passes. Archive and history search remain gaps. | Authorize discovery, retention, archive and history queries. Define digest scheduling, audience checks and delivery. |
| Cross-language slots · [V4 requirements](../source/discord-bot-modules-requirements.md) | **Qualified for synthetic routing.** [Translated reset previews](../modules/08-translations-and-language-mesh.md#preserve-event-and-reminder-times) check [resolved opt-outs](../modules/08-translations-and-language-mesh.md#check-mesh-opt-outs) before reading both timestamps. [Parent-copy checks](../crates/modules/tests/translation_replies.rs) isolate replies. | Resolve live policy and membership, verify provider formatting, mentions and destination rights without leaking the source. |
| Direction, alias and fan-out · V4 mesh | **Partial.** [Receipt routing](../apps/bot/tests/fixtures/receipt_route.rs) checks grant and alias before a reported source. [Compiled reply checks](../apps/bot/tests/fixtures/sku_mesh.rs) require the current language direction and native destination alias before comparing a parent copy. | Authenticate reply evidence and refresh cached plans. Bind validated provider support and quotas. Resolve retry identity and partial failures before delivery. |

### Calendars

| Capability and source | V4 evidence | Remaining acceptance |
| --- | --- | --- |
| Manual or automatic Google Calendar · [Apollo authorization and revocation][google-sync] | **Gap.** Manual connection is listed on Free and automatic sync on Premium. V4 has a [design](../implementation/flagship-schemas/events-schema.md) and a sample switch only. | Require explicit OAuth consent for a specific calendar and the [minimum provider scopes][google-scopes]. Fence retries on disconnect, lost access and deleted events. |
| iCalendar import and export · TJX requirement, [RFC 5545][ical] | **Partial in a test fixture only.** [One UTC occurrence](../crates/modules/tests/event_calendar_preview.rs) round-trips in memory. A separate review checks exact identity, revision and allowed fields. | [Approval pending](../docs/adr/2026-12-29-events-icalendar.md). Define UID ownership, file permissions and handling of changes, time zones and exceptions. Prove client compatibility. |
| Mobile subscriptions · TJX requirement, [Apple][apple] and [Google][android] | **Gap.** Device-local time formatting provides no feed. | Test subscription and withdrawal for one audience. Apple Calendar can subscribe via an ICS link. Google Calendar for Android requires initial subscription in a desktop browser. |

File transfer, a subscribed feed and provider write access are different
operations. The Apollo sources above do not establish its ICS support.

## Moderation, automation and member workflows

The first column shows V4 module numbers and current registry classes. References describe
other products. [MEE6's comparison][plans] explicitly gives the Free and
Premium limits for timed messages and RSS feeds (one versus 100 each),
game updates (three versus 1,000) and ticket panel or introduction embeds
(zero versus ten each). [Carl-bot's manual][carl] identifies paid features
on individual pages. Neither defines V4 grants.

### Access and staff

| Capability and public reference | V4 evidence | Remaining acceptance |
| --- | --- | --- |
| 04 Mixed · [MEE6 Premium commands][commands], [word filters][words], Carl-bot [moderation][carl-mod] and [Auto-Mod][carl-auto] | **Partial.** [Routed literal preview](../modules/04-moderation-and-auto-mod.md#preview-a-literal-filter) checks permission and exemptions before content. [Mention windows](../modules/04-moderation-and-auto-mod.md#check-a-mention-window) compare verified counts with the configured threshold. [Ban preflight](../crates/modules/tests/moderation_ban.rs), [retry comparison](../crates/modules/tests/ban_retry.rs) and [private points](../crates/modules/tests/infraction_window.rs) have isolated checks. | Resolve exemptions and test other filters, purge and thresholds. Require explicit authorized settings, hierarchy, preview, audit and retry controls before action. |
| 05 Free · [private activity notices][management] and [Carl-bot logs][carl-logs] | **Partial.** [Audit checks](../apps/bot/tests/fixtures/audit_destination.rs) pin the original staff channel. | Prove current visibility, permitted fields, retention and an approved callback before delivery. |
| 02 Mixed · [MEE6 ticketing][plugins], panels, introduction and transcript settings [on its plan page][plans] | **Partial.** [Intake](../apps/bot/tests/fixtures/ticket_intake.rs) checks the original post, member and form. Staff need separate [claim and close approvals](../modules/02-tickets-and-transcripts.md#staff-close-preview) on an open, unassigned ticket. | Authenticate interactions, check history and reserve keys atomically. Authorize transcripts and deletion separately. |
| 03 Free · [MEE6 welcome and goodbye][plugins], [Premium newcomer roles][welcome], Carl-bot [greetings][carl-greetings] and [automatic roles][carl-roles] | **Partial.** [Welcome joins](../apps/bot/tests/fixtures/welcome_join.rs) and [delayed roles](../modules/03-onboarding-welcome-and-goodbye.md#delayed-welcome-roles) check the current join. [Goodbye checks](../modules/03-onboarding-welcome-and-goodbye.md#recheck-a-goodbye-after-a-departure) reject a rejoin. | Resolve membership history, recheck hierarchy at execution and qualify channel and DM delivery separately. |
| 12 Mixed · [MEE6 verification][plugins] | **Partial.** [Role preflight](../crates/modules/tests/verified_check.rs) and [welcome checks](../apps/bot/tests/fixtures/verification_welcome.rs) use synthetic evidence. | No verified captcha or access handoff. Prevent stale or reused evidence from unlocking channels. |
| 01 Mixed · [MEE6 reaction roles][plugins] and [Carl-bot role modes][carl-roles] | **Partial.** [Role health](../apps/bot/tests/fixtures/reaction_role_health.rs) detects drift. [Member confirmation](../modules/01-server-management-and-automation.md#check-one-member-choice) pins the post, choice and role to a current review. | Authenticate the reaction, define mode and replay rules, and recheck hierarchy on assignment and removal. |
| 14 Free · [Carl-bot suggestions and decisions][carl-suggestions] | **Partial.** [Public vote counts](../apps/bot/tests/fixtures/suggestion_votes.rs) require current evidence. | Authenticate submissions, staff decisions, updates and private reports separately. |

### Community and rewards

| Capability and public reference | V4 evidence | Remaining acceptance |
| --- | --- | --- |
| 10 Free · [MEE6 levels, XP, ranks, role rewards and achievements][plugins], [Carl-bot Premium levels][carl-levels] | **Gap.** The [brief](../modules/10-engagement-and-fun.md) describes progression. [Server goals](../apps/bot/tests/fixtures/goal_progress.rs) measure a different quantity. | Define eligible activity, deduplication, thresholds, award claims, rank cards and privacy. |
| 22 Free · [MEE6 invite tracking and ranking][plugins] | **Partial.** [One join and one delta](../apps/bot/tests/fixtures/invite_delta.rs) and [early departure](../crates/modules/tests/invite_departure.rs) are checked. | Test ambiguous attribution, fraud, reversal, rankings and durable rewards. |
| 06 Free · [MEE6 polls][plugins] | **Implemented for aggregate results.** [Selection shares and ties](../apps/bot/tests/fixtures/poll_preview.rs) use supplied counts. | Create, receive, deduplicate, close and publish ballots. Selection counts do not identify distinct voters. |
| 10 Free · [MEE6 giveaways][plugins] | **Partial.** [Reaction eligibility](../apps/bot/tests/fixtures/giveaway_entry.rs) checks prior entry and replay. | Resolve the missing intent, reserve entries, audit the draw and prevent duplicate awards. |
| 10 Free · [MEE6 starboards and birthdays][plugins], [Carl-bot star thresholds][carl-stars] | **Gap.** [Engagement brief](../modules/10-engagement-and-fun.md) only. | Recheck source visibility before reposting. Handle birthday consent, deletion and local dates separately. |
| 10 Free and 33 Mixed · [MEE6 economy, coins and shop][plugins] | **Partial.** [Ledger comparison](../crates/modules/tests/economy_ledger.rs) covers isolated simulated balances and key reuse. | No durable transaction, shop or daily claim. Keep server points separate from payments. |
| 19 Free · [Carl-bot games][carl-games] and [MEE6's game gallery][maker] | **Partial.** [Counting turns](../apps/bot/tests/fixtures/counting_turns.rs) check order and retries. | Scope age-appropriate games independently. Exclude gambling from Module Studio. |

### Publishing and utilities

| Capability and public reference | V4 evidence | Remaining acceptance |
| --- | --- | --- |
| 09 Free · [MEE6 social alerts][plugins] and [Carl-bot notifications][carl-notify] | **Partial.** [Channel and alias scope](../crates/webhooks/tests/social_alert_alias.rs) have tests. [RSS and timer inputs](../apps/bot/tests/fixtures/social_triggers.rs) are rejected. | No qualified polling or delivery for Twitch, YouTube, TikTok, X, Bluesky, Instagram, Reddit, Kick, podcasts, game updates or RSS. Check each provider and deduplicate posts separately. |
| 01 Mixed and 24 Free · [custom commands][utilities], [Premium role grants][grant] and [Carl-bot tags][carl-tags] | **Partial.** [Parsed tag metadata](../apps/bot/tests/fixtures/tag_resolution.rs) requires the correct revision and role. | No builder, invocation parser, variable expansion or command execution. Do not infer role authority from a tag. |
| 13 Free and 17 Free · [embeds and emojis][plugins] and [Carl-bot embed editor][carl-embeds] | **Partial for embeds.** [Response type](../crates/modules/src/auto_responder.rs) and [sticky repost eligibility](../apps/bot/tests/fixtures/sticky_repost.rs) are separate checks. | Reusable editing, safe rendering and delivery remain open. **Gap** for custom emoji management. |
| 01 Mixed and 13 Free · [message, reaction and role automation][utilities] and [Carl-bot triggers][carl-tags] | **Partial.** [Message triggers](../apps/bot/tests/fixtures/responder_channel.rs) check both channel scope and current DM or delete cooldown evidence before reading content. | Resolve the applicable history per user or channel, reserve each action atomically and recheck permissions. Bind each additional trigger independently. |
| 23 Free and 30 Free · [timed messages][plans] and [Carl-bot repeating feeds][carl-feeds] | **Partial.** [Bump retries](../apps/bot/tests/fixtures/reminder_attempt.rs) and [private capsule reveals](../apps/bot/tests/fixtures/capsule_reveal.rs) have narrow timing checks. | General reminders, scheduling, atomic claims and notifications are open. |
| 21 Free · [temporary voice channels][plugins] | **Partial.** [Voice observations](../apps/bot/tests/fixtures/voice_observation.rs) check vacancy and permissions. | Add creation, owner controls, session recovery and cleanup under fresh access. |
| 20 Mixed and 35 Free · [server and social statistics channels][plugins] | **Partial.** [Batch message counts](../apps/bot/tests/fixtures/message_batch.rs) and [channel rename previews](../apps/dashboard/tests/channel-rename-preview.cjs) run separately. | Bind an approved metric, rendered template, cadence and rename permission. |
| Search, help and guides · [MEE6 plugins][plugins], [support][support] and [Carl-bot setup][carl-start] | **Gap for member workflows.** [Dashboard checks](../apps/dashboard/tests/dashboard-guild-smoke.cjs) cover a restricted operator checklist. | No qualified search, member-facing guide builder or progress tracking. Keep privileged setup private. |

## Guild pages and onboarding

| Capability and public reference | V4 evidence | Remaining acceptance |
| --- | --- | --- |
| Paid public guild page · TJX direction. MEE6 documents a [public XP leaderboard][public-board] with a Premium join button. | **Partial.** The [test-only page](../apps/bot/tests/guild_landing_preview.rs) previews name, colours, welcome text, descriptions for approved images, local step links and role or verification guidance. Admin confirmation and paid coverage are separate checks. | Review the [proposal](../docs/adr/2026-12-29-public-guild-pages.md). Server-side identity, actual entitlement resolution, owned media, approved external links and widgets, publish, withdrawal and anonymous serving stay blocked. |
| 11 Free · [vanity leaderboard and custom prefix][plans] | **Implemented for link checks.** [Slug reassignment](../apps/bot/tests/fixtures/vanity_route.rs) invalidates an old link. | No hosted standings, custom prefix or join flow. The combined label cannot decide paid personalization rights. |
| Paid **Bot Identity** (working name) · [MEE6 custom bot][custom], [Carl-bot premium personalization][carl-brand] and [Apollo Premium Pro][apollo-plans] | **Partial.** A [test-only owner preview](../apps/bot/tests/bot_identity_preview.rs) checks paid evidence and two fictional names against exact aliases. No real alias is enabled. | Resolve [entitlement scope](../docs/adr/2026-12-29-bot-identity.md) apart from Leaderboard. Name editing, avatar, banner and bio remain open. Prevent impersonation. Credentials, custom runtimes, activity and AI personas are outside this preview. |
| Optional paid **Module Studio** (working name) · [MEE6 creation tools][maker] offer a gallery, simulator, remix and paid activation with [enforced limits][limits]. | **Partial for budgeting.** [Offline bounds](../apps/bot/tests/module_studio_budget.rs) compare Luna alone with a possible Terra retry. The [catalogue](../tests/fixtures/catalogue.rs) has no Studio ID. | Review the [proposal](../docs/adr/2026-12-29-module-studio.md). Generation, gallery, simulation, measured quality, approval and publication remain open. |

### Module Studio acceptance order

1. Model a per-guild budget with **Luna** as default and **Terra** as the
   only fallback candidate. Use mock measurements and bounded arithmetic.
   Record success, quality and resource use separately. Unknown costs,
   missing authority or exhausted budgets stop the attempt. No provider,
   rates, plan, spend or automatic fallback is approved.
2. Offer original gallery examples such as a welcome reply, a weekly
   reading reminder and a cooperative word quiz. Limit proposed actions
   to declarative commands and replies, bounded automations, schedules
   and age-appropriate games. Exclude gambling, arbitrary code, external
   calls, autonomous sanctions and permission changes.
3. Validate in Rust, simulate against isolated guilds, show the exact
   actions and required permissions, then require explicit approval
   for that revision before any publication. Recheck entitlement,
   actor, guild and targets after edits or revocation. Moderation settings
   require their own authorized configuration and preview.

Keep the three proposals independent. A published page cannot confer a
role, entitlement or permission to edit bot identity. A simulated
module must never gain another module's access.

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
[apollo]: https://apollo.fyi/
[apollo-plans]: https://apollo.fyi/premium
[apollo-features]: https://docs.apollo.fyi/premium
[scheduled]: https://docs.apollo.fyi/scheduled_posts
[attendees]: https://docs.apollo.fyi/attendee_roles
[google-sync]: https://docs.apollo.fyi/google_calendar
[ical]: https://www.rfc-editor.org/rfc/rfc5545
[google-scopes]: https://developers.google.com/workspace/calendar/api/auth
[apple]: https://support.apple.com/guide/iphone/use-multiple-calendars-iph3d1110d4/ios
[android]: https://support.google.com/calendar/answer/37100?co=GENIE.Platform%3DAndroid&hl=en
[plugins]: https://mee6.xyz/en/plugins
[plans]: https://mee6.xyz/en/premium?s=products
[maker]: https://mee6.xyz/en/bot-maker
[custom]: https://mee6.xyz/en/custom-bot
[limits]: https://help.mee6.xyz/en/articles/853687-mee6-bot-maker-limits
[support]: https://mee6.xyz/en/tutorials
[carl]: https://docs.carl.gg/#/?id=documentation
[carl-mod]: https://docs.carl.gg/moderation.md
[carl-auto]: https://docs.carl.gg/automod.md
[carl-logs]: https://docs.carl.gg/logging.md
[carl-suggestions]: https://docs.carl.gg/suggestions.md
[carl-levels]: https://docs.carl.gg/levels.md
[carl-stars]: https://docs.carl.gg/starboard.md
[carl-games]: https://docs.carl.gg/games.md
[carl-notify]: https://docs.carl.gg/notifications.md
[carl-tags]: https://docs.carl.gg/tagstriggers.md
[carl-embeds]: https://docs.carl.gg/embeds.md
[carl-feeds]: https://docs.carl.gg/feeds.md
[carl-start]: https://docs.carl.gg/getting-started.md
[carl-brand]: https://docs.carl.gg/personalization.md
