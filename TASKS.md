# V4 work queue

Use `main` in `T-J-X/TJARVIS_V4` as the source of truth. On 2026-12-29
the verified signed main was `37389044d293600225000c14fdb4f10c7dd77772`
with tree `66637b06cb77a728e03f18ba5651a2e265d34627`. It includes the
copyright notice, revised README, [mesh provenance](docs/translation-mesh-provenance.md),
reset fixture, two-way route checks and [the reviewed steps through 133](https://github.com/T-J-X/TJARVIS_V4/pull/21).
The [Rust and dashboard checks](https://github.com/T-J-X/TJARVIS_V4/actions/runs/52448803460)
passed on that commit. Its migration check is a placeholder. Recheck the
head and open reviews before editing or signing.
Queued changes can advance independently.

## Foundation review

The signed main contains the reviewed foundation and current bounded
module work. Coverage differs by module. This board links local checks
for all 34 launch IDs. Confirm that the
selected checkout contains each test before running it. A local pass
does not establish acceptance, deployment or customer availability.

| Area | Review evidence |
| --- | --- |
| Access | Retain [selective access](docs/access-boundaries.md), [anonymous API](docs/anonymous-api-access.md) and [compiled routing](docs/compiled-gateway.md) safeguards. |
| Modules | [Worker-to-bot tests](docs/catalogue-routing-tests.md) cover all 35 entries. A mock callback verifies routing only. Audit and Bump Reminders have no supported Discord wire. Music stays on the roadmap. |
| Dashboard | [Compare the inspector with the worker](docs/dashboard-guild-scope.md#inspect-a-module). Run `pnpm --dir apps/dashboard run test` with a populated Cargo cache, then `test:guild-scope` and `test:admin-access` on one loopback build. Unknown servers stop and platform administration shows no records. |
| API | Compare the catalogue with all 35 manifest entries. The dashboard suite checks 11 anonymous reads and seven blocked actions. [Client checks](docs/anonymous-api-access.md#dashboard-response-checks) reject invalid recipients in returned rules. Before transport they block wildcard guilds on 15 routes and wildcard module targets on three actions. |
| Gateway | Check [raw payload identifiers](docs/gateway-normalization.md#raw-payload-identifiers), [message content](docs/gateway-normalization.md#message-content) and [thread metadata](docs/gateway-normalization.md#thread-metadata) with `gateway_duplicate_scope` and `compiled_scope`, then `shard_frames`, `shard_routing` and `reconnect_policy`. Review the two shard API return types before upgrading callers. |
| Dispatch | Recheck [nested actor IDs](docs/gateway-normalization.md#nested-user-and-author-ids) and [interaction message IDs](docs/gateway-normalization.md#interaction-message-source) through compiled handlers. Reject repeated [button fields](docs/gateway-normalization.md#interaction-button-fields) on the original frame. Check the [worker version range](docs/compiled-gateway.md#worker-version-range) before selecting a handler. |
| Sync | Use `incremental_sync` to check scheduled event deletion and conflicting guild keys. [Compare two role checks](docs/catalogue-routing-tests.md#when-the-bots-highest-role-changes) after hierarchy or channel access changes. |
| Webhooks | Check [alias scope](docs/webhook-projection.md) separately from an exact delivery target. Use synthetic identifiers without sending a message. |

## Next bounded tasks

- **Product priority.** Use the existing dashboard to expose or test
  module behavior. Work through the launch checks below with current
  permissions, module grants, cross-module inputs and replay safety.
  Separate durable storage decisions from offline checks. Defer the
  visual redesign until a separate review after module acceptance.
- **Integration.** Recheck the signed parent and candidate trees. Run
  the [workspace checks](implementation/28-codex-workspace-setup.md#reproduce-checks)
  in a fresh build directory, followed by the applicable browser suites.
  Verify the README images against the rendered preview if the dashboard changes.
- **Access.** Run the [recorded copy checks](docs/access-boundaries.md#recorded-native-copies)
  after changes to dispatch or receipt handling. Test fresh plans after
  revocation and at expiry. Check that Utilities keeps its own grant and that
  viewer permissions cannot reactivate Translations. Recheck
  [native route diagnostics](docs/access-boundaries.md#native-route-preview)
  before reading a reported source language. Customer authentication
  and invalidation of cached plans remain separate requirements.
- **Owner decisions.** Resolve [customer linkage and grant inputs](docs/access-boundaries.md#remaining-decisions)
  and the catalogue differences below before enabling real access.
  Absent or ambiguous grants stay locked.
- **Server access.** [Compare the access summary](docs/dashboard-guild-scope.md#compare-server-access)
  with the inspector on both sample servers. A missing decision cannot
  become a grant. Check the requested and effective levels separately.
- **Module work.** Follow the [locked build order](README.md#build-order-lock).
  Retest the [nine example modules](implementation/28-codex-workspace-setup.md#reproduce-checks)
  when switching servers. Include disabled Moderation, welcome and goodbye
  messages and the Events destination picker. Confirm that the
  [five workshop views](modules/07-events.md#explore-an-event) stay separate
  from the picker. Keep actions disabled while prerequisites are open.
  Complete one [acceptance checklist](implementation/15-module-acceptance-checklist.md)
  per module. Keep unapproved wire mappings out of dispatch.

### Flagship acceptance queue

Use the [capability comparison](research/02-competitor-gap-analysis.md)
to check each gap against official references and local evidence.
Update its linked tests and remaining work as a workflow advances.
Keep calendar files, audience-scoped subscriptions and authorized
[Google sync](research/02-competitor-gap-analysis.md#calendars) separate.
Before any provider work, check occurrence identity, timezone exceptions,
revocation and an explicitly approved access scope.

Run `cargo test --locked --offline -p tjarvis-modules --test event_calendar_preview`
for the [proposed iCalendar profile](docs/adr/2026-12-29-events-icalendar.md).
Check each UTC slot against a separately approved UID and current revision.
Keep import and export blocked pending approval. The test reads synthetic
bytes in memory and cannot apply an update.

Use separate branches for each check. Keep test and publish unavailable
until the corresponding identity, permission and delivery gates pass.

1. **[Events](modules/07-events.md#explore-an-event).** The local workshop
   handles one-off schedules and [local or UTC series](modules/07-events.md#try-a-series-in-the-workshop).
   Keep the
   [zone tests](apps/dashboard/tests/event-schedule.test.cjs) and
   [editor checks](apps/dashboard/tests/event-schedule.cjs) green across
   skipped and repeated times and fractional offsets. The
   [reminder check](modules/07-events.md#recheck-a-channel-reminder)
   now pins the target and due instant. Keep payload comparison, atomic
   claims and stale completions with central delivery. Verify the
   [finite and ongoing series](apps/bot/tests/event_series_preview.rs) against
   the [Rust planner](modules/07-events.md#preview-a-recurring-series).
   Limit the preview to the first 12 months even when the rule has no
   final occurrence. Recheck that clearing the option restores the count.
   Compare [four reminder times](modules/07-events.md#compare-reminder-times)
   on a later occurrence. Keep the selected date, event start and
   signups fixed. Leave the stored due time with the worker.
   Replay [both reset slots](modules/07-events.md#check-two-teams-around-reset)
   through the London clock changes. Recheck A’s roster and reminder
   after editing and cancelling B in the worker fixture.
   [Copy the schedule](modules/07-events.md#copy-a-schedule) in the
   browser. Verify separate dates, no inherited signups or channel
   and a fresh workshop after changing servers.
   [Move or cancel one occurrence](modules/07-events.md#move-or-cancel-one-occurrence)
   with a current worker plan and independent editor approval. Preserve
   the rule count and every other start. Recheck after grant removal.
   [Compare two schedules](modules/07-events.md#compare-two-schedules-privately)
   only after both view checks pass. Distinguish missing evidence from
   no visible starts and two visible schedules with no overlap.
   [Preview a first RSVP](modules/07-events.md#preview-your-first-rsvp)
   only with a verified absence for this member. Repeat the request
   after a response appears and reject the second attempt.
   [Change an existing RSVP](modules/07-events.md#preview-a-change-to-your-rsvp)
   using the member's own row. Require separate review access for totals.
   Recheck the previous answer and timestamp before each retry.
   Bind the [member preview](modules/07-events.md#check-rsvp-access-against-the-worker-plan)
   to the current guild and worker version. A missing Events grant must
   stop the lookup even when other modules are active.
   [Preview upcoming starts](modules/07-events.md#preview-upcoming-starts)
   in reverse selection order. Check chronological output and zero
   reads when one occurrence loses visibility.
   [Compare responses with capacity](modules/07-events.md#compare-responses-with-capacity)
   only after separate organizer and private totals checks. Revoke
   each permission and verify that neither read runs.
   [Check an attendee role](modules/07-events.md#check-an-attendee-role)
   with verified attendance and private approval. Test a missing role
   capability, changed hierarchy and withdrawn eligibility separately.
   Check [weekly and daily dates](apps/dashboard/tests/event-series.cjs)
   in the event zone. Withhold every preview when a selected start is
   skipped or repeated. Keep Rust expansion UTC-only. Track worker zone
   support, exceptions, signup eligibility, waitlists and publishing separately
   against the [Events schema](implementation/flagship-schemas/events-schema.md).
2. **[Translation mesh](modules/08-translations-and-language-mesh.md#follow-a-message-through-the-mesh).**
   Keep the [twelve routing cases](apps/bot/tests/translation_mesh_preview.rs)
   aligned with the [Rust channel preview](modules/08-translations-and-language-mesh.md#compare-mesh-channels).
   Keep missing targets unresolved. Verify [language support and test
   results](modules/08-translations-and-language-mesh.md#check-a-language-direction)
   against the selected direction and current draft. Compare the
   [six single routes](apps/bot/tests/translation_route_preview.rs) with
   the [two message formats](modules/08-translations-and-language-mesh.md#preview-a-single-route).
   Check a [reported source](modules/08-translations-and-language-mesh.md#check-a-reported-source-language)
   against its original message. Changing the detected language must
   invalidate prior test evidence. Provider integration stays separate.
   Check [message examples](modules/08-translations-and-language-mesh.md#inspect-a-candidate-message)
   against the [mesh display check](modules/08-translations-and-language-mesh.md#check-a-mesh-display-choice).
   Keep single-route evidence separate. Check
   [both directions](modules/08-translations-and-language-mesh.md#compare-a-return-route)
   against their own language support, destination alias and test results.
   [Compare a mirrored reply](modules/08-translations-and-language-mesh.md#check-a-mirrored-mesh-reply)
   using a fresh worker plan. Drop the grant, change the parent copy
   and remove the alias separately. An unavailable display must withhold
   the comparison even if the parent has changed.
   Check [both event timestamps](modules/08-translations-and-language-mesh.md#preserve-event-and-reminder-times)
   again after a slot moves. Remove each module grant in turn and
   confirm that an Events-only reminder can still run its own checks.
   Recheck [user, role and channel opt-outs](modules/08-translations-and-language-mesh.md#check-mesh-opt-outs)
   before either event text is read. A clear destination must never
   stand in for a blocked sibling.
   Exercise [Compare return route](apps/dashboard/tests/translation-route.cjs)
   on touch and keyboard. Change an endpoint and switch servers with
   the comparison open. Neither alias should follow the draft.
   Resolve how the single alias field maps to two native destinations
   before saving bidirectional routes.
   Before durable retries or metering,
   reconcile the [retry key](implementation/04-rate-limit-idempotency-contract.md)
   with [mesh mappings](implementation/flagship-schemas/translations-schema.md)
   that lack a route ID.

For visual acceptance, use the [inspector checks](docs/dashboard-guild-scope.md#inspect-a-module).
Check the occurrence picker, folded phone controls, route details and focus
return separately from planner correctness. Verify both normal and doubled
text. The [tablet drawer and mobile steps](implementation/27-dashboard-frontend-contract.md#events)
remain open for the full Events builder.

### Planned paid guild pages

Keep this [independent proposal](docs/adr/2026-12-29-public-guild-pages.md)
outside the 35-entry catalogue pending approval. Preserve all 34 launch
IDs and the separate Music roadmap entry. Run
`cargo test --locked --offline -p tjarvis-bot --test guild_landing_registration --test guild_landing_preview`.
Check that the real compiler and permission evaluator reject the unknown
fixture label. Exercise the separate test-only page with two guilds,
explicit confirmation, withdrawn approval and no fallback to draft content.
Check keyboard navigation and 320, 390, 820 and 1440 px widths at default
and doubled text. Keep external links, media serving and publication blocked.

### Identity and optional Module Studio

Keep paid bot personalization separate from leaderboard access.
Run the [owner preview](modules/11-bot-personalizer-and-leaderboard.md#local-acceptance--bot-identity-preview).
Check the same alias across two guilds, stale evidence and fresh
paid coverage without changing the existing leaderboard decision. No account
changes, uploaded credentials or grant changes belong in that check.
For [Module Studio](research/02-competitor-gap-analysis.md#module-studio-acceptance-order),
run the [budget checks](docs/adr/2026-12-29-module-studio.md#proposed-decision)
with mock Luna and Terra inputs. Check duplicate evidence, stale scopes
and exhaustion even if a different guild has spare capacity.
Keep the gallery, simulation, approval and any later publication separate.
Neither proposal adds a launch ID or changes another module's entitlements.

### Catalogue differences to resolve

Compare the [registry](crates/modules/src/lib.rs), [dashboard examples](apps/dashboard/app/lib/dashboard-data.ts)
and [numbered briefs](modules/) before any customer-facing rollout.
These observations describe existing labels. They cannot grant access.

- The read-only dashboard follows the registry for all 35 classes,
  categories and launch states. Check the public Axum response with
  `pnpm --dir apps/dashboard run test` and combine category, status
  and text filters in both layouts with `test:guild-scope`.
  Events (07) now displays `Pro` as confirmed by TJX. Compare the
  [API](apps/api/tests/catalogue_routing.rs) and [server access](apps/dashboard/tests/server-access.test.cjs).
  The sample includes Events and locks Trust even though both show
  `Pro`. Check both guilds and verify the README captures. Keep grants
  and billing independent of the label.
- The registry says `Free` where 14 briefs start their pricing description
  with `Pro` (09, 11, 16, 18, 21, 22, 23, 25, 27, 29, 30, 31, 34, 35).
  Bump Reminders (23) explicitly leaves an alternative open.
- The registry and example disable alias support where 21 briefs say
  `Yes` (05, 06, 10, 11, 12, 13, 14, 16, 17, 19, 21, 22, 23, 24, 25,
  27, 29, 30, 31, 32, 34). Keep alias use subject to platform checks.

## Local module checks

Each link includes the test commands and remaining acceptance work.
These offline slices use synthetic inputs and leave live operations disabled.

| Module | What the slice checks |
| --- | --- |
| [Activity and Audit Logging](modules/05-activity-and-audit-logging.md#local-acceptance--staff-notification-examples) | Notification examples, anonymous history isolation, [recheck the original staff channel](modules/05-activity-and-audit-logging.md#recheck-the-staff-channel) and [severity counts](modules/05-activity-and-audit-logging.md#count-alias-activity-by-severity) |
| [Tickets](modules/02-tickets-and-transcripts.md#local-acceptance--panel-intake) | [Posted button identity](modules/02-tickets-and-transcripts.md#reject-clicks-on-a-replaced-panel), duplicate interactions, [required fields](modules/02-tickets-and-transcripts.md#required-fields-on-a-selected-form), separate [claim](modules/02-tickets-and-transcripts.md#staff-claim-preview) and [close](modules/02-tickets-and-transcripts.md#staff-close-preview) decisions and [destination checks](modules/02-tickets-and-transcripts.md#recheck-ticket-destinations) |
| [Moderation](modules/04-moderation-and-auto-mod.md#local-acceptance--ban-case-checks) | Ban checks, [private case links](modules/04-moderation-and-auto-mod.md#private-case-links), [infraction windows](modules/04-moderation-and-auto-mod.md#review-infractions-in-a-time-window), [message-specific read permission](modules/04-moderation-and-auto-mod.md#custom-auto-mod-content-readiness), [literal filter and exemptions](modules/04-moderation-and-auto-mod.md#preview-a-literal-filter), [verified mention counts](modules/04-moderation-and-auto-mod.md#check-a-mention-window) and [retry checks](modules/04-moderation-and-auto-mod.md#compare-a-recorded-ban-on-retry) |
| [Onboarding](modules/03-onboarding-welcome-and-goodbye.md#local-acceptance--welcome-role-health) | [Welcome channels](modules/03-onboarding-welcome-and-goodbye.md#welcome-and-goodbye-channels), intent, hierarchy, [role checks](modules/03-onboarding-welcome-and-goodbye.md#delayed-welcome-roles), [member joins](modules/03-onboarding-welcome-and-goodbye.md#check-a-member-join) and [departure checks after rejoin](modules/03-onboarding-welcome-and-goodbye.md#recheck-a-goodbye-after-a-departure) |
| [Events](modules/07-events.md#local-acceptance--reminder-selection) | Reminder timing, [occurrence channels](modules/07-events.md#channels-for-scheduled-occurrences), [private signup counts](modules/07-events.md#private-signup-counts) and [waitlist records](modules/07-events.md#compare-waitlist-records) |
| [Translations](modules/08-translations-and-language-mesh.md#local-acceptance--automatic-mesh-destinations) | Mesh destinations, [mirrored replies](modules/08-translations-and-language-mesh.md#check-a-mirrored-mesh-reply), echo suppression, [route overlap](modules/08-translations-and-language-mesh.md#single-direction-route-preview), [recorded copies](modules/08-translations-and-language-mesh.md#recorded-copy-selection) and [one-way copies](modules/08-translations-and-language-mesh.md#find-a-recorded-one-way-copy) |
| [Verification](modules/12-verification-and-anti-raid.md#local-acceptance--join-rate) | Exact join window, guild threshold, member intent, [verified role preflight](modules/12-verification-and-anti-raid.md#verified-role-preflight) and [welcome channels](modules/12-verification-and-anti-raid.md#check-the-welcome-channel-before-verification) |
| [Auto-Responder](modules/13-auto-responder-and-triggers.md#local-acceptance--grouped-literal-triggers) | Check [channel exclusions](modules/13-auto-responder-and-triggers.md#restrict-a-literal-rule-to-one-channel) together with [DM and delete cooldowns](modules/13-auto-responder-and-triggers.md#dm-and-delete-cooldowns) on [create and update](apps/bot/tests/fixtures/responder_channel.rs). Count zero content reads on either denial. |
| [Applications](modules/15-applications-and-staff-recruitment.md#local-acceptance--private-review) | Private review destination, matching applicant and separate checks for repeated interactions and submissions |
| [Invite Tracking](modules/22-invite-tracking-and-rewards.md#local-acceptance--invite-usage) | One join between two guild snapshots and a single usage increase |
| [Trust and Watchlist](modules/28-trust-and-watchlist-system.md#local-acceptance--restricted-watchlist-check) | Current reviewer authority before a private member lookup |
| [Cross-Server Alliance](modules/32-cross-server-alliance-tools.md#local-acceptance--relay-consent) | Bilateral relay consent, revocation and emergency stops |
| [Advanced Economy](modules/33-advanced-economy-and-mini-games.md#local-acceptance--simulated-server-currency) | Wallet scope, balance bounds, duplicate transaction keys and [isolated ledger observations](modules/33-advanced-economy-and-mini-games.md#compare-one-simulated-ledger-change) |
| [Dynamic Channel Names](modules/35-dynamic-channel-names.md#local-acceptance--rename-cadence) | [Remaining interval](modules/35-dynamic-channel-names.md#inspect-the-refresh-interval), unchanged names, lost clearance, per-window duplicate keys and [four preview scenarios](modules/35-dynamic-channel-names.md#compare-four-channel-name-examples) |
| [Bot Personalizer](modules/11-bot-personalizer-and-leaderboard.md#local-acceptance--leaderboard-link) | Exact leaderboard link after a rename or reassignment and [separate identity preview](modules/11-bot-personalizer-and-leaderboard.md#local-acceptance--bot-identity-preview) |
| [Sticky Messages](modules/17-sticky-messages.md#local-acceptance--repost-window) | Due reposts, pause state, duplicate windows and bot echoes |
| [Booster Perks](modules/16-booster-perks.md#local-acceptance--boost-transitions) | Direct member observations, intent and state changes |
| [Server Analytics](modules/20-server-analytics-and-insights.md#local-acceptance--message-count) | Distinct messages in one complete guild batch |
| [Voice Features](modules/21-voice-features.md#local-acceptance--voice-observations) | Session continuity, explicit departures and vacant temporary room health |
| [Thread Management](modules/25-thread-management.md#local-acceptance--thread-index) | Parent and thread visibility after revocation or restart, archive state and deletion replay |
| [Suggestions and Community Reports](modules/14-suggestions-and-community-reports.md#local-acceptance--public-suggestion-votes) | Distinct public voters with fresh target and voter checks at review time |
| [Anonymous Inbox](modules/18-confession-and-anonymous-inbox.md#local-acceptance--private-report-match) | Reviewer eligibility before lookup and match lifetime within one private evaluation |
| [Member Spotlight and Server Digest](modules/29-member-spotlight-and-server-digest.md#local-acceptance--digest-selection) | Consent and visibility tied to each attempt, even at identical timestamps |
| [Time Capsule](modules/30-time-capsule.md#local-acceptance--reveal-eligibility) | Private countdown, exact audience, cancellation and separate reveal checks |
| [Social Alerts](modules/09-social-alerts.md#local-acceptance--feed-boundaries) | Current channel access, provider references and exact webhook alias targets |
| [Engagement and Fun](modules/10-engagement-and-fun.md#local-acceptance--giveaway-entry) | Giveaway eligibility, prior entries and reused sequences after a restart |
| [Counting, Trivia and Mini-Games](modules/19-counting-trivia-and-mini-games.md#local-acceptance--counting-turns) | Channel health before reading a message, ordered turns and retries |
| [Tags and Canned Responses](modules/24-tags-and-canned-responses.md#local-acceptance--tag-resolution) | Current role access and retries tied to the original tag and revision |
| [Bump Reminders](modules/23-bump-reminders.md#local-acceptance--reminder-attempts) | Both due time and cooldown expiry constrain a rate-limit reset |
| [Community Goals and Milestones](modules/27-community-goals-and-milestones.md#local-acceptance--member-progress) | Member counts above the target, progress segments and threshold crossings |
| [Role Quiz and Onboarding Questionnaire](modules/31-role-quiz-and-onboarding-questionnaire.md#local-acceptance--quiz-completion) | All configured roles before a choice, then final-answer identity and replay |
| [Collaborative Story](modules/34-collaborative-story.md#local-acceptance--story-participation) | Distinct participants across the exact current set of chapter posts |
| [Server Management and Automation](modules/01-server-management-and-automation.md#refresh-after-a-configuration-change) | Reaction role diagnostics bound to one attempt and ordered set of choices. [Member confirmation](modules/01-server-management-and-automation.md#check-one-member-choice) for the current post and role |
| [Utilities](modules/06-utilities.md#share-of-selections) | Selection shares and tied poll leaders based on exact counts |

## Module assignment and review

This board assigns one distinct owner per entry in the
[numbered module prompt index](codex-prompts/INDEX.md#modules).
The owner name is `owner_` plus the numbered
directory with hyphens changed to underscores. For example, `07-events`
belongs to `owner_07_events`. Keep all 35 assignments. The 34 launch IDs
are pinned in [the independent roster](tests/fixtures/catalogue.rs).
Owner 26 verifies roadmap exclusion only. Read the matching flagship or
high-risk schema before work.

- The coordinator owns authentication, entitlements, billing, tenant scope,
  routing, shared schemas and cross-module tests. Owners report discrepancies
  to the coordinator. They do not change those contracts from a module branch.
- Each owner works on a single branch and PR, or a disjoint set of private
  test inputs during foundation review. Record the spec, relevant event
  cases, observed results and open questions. Keep synthetic cases separate
  from live operations.
- Assign [architecture, security, QA and domain review](implementation/16-codex-agent-operating-model.md#required-pr-reviewers)
  per module. Include UX review for flagship interfaces.
  Schedule small waves within the available slots. For four slots, keep one
  coordinator and use the other three for owners or one owner and two reviewers.
  Reuse reviewers across waves without self-review.
- Record the tested tree, failures, acceptance status and outstanding product
  decisions. Keep changes queued for owner signing while unrelated work proceeds.
  Follow the [workspace guide](implementation/28-codex-workspace-setup.md)
  and [project skills](skills/README.md).
