# V4 work queue

Use `main` in the private `T-J-X/TJARVIS_V4` repository as the source of
truth. On 2026-12-28 the verified signed parent was
`0216a88a97718c8aafd184cf032cea02e531a64d` with tree
`f3239b103e82eeba400a128714e976002799636d`. Recheck the head and open
reviews before editing or signing. Queued changes can advance independently.

## Foundation review

The signed foundation and the pending branches have different coverage.
This board links local checks for all 34 launch IDs. Confirm that the
selected checkout contains each test before running it. A local pass
does not establish acceptance, deployment or customer availability.

| Area | Review evidence |
| --- | --- |
| Access | Retain [selective access](docs/access-boundaries.md), [anonymous API](docs/anonymous-api-access.md) and [compiled routing](docs/compiled-gateway.md) safeguards. |
| Modules | [Worker-to-bot tests](docs/catalogue-routing-tests.md) cover all 35 entries. A mock callback verifies routing only. Audit and Bump Reminders have no supported Discord wire. Music stays on the roadmap. |
| Dashboard | Run `pnpm --dir apps/dashboard run test` with a populated Cargo cache, then `test:guild-scope` and `test:admin-access` on one loopback build. Unknown servers stop and platform administration shows no records. |
| API | Compare the catalogue with all 35 manifest entries. The dashboard suite checks 11 anonymous reads and seven blocked actions. A wildcard guild must stop before transport on all 15 guild routes. |
| Gateway | Check [raw payload identifiers](docs/gateway-normalization.md#raw-payload-identifiers), [message content](docs/gateway-normalization.md#message-content) and [thread metadata](docs/gateway-normalization.md#thread-metadata) with `gateway_duplicate_scope` and `compiled_scope`, then `shard_frames`, `shard_routing` and `reconnect_policy`. Review the two shard API return types before upgrading callers. |
| Sync | Use `incremental_sync` to check scheduled event deletion and conflicting guild keys. Refreshing an index must not subscribe a module. |
| Webhooks | Check [alias scope](docs/webhook-projection.md) separately from an exact delivery target. Use synthetic identifiers without sending a message. |

## Next bounded tasks

- **Integration.** Recheck the signed parent and candidate trees. Run
  the [workspace checks](implementation/28-codex-workspace-setup.md#reproduce-checks)
  in a fresh build directory, followed by the applicable browser suites.
  Verify the README images against the rendered preview if the dashboard changes.
- **Access.** Recheck a synthetic Translations receipt and its revocation
  alongside independent permission decisions and Utilities dispatch.
  Use the [receipt and routing checks](docs/access-boundaries.md).
  Confirm each filtered command ran tests. Keep receipt validity separate
  from customer authentication and invalidation of cached plans.
- **Owner decisions.** Resolve [customer linkage and grant inputs](docs/access-boundaries.md#remaining-decisions)
  before enabling real access. The Events catalogue and dashboard preview
  disagree on a commercial label. Neither label grants access. Absent
  or ambiguous grants stay locked.
- **Module work.** Follow the [locked build order](README.md#build-order-lock).
  Preserve the first eight checks below. The next private review fixture
  should distinguish interaction replay from two attempts to open one
  application review. Invite checks need observations on either side of
  the selected join. Keep actions disabled until their platform
  prerequisites and reviews are complete.
  Complete one [acceptance checklist](implementation/15-module-acceptance-checklist.md)
  per module. Keep unapproved wire mappings out of dispatch.

## Local module checks

Each link includes the test commands and remaining acceptance work.
These offline slices use synthetic inputs and leave live operations disabled.

| Module | What the slice checks |
| --- | --- |
| [Activity and Audit Logging](modules/05-activity-and-audit-logging.md#local-acceptance--staff-notification-examples) | Notification examples, anonymous history isolation and [staff channel privacy](modules/05-activity-and-audit-logging.md#recheck-the-staff-channel) |
| [Tickets](modules/02-tickets-and-transcripts.md#local-acceptance--panel-intake) | Panel binding, duplicate interactions, [required fields](modules/02-tickets-and-transcripts.md#required-fields-on-a-selected-form) and [staff claims](modules/02-tickets-and-transcripts.md#staff-claim-preview) |
| [Moderation](modules/04-moderation-and-auto-mod.md#local-acceptance--ban-case-checks) | Ban checks, [private case links](modules/04-moderation-and-auto-mod.md#private-case-links) and [message-specific read permission](modules/04-moderation-and-auto-mod.md#custom-auto-mod-content-readiness) |
| [Onboarding](modules/03-onboarding-welcome-and-goodbye.md#local-acceptance--welcome-role-health) | [Welcome channels](modules/03-onboarding-welcome-and-goodbye.md#welcome-and-goodbye-channels), intent, hierarchy and [initial and delayed role checks](modules/03-onboarding-welcome-and-goodbye.md#delayed-welcome-roles) |
| [Events](modules/07-events.md#local-acceptance--reminder-selection) | Reminder timing, [occurrence channels](modules/07-events.md#channels-for-scheduled-occurrences) and [private signup counts](modules/07-events.md#private-signup-counts) |
| [Translations](modules/08-translations-and-language-mesh.md#local-acceptance--automatic-mesh-destinations) | Mesh destinations, echo suppression, [route overlap](modules/08-translations-and-language-mesh.md#single-direction-route-preview) and [recorded copies](modules/08-translations-and-language-mesh.md#recorded-copy-selection) |
| [Verification](modules/12-verification-and-anti-raid.md#local-acceptance--join-rate) | Exact join window, guild threshold, member intent and [verified role preflight](modules/12-verification-and-anti-raid.md#verified-role-preflight) |
| [Auto-Responder](modules/13-auto-responder-and-triggers.md#local-acceptance--grouped-literal-triggers) | Literal rules and mandatory [DM and delete cooldown evidence](modules/13-auto-responder-and-triggers.md#dm-and-delete-cooldowns) before content access |
| [Applications](modules/15-applications-and-staff-recruitment.md#local-acceptance--private-review) | Private review destination, matching applicant and interaction replay |
| [Invite Tracking](modules/22-invite-tracking-and-rewards.md#local-acceptance--invite-usage) | One join, two guild snapshots and a single usage increase |
| [Trust and Watchlist](modules/28-trust-and-watchlist-system.md#local-acceptance--restricted-watchlist-check) | Current reviewer authority before a private member lookup |
| [Cross-Server Alliance](modules/32-cross-server-alliance-tools.md#local-acceptance--relay-consent) | Bilateral relay consent, revocation and emergency stops |
| [Advanced Economy](modules/33-advanced-economy-and-mini-games.md#local-acceptance--simulated-server-currency) | Wallet scope, balance bounds and duplicate transaction keys |
| [Dynamic Channel Names](modules/35-dynamic-channel-names.md#local-acceptance--rename-cadence) | Elapsed time, unchanged names and per-window duplicate keys |
| [Bot Personalizer](modules/11-bot-personalizer-and-leaderboard.md#local-acceptance--leaderboard-link) | Exact leaderboard link after a rename or reassignment |
| [Sticky Messages](modules/17-sticky-messages.md#local-acceptance--repost-window) | Due reposts, pause state, duplicate windows and bot echoes |
| [Booster Perks](modules/16-booster-perks.md#local-acceptance--boost-transitions) | Direct member observations, intent and state changes |
| [Server Analytics](modules/20-server-analytics-and-insights.md#local-acceptance--message-count) | Distinct messages in one complete guild batch |
| [Voice Features](modules/21-voice-features.md#local-acceptance--voice-observations) | Session continuity, explicit departures and cross-guild replay |
| [Thread Management](modules/25-thread-management.md#local-acceptance--thread-index) | Parent and thread visibility, archive state and deletion replay |
| [Suggestions and Community Reports](modules/14-suggestions-and-community-reports.md#local-acceptance--public-suggestion-votes) | Distinct eligible voters on a public suggestion, private targets excluded |
| [Anonymous Inbox](modules/18-confession-and-anonymous-inbox.md#local-acceptance--private-report-match) | Reviewer eligibility before any lookup, with no submitter identity |
| [Member Spotlight and Server Digest](modules/29-member-spotlight-and-server-digest.md#local-acceptance--digest-selection) | Consent, source visibility and audience access on every preview and retry |
| [Time Capsule](modules/30-time-capsule.md#local-acceptance--reveal-eligibility) | Deadline, exact audience, cancellation and retry evidence |
| [Social Alerts](modules/09-social-alerts.md#local-acceptance--feed-boundaries) | Provider reference changes, alias targets and unsupported trigger claims |
| [Engagement and Fun](modules/10-engagement-and-fun.md#local-acceptance--giveaway-entry) | First participation, self-reactions and existing entries |
| [Counting, Trivia and Mini-Games](modules/19-counting-trivia-and-mini-games.md#local-acceptance--counting-turns) | Accepted turns in one ordered session, redacted input and retries |
| [Tags and Canned Responses](modules/24-tags-and-canned-responses.md#local-acceptance--tag-resolution) | Current role access before a lookup of one live tag revision |
| [Bump Reminders](modules/23-bump-reminders.md#local-acceptance--reminder-attempts) | Reminder cooldown, cancellation and role visibility after rate limiting |
| [Community Goals and Milestones](modules/27-community-goals-and-milestones.md#local-acceptance--member-progress) | Member count changes, threshold crossings and rejected replays |
| [Role Quiz and Onboarding Questionnaire](modules/31-role-quiz-and-onboarding-questionnaire.md#local-acceptance--quiz-completion) | Final-answer identity, progress, role hierarchy and interaction replay |
| [Collaborative Story](modules/34-collaborative-story.md#local-acceptance--story-participation) | Distinct participants for one visible, validated chapter revision |
| [Server Management and Automation](modules/01-server-management-and-automation.md#local-acceptance--reaction-role-references) | Per-choice channel and role diagnostics after a server change |
| [Utilities](modules/06-utilities.md#local-acceptance--poll-preview) | Private aggregate poll results, ordered answers and tied leaders |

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
