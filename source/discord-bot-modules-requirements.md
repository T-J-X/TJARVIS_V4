# Discord Bot Modules — Requirements

> **Scope note:** Document intent is to capture the modules wanted for the bot, group related items together, and keep reference links as implementation references. Screenshots and external links are preserved for behavior and layout inspiration — they are not mandatory UI copies unless explicitly approved later.

---

## Module Index

| No. | Module | Scope Summary |
|-----|--------|---------------|
| 01 | Server Management & Automation | Automations, custom commands, reaction roles, invite tracking, counters, and temporary channels. |
| 02 | Tickets & Transcripts | Ticket panel embeds, ticket intro embeds, and deleted ticket transcript retention. |
| 03 | Onboarding, Welcome & Goodbye | Custom onboarding, welcome cards, role assignment, welcome messages, and goodbye messages. |
| 04 | Moderation & Auto-Mod | Manual moderation, automated rules, filters, infraction escalation, and advanced mod commands. |
| 05 | Activity & Audit Logging | Private moderator notifications for deleted messages, updates, voice, server, and channel events. |
| 06 | Utilities | Polls, embed messages, search command, channel stats counters, and temporary channels. |
| 07 | Events | Calendar-style events with recurring rules, reminders, signups, waitlists, attendee roles, and event-channel one-liners. |
| 08 | Translations & Language Mesh | LibreTranslate routing, single-route translation, mesh language networks, pagination, previews, and mirrored replies/reactions. |
| 09 | Social Alerts | Alerts for Reddit, Twitch, X, YouTube, RSS, Instagram, TikTok, Bluesky, Kick, and podcasts. |
| 10 | Engagement & Fun | Birthdays, economy/store, giveaways, achievements, starboard, XP, and levels. |
| 11 | Bot Personalizer & Leaderboard | Custom prefix, bot personalization/token workflow, leaderboard vanity URL, and join button. |
| 12 | Verification & Anti-Raid | Join gate (button, reaction, captcha, Q&A), mass-join detection, auto-lockdown, and account age filtering. |
| 13 | Auto-Responder & Triggers | Keyword and pattern triggers with custom responses, conditions, cooldowns, and variable support. |
| 14 | Suggestions & Community Reports | Member-submitted suggestions with vote tracking and mod review, plus private member reports. |
| 15 | Applications & Staff Recruitment | Custom application forms, submission review workflow, and automated role grant on acceptance. |
| 16 | Booster Perks | Automated perk assignment and removal for server boosters, with milestone rewards and leaderboard. |
| 17 | Sticky Messages | Bot-managed pinned messages that repost automatically when buried by activity. |
| 18 | Confession & Anonymous Inbox | Anonymous member submissions with optional mod review gate and identity audit trail. |
| 19 | Counting, Trivia & Mini-Games | Counting channel, trivia rounds, 8-ball, word scramble, dice, and other lightweight engagement games. |
| 20 | Server Analytics & Insights | Member growth, message activity, peak hours, invite sources, and module usage statistics. |
| 21 | Voice Features | Temporary voice channels, voice XP, voice activity logging, and session tracking. |
| 22 | Invite Tracking & Rewards | Per-invite tracking, fake invite detection, milestone role rewards, and invite leaderboard. |
| 23 | Bump Reminders | Automated bump reminders for listing sites with leaderboard, streak tracking, and economy integration. |
| 24 | Tags & Canned Responses | Staff-created reusable response snippets triggerable by command with variable and embed support. |
| 25 | Thread Management | Auto-thread creation, archive rules, forum tag automation, and thread index maintenance. |
| 26 | Music | Queue management, multi-source playback, DJ role, vote skip, and playlist support. |
| 27 | Community Goals & Milestones | Server-wide shared objectives with progress tracking, milestone announcements, and completion rewards. |
| 28 | Trust & Watchlist System | Member trust scoring, soft-flag watchlist, and real-time scam link detection. |
| 29 | Member Spotlight & Server Digest | Automated weekly member spotlight and configurable server activity digest. |
| 30 | Time Capsule | Future-dated message reveal — individual or server-wide — with countdown announcements. |
| 31 | Role Quiz & Onboarding Questionnaire | Branching interactive quiz that assigns roles and channels based on member answers. |
| 32 | Cross-Server Alliance Tools | Ban sync, announcement relay, cross-server leaderboards, and alliance partner embeds. |
| 33 | Advanced Economy & Casino | Daily rewards, streaks, coin flip, slots, blackjack, dice duel, and a player marketplace. |
| 34 | Collaborative Story | Community-built story one sentence at a time, with chapters, voting gates, and export. |
| 35 | Dynamic Channel Names | Live-updating channel names driven by member stats, external APIs, or time-based templates. |

---

## Core Server Modules

### Module 01 — Server Management & Automation

**Purpose:** Provide the baseline server-management functions needed to operate and configure the Discord server from the bot/dashboard.

**Required capabilities:**
- Automations
- Custom commands
- Reaction roles
- Invite tracker
- Basic channel stats counters
- Social channel stats counters
- Temporary channels

> **Implementation note:** This module should expose clean configuration screens and predictable permission handling for server admins.

**Reference:** [MEE6 utilities reference](https://mee6.xyz/en/plugins/utilities)

---

### Module 02 — Tickets & Transcripts

**Purpose:** Allow members to open support tickets and allow staff to manage, close, and retain ticket history.

**Required capabilities:**
- Ticketing panel message embeds
- Ticket introduction message embeds
- Deleted ticket transcripts
- Staff-only ticket controls
- Ticket open/close workflow
- Transcript storage and retrieval

> **Implementation note:** Panel and intro messages should be embed-based so they can match the server brand.

---

### Module 03 — Onboarding, Welcome & Goodbye

**Purpose:** Deliver a polished onboarding flow for new members and automated messaging for joins/leaves.

**Required capabilities:**
- Fully custom onboarding
- Welcome messages
- Goodbye messages
- Personalized welcome message
- Custom welcome card
- Rules/topic/event orientation
- Optional role assignment for new users

> **Implementation note:** Use the reference only to understand the expected warmth and flexibility of welcome cards and onboarding copy.

**Reference:** [Welcome & Goodbye reference](https://help.mee6.xyz/en/collections/1400754-welcome-goodbye-plugin)  
**Reference:** [Welcome message tutorial reference](https://mee6.xyz/en/tutorials/how-to-create-and-send-a-welcome-message-on-discord)

---

## Moderation & Safety Modules

### Module 04 — Moderation & Auto-Mod

**Purpose:** Protect the server through manual moderation tools, automated rule checks, infraction tracking, and configurable filters.

**Required capabilities:**
- Manual moderation actions
- Discord Auto-Mod style rules
- Mute/kick/ban escalation rules
- Infraction count thresholds
- Time-window based enforcement
- Bad link filtering
- Insult/bad-word filtering
- Excessive emoji filtering
- All-caps filtering
- Repeated text filtering
- Server invite filtering
- External link filtering
- Excessive spoilers filtering
- Excessive mentions filtering
- Zalgo text filtering

> **Implementation note:** Rules should be configurable by moderators and support warn/delete/mute/kick/ban actions where appropriate.

**Reference:** [MEE6 moderation/management reference](https://mee6.xyz/en/plugins/management)  
**Reference:** [MEE6 moderator wiki reference](https://wiki.mee6.xyz/en/plugins/moderator)  
**Reference:** [Discord Auto Moderation reference](https://discord.com/safety/auto-moderation-in-discord)

#### Advanced Moderation Commands

The bot should include a pre-built command set for moderators:

| Command | Description |
|---------|-------------|
| `!ban` | Ban a user from the server |
| `!tempban` | Temporarily ban a user |
| `!clear` | Delete channel messages |
| `!clear-all-infractions` | Remove all infractions |
| `!infractions` | Display a user's infractions |
| `!kick` | Kick a user from the server |
| `!mute` | Server-mute a user |
| `!tempmute` | Temporarily server-mute a user |
| `!role-info` | Get information about a role |
| `!server-info` | Get information about the server |
| `!slowmode` | Enable/disable slowmode in a channel |
| `!unban` | Unban a user |
| `!unmute` | Unmute a user |
| `!user-info` | Get information about a user |
| `!warn` | Warn a user |

---

## Activity, Logging & Utility Modules

### Module 05 — Activity & Audit Logging

**Purpose:** Notify server staff about important activity and moderation events in a private channel.

**Required capabilities:**
- Private logging channel selection
- Deleted message logs
- Server update logs
- Channel event logs
- Voice event logs
- Moderation event logs
- Staff-readable embed notifications
- Configurable event categories

> **Implementation note:** Logs should be precise, searchable, and readable by authorized moderators only.

---

### Module 06 — Utilities

**Purpose:** Provide general-purpose features that improve server operations and member interaction.

**Required capabilities:**
- Polls
- Embed messages
- Search anything command
- Basic channel stats counters
- Social channel stats counters
- Temporary channels

**Reference:** [MEE6 utilities reference](https://mee6.xyz/en/plugins/utilities)

---

## Events Module

### Module 07 — Events

**Purpose:** Provide a full event-management system with a clean panel, calendar-style controls, recurring schedules, reminders, attendee management, and short event-channel notifications.

**Required capabilities:**
- Nice event panel
- Calendar view
- Modify events
- Delete events
- Permanent recurring events
- Event reminders
- Limited capacity events
- Waitlists
- Signup templates
- Web dashboard
- Event duplication
- Event history
- Auto-archive old events
- Schedule event posts
- Upcoming event digests
- Google Calendar sync
- Private & restricted events
- Assign roles to attendees
- Close signups early
- Add attendees to threads
- Custom signup options
- Custom reminder messages
- Custom event colors
- Event-channel one-liners

> **Implementation note:** This should feel like a dedicated events product, not only a command list. Calendar controls, recurring rules, and concise event-channel posting are core requirements.

**Reference:** [Discord Guild Scheduled Event reference](https://docs.discord.com/developers/resources/guild-scheduled-event)

#### Event-channel one-liners

Events can post short, clean one-line messages into the configured event channel for created, updated, starting-soon, reminder, waitlist, cancellation, and completed states.

> Example: `"Raid Night - Fri 8:00 PM - RSVP open - 7/12 seats filled"`

**Recommended triggers:**

| Trigger | One-line output expectation |
|---------|----------------------------|
| Created | New event name, date/time, RSVP link, capacity if set. |
| Updated | Only the changed fields, so the channel does not get noisy. |
| Reminder | Configurable offsets: 24h, 1h, 15m, starting now. |
| Waitlist | Seat opened, waitlist promoted, signup closed early. |
| Digest | Upcoming events summary, preferably once daily/weekly. |

---

## Translation & Language Network Module

### Module 08 — Translations & Language Mesh

**Purpose:** Translate Discord channels through LibreTranslate using either direct channel-to-channel routes or a multi-language mesh network that can fan messages out across every configured language channel.

**Required capabilities:**
- LibreTranslate endpoint configuration
- Supported-language discovery
- Automatic source-language detection
- Single route: channel A → channel B
- Bidirectional route option
- Mesh mode: many language channels connected together
- Per-route language pair mapping
- Embedded translation preview
- Webhook-native translation preview
- Webhook username/avatar override
- Channel mirroring
- Reply mirroring
- Reaction mirroring
- Edit/delete synchronization
- Attachment and embed handling
- Loop prevention and deduplication
- Translation queue and retry handling
- Translation cache
- Per-channel/user/role opt-outs
- Admin audit logs
- Route list pagination

> **Implementation note:** Webhook-native mode should make translated messages visually resemble the original author by using webhook username/avatar overrides, while still retaining auditability and safe mention controls.

**Reference:** [LibreTranslate documentation](https://docs.libretranslate.com/)  
**Reference:** [LibreTranslate API usage](https://docs.libretranslate.com/guides/api_usage/)  
**Reference:** [LibreTranslate Swagger/API reference](https://libretranslate.com/docs/)  
**Reference:** [Discord webhook reference](https://docs.discord.com/developers/resources/webhook)  
**Reference:** [Discord message/reply reference](https://docs.discord.com/developers/resources/message)

#### Routing model

| Mode | Behavior |
|------|----------|
| Single Route | A focused route such as `#english → #spanish`. Optional bidirectional mode allows `#spanish → #english` without creating a full network. |
| Mesh Network | A configured set of language channels where a message from any node can be translated and mirrored into every other enabled language channel. |
| Pagination | When route cards exceed the panel limit, paginate the list and allow filtering by source, target, language, mode, status, and error state. |
| Loop Guard | Every mirrored message receives a mapping key so translated messages do not get translated again by the same mesh. |

#### Display modes

**Embedded mode** — clearly marked as a bot translation:
```
[Translator Bot]
Original: Alex - #english
Hola equipo, nos vemos en el evento.
```

**Webhook-native mode** — username/avatar override:
```
[Alex]  
Hola equipo, nos vemos en el evento.
```

#### Translations Dashboard layout

The admin panel should present the language network as a visual flow with two tabs: **Single Route** and **Mesh Network**. Both tabs need live previews for embedded mode and webhook-native mode.

**Single Route tab:** source channel → target channel with toggle controls for bidirectional mirror, reply mirror, reaction mirror, and edit/delete sync.

**Mesh Network tab:** CSS/SVG-style nodes and edges showing all language channels connected. Messages fan out to every configured language channel while loop guards prevent retranslation. Route cards paginate when the list grows, with filters for source channel, target channel, language, mode, enabled/disabled, and error state.



> **Native-mode caveat:** Webhook-native rendering can make a translated post look close to the original user by overriding the webhook username and avatar. the next feature again is a check box and it is optional  and server admins can enable/disable it: It can still expose a subtle translated/audit indicator somewhere in the dashboard/logs so staff can trace the source message.

---

## Social, Engagement & Personalization Modules

### Module 09 — Social Alerts

**Purpose:** Post alerts when tracked external channels or feeds publish new content.

**Required capabilities:**
- Subreddit alerts
- Twitch account alerts
- X account alerts
- YouTube channel alerts
- RSS feed alerts
- Instagram account alerts
- TikTok account alerts
- Bluesky account alerts
- Kick account alerts
- Podcast alerts

> **Implementation note:** Each source should support account/feed configuration, destination channel selection, and message formatting.

---

### Module 10 — Engagement & Fun

**Purpose:** Increase community engagement through scheduled messages, game-like incentives, rewards, and community highlights.

**Required capabilities:**
- Birthday messages
- Economy plugin
- Economy store items
- Giveaways plugin
- Achievements plugin
- Starboard plugin
- XP and Levels

> **Implementation note:** The economy, achievements, giveaways, starboard, and XP systems should be configurable by admins.

---

### Module 11 — Bot Personalizer & Leaderboard

**Purpose:** Allow the bot and leaderboard experience to match the server brand.

**Required capabilities:**
- Bot Personalizer
- Custom prefix
- Add/change prefix workflow
- Bot Personalizer token workflow
- Leaderboard vanity URL
- Leaderboard join button

> **Implementation note:** Bot token handling must be secure. Never expose or store tokens in plaintext in the UI or logs.

**Reference:** [Bot Personalizer token reference](https://mee6.xyz/en/tutorials/how-to-generate-a-bot-personalizer-token)

---

## Verification & Safety Modules

### Module 12 — Verification & Anti-Raid

**Purpose:** Gate server access behind a verification step and protect the community from coordinated join attacks and bot flooding.

**Required capabilities:**

**Verification gate:**
- Button click verification (simplest, one tap to gain access)
- Reaction-based verification
- Captcha verification (image-based challenge)
- Question and answer verification (custom question, custom accepted answers)
- Multi-step verification (chain multiple methods together)
- Role granted on pass, holding role during gate
- Configurable welcome channel visible before verification, locked channels behind it

**Anti-raid:**
- Mass join detection with configurable threshold and time window
- Auto-lockdown mode — suspends new member access, alerts mods
- Account age filter — automatically reject or quarantine accounts below a minimum age
- Avatar filter — flag accounts with no avatar as higher risk
- Join rate throttle — slow-mode equivalent for the join gate itself
- Raid alert notification to a designated mod channel
- One-click lockdown and one-click lift from the dashboard

> **Implementation note:** Verification and anti-raid are one module but two distinct sub-sections in the dashboard. Admins should be able to enable either independently. The gate configuration should feel like a funnel builder — pick a method, set the role reward, preview the flow.

---

### Module 13 — Auto-Responder & Triggers

**Purpose:** Let the server react automatically to messages, keywords, or patterns — without requiring a command — so staff do not have to repeat themselves and the server feels alive.

**Required capabilities:**
- Keyword trigger — exact match, contains, starts with, ends with, regex
- Response types — plain text, embed, reaction, DM to user, or delete the triggering message
- Multiple responses per trigger with random rotation
- Conditions — channel-scoped, role-gated, cooldown per user or per channel
- Wildcard and variable support — `{user}`, `{channel}`, `{server}` in response text
- Trigger groups — enable or disable a set of triggers together
- Ignore list — specific roles or channels excluded from triggering
- Trigger logging — optional log of what fired and when

> **Implementation note:** This is one of the most-used features on competing bots and one of the most poorly designed. The dashboard UI should present triggers as cards with a clear condition → response layout. Regex support should be optional and clearly marked as advanced.

---

### Module 14 — Suggestions & Community Reports

**Purpose:** Give members a structured, visible way to suggest ideas and report issues, without the chaos of a free-text channel.

**Required capabilities:**

**Suggestions:**
- Members submit via slash command or modal form
- Bot posts to a dedicated suggestions channel as a formatted embed
- Automatic up/down vote reactions added by the bot
- Mod review flow — approve, deny, mark in-progress, mark implemented
- Status update posts back to the original suggestion embed
- Submitter gets a DM notification when status changes
- Optional anonymous submission mode
- Vote threshold alerts — notify mods when a suggestion crosses a vote count

**Reports:**
- Members report another member via slash command, privately
- Report is posted to a private mod-only channel, not visible to the server
- Includes context — message link, reported user, optional description
- Mod can dismiss, escalate to a moderation action, or mark resolved
- Rate limiting to prevent report spam

> **Implementation note:** Suggestions and Reports are two distinct sub-sections within one module toggle. A server might want suggestions but not reports, or vice versa. Both should be independently enableable from the same module card.

---

### Module 15 — Applications & Staff Recruitment

**Purpose:** Allow servers to run structured application processes for mod roles, event organizers, partnerships, or any custom purpose — entirely inside Discord or via the web dashboard.

**Required capabilities:**
- Fully custom application forms with multiple question types — short text, long text, multiple choice, yes/no
- Application trigger — slash command, button click on a panel embed, or reaction
- Submission sent to a private review channel as a formatted embed
- Reviewer controls — accept, deny, waitlist, or request more info directly from the embed
- Applicant receives a DM with the decision and optional custom message
- Application cooldown — prevent re-applying too soon after a denial
- Application status tracking — pending, under review, accepted, denied
- Role granted automatically on acceptance
- Application templates — save and reuse form layouts

> **Implementation note:** The form builder in the dashboard should feel like a lightweight version of a Google Form builder. Question order should be drag-and-drop. The review embed should show all answers in a clean, readable layout without requiring reviewers to leave Discord.

---

### Module 16 — Booster Perks

**Purpose:** Automatically reward server boosters with configurable perks and remove them cleanly when a boost expires, without mod intervention.

**Required capabilities:**
- Role granted automatically on boost start
- Role removed automatically on boost end
- Exclusive channel access tied to booster role
- Custom nickname permission for boosters
- DM thank-you message on boost start, configurable per server
- Booster leaderboard — longest streak, most boosts, active boosters
- Perk stacking — additional rewards for hitting boost milestones (level 1, 2, 3 server)
- Expired booster log — optional record of lapsed boosts for mod awareness

> **Implementation note:** This module should require zero ongoing mod attention once configured. The perk assignment and removal should be fully automated. The thank-you DM template should support variables — `{user}`, `{server}`, `{boost_count}`, `{boost_streak}`.

---

### Module 17 — Sticky Messages

**Purpose:** Keep important information visible at the bottom of high-traffic channels by having the bot automatically repost a pinned message whenever it gets buried by activity.

**Required capabilities:**
- Assign a sticky message to any text channel
- Bot monitors the channel and reposts the sticky when it is no longer the latest message
- Configurable repost delay — avoid spamming during rapid message bursts
- Sticky content supports plain text or full embed
- Multiple stickies per channel with priority ordering
- Sticky pause — temporarily disable without deleting the config
- Sticky log — optional record of repost events

> **Implementation note:** The repost delay is critical. Without it, busy channels will generate hundreds of bot reposts. A minimum delay of 60 seconds with a configurable window up to 24 hours should be the default behaviour.

---

### Module 18 — Confession & Anonymous Inbox

**Purpose:** Give members a safe, anonymous way to share thoughts, questions, or stories — with optional staff review to prevent abuse.

**Required capabilities:**
- Members submit anonymously via slash command or DM to the bot
- Bot posts the confession to a configured public or semi-public channel as a clean embed
- No member identity visible in the post
- Optional mod review queue — submissions held until approved before posting
- Mod rejection with optional reason sent back to submitter anonymously
- Rate limiting per user to prevent flooding
- Report on a confession — members can flag a posted confession for mod review
- Complete mod audit trail — mods with appropriate permissions can reveal submitter identity for serious safety cases

> **Implementation note:** The audit trail reveal should require a high-permission role and should always be logged. The ability to reveal identity must exist for safeguarding purposes but should never be casual or automatic. The UI should make the reveal action deliberately non-trivial.

---

### Module 19 — Counting, Trivia & Mini-Games

**Purpose:** Drive low-effort daily engagement through simple interactive games that encourage members to participate repeatedly.

**Required capabilities:**

**Counting:**
- Designated counting channel — members count sequentially in order
- Bot validates each message and reacts with ✅ or ❌
- Reset on failure with a configurable failure message
- High score tracking — record and announce new records
- Role reward for hitting milestones

**Trivia:**
- Slash command or scheduled trivia rounds
- Category selection — general knowledge, custom server questions, or topic-specific
- Multiple choice or open answer modes
- Timed responses with leaderboard per round
- XP or economy rewards for correct answers
- Custom question packs — admins can upload their own question sets

**Other mini-games:**
- 8-ball — classic yes/no/maybe responses to questions
- Dice roller — configurable dice types
- Coin flip
- Rock paper scissors against the bot or another member
- Word scramble — bot posts a scrambled word, first correct answer wins
- Last-to-post — bot announces a winner after a quiet period

> **Implementation note:** Each game type should be independently enableable within the module. Channels can be scoped per game so trivia does not bleed into general chat. Economy integration should be optional — games can run without it.

---

## Analytics & Insights Modules

### Module 20 — Server Analytics & Insights

**Purpose:** Give server owners and admins a clear picture of how the community is growing, where members are active, and when the server is busiest — without needing a third-party stats bot.

**Required capabilities:**
- Member growth chart — joins and leaves over configurable time ranges
- Message activity by channel — see which channels drive the most conversation
- Peak hours heatmap — day-of-week and hour-of-day activity grid
- Join/leave trends — net growth rate, churn rate
- Command usage statistics — most-used commands, usage over time
- Top members by activity — optional, privacy-aware engagement leaderboard
- Invite source breakdown — which invites are driving the most joins
- Module usage stats — which bot features are actively being used
- Exportable data — CSV export of key metrics for external analysis

> **Implementation note:** All analytics should be opt-in and clearly disclosed to members if any personal data is aggregated. The dashboard view should default to the last 30 days with a date-range picker. Charts should be clean and readable without requiring analytics expertise to interpret.

---

## Voice Modules

### Module 21 — Voice Features

**Purpose:** Extend bot functionality into voice channels with automated management, XP tracking, and member-owned temporary spaces.

**Required capabilities:**

**Temporary voice channels:**
- Designated lobby channel — joining it creates a private voice channel for that user
- Channel deleted automatically when the last member leaves
- Owner controls — creator can rename, set limit, lock, or kick via slash command or bot panel
- Transfer ownership if creator leaves
- Temporary channel naming templates — `{user}'s channel`, `{game}`, custom

**Voice XP:**
- Members earn XP for time spent in voice channels
- Configurable XP rate separate from text XP
- AFK channel exclusion — no XP earned in AFK
- Minimum members threshold — only earn XP if at least one other member is present
- Stage channel support

**Voice activity logging:**
- Who joined, left, moved, muted, deafened — logged to audit channel
- Voice session duration tracking per member
- Voice leaderboard — most time in voice this week/month

> **Implementation note:** Temporary voice channels are one of the most-requested features in community management and are almost universally poorly implemented. The owner controls should be accessible without ever leaving Discord — a slash command like `/vc limit 5` or `/vc rename "Movie Night"` should be enough.

---

## Engagement Modules (Extended)

### Module 22 — Invite Tracking & Rewards

**Purpose:** Track which members are responsible for server growth and reward them automatically for bringing in verified, retained members.

**Required capabilities:**
- Per-invite tracking — every invite link tracked to its creator
- Invite leaderboard — top inviters by count, filterable by time range
- Fake invite detection — leaves within a short window reduce invite count
- Role rewards at invite milestones — 5 invites → Recruiter role, 25 invites → Veteran Recruiter
- XP or economy rewards per successful invite
- Invite lookup — mods can query who invited a specific member
- Invite reset — clear counts for a clean competition start

> **Implementation note:** Invite rewards should only credit the inviter after the invited member has passed verification and remained for a configurable retention window. Rewarding raw joins encourages fake account spam.

---

### Module 23 — Bump Reminders

**Purpose:** Keep the server visible on listing sites by reminding staff or members to bump on schedule, without anyone having to remember.

**Required capabilities:**
- Configurable bump services — Disboard, Discord.me, and others via slash command detection
- Bot detects a successful bump and starts the cooldown timer
- Reminder posted in a configured channel when the cooldown expires
- Optional role ping on reminder
- Bump leaderboard — who has bumped the most this month
- Bump streak tracking — consecutive on-time bumps
- Missed bump alerts — notify mods if the reminder went unacknowledged for too long

> **Implementation note:** Bump reminder bots are ubiquitous but almost always one-trick. Integrating this module with XP and economy means servers can reward bump contributors directly, which encourages members to actually follow through.

---

### Module 24 — Tags & Canned Responses

**Purpose:** Let staff create reusable response snippets that can be triggered instantly with a command, saving repetitive typing in support and general channels.

**Required capabilities:**
- Create, edit, and delete tags via slash command or dashboard
- Trigger via `/tag <name>` or a configurable prefix like `!tag <name>`
- Tag content supports plain text and full embeds
- Tag aliasing — multiple names pointing to the same content
- Role-restricted tags — some tags only triggerable by certain roles
- Tag list command with search/filter
- Tag usage statistics — see which tags are most-used
- Variable support — `{user}`, `{mention}`, `{channel}` inserted at call time
- Tag categories — group related tags for dashboard organization

> **Implementation note:** Tags should also be triggerable from the auto-responder module if both are enabled — a keyword match can fire a tag by name rather than duplicating the content. This keeps management centralized.

---

### Module 25 — Thread Management

**Purpose:** Automate thread creation, lifecycle, and organization in busy servers that use threads for structured discussion.

**Required capabilities:**
- Auto-create threads on new messages in configured channels
- Thread naming templates using message content, author name, or custom prefix
- Auto-archive rules — threads archived after configurable inactivity period
- Thread revival — bot bumps a thread before it would auto-archive if it still has recent activity
- Forum channel management — auto-apply tags based on post content or author role
- Thread index — bot maintains a pinned index message listing active threads
- Thread slow-mode — apply slow-mode to new threads automatically
- Close command — members can request thread closure, mod approves

---

### Module 26 — Music

**Purpose:** Allow members to play music in voice channels directly through the bot without requiring a third-party music bot.

**Required capabilities:**
- Queue management — add, remove, skip, shuffle, loop
- Source support — YouTube, Spotify link resolution, SoundCloud, direct URL
- Volume control
- Now playing display with progress bar
- Playlist support — save and load named playlists
- DJ role — restrict controls to a designated role
- Channel lock — bot only responds in a configured music command channel
- Vote skip — requires a majority of listeners to skip
- Lyrics display via slash command
- 24/7 mode — bot stays in channel even when empty

> **Implementation note:** Music is a commitment — audio streaming infrastructure is meaningfully more complex than message handling. This module should be clearly marked as resource-intensive in the dashboard. Volume normalization and queue fairness per-user are worth prioritizing over exotic sources.

---

## Out-of-the-Box Modules

### Module 27 — Community Goals & Milestones

**Purpose:** Give the whole server a shared objective to work toward together — turning passive membership into collective participation.

**Required capabilities:**
- Admin creates a goal with a name, target count, and tracked metric — members, messages, reactions, invites, voice hours
- Bot tracks progress automatically against the chosen metric
- Progress bar posted in a configured channel, updated on a schedule
- Milestone announcements — bot posts when 25%, 50%, 75%, and 100% are reached
- Goal reward — role, XP, economy payout, or a special announcement on completion
- Multiple simultaneous goals
- Goal history — archive of completed goals with completion date and participation stats
- Member contribution display — optionally show who contributed most to a goal

> **Implementation note:** Goals tap into collective identity. A server working toward 500 members feels different from a server that just passively exists. The progress bar design in the announcement channel should feel celebratory, not clinical.

---

### Module 28 — Trust & Watchlist System

**Purpose:** Give moderators soft surveillance tools that sit below the threshold of a formal moderation action — so patterns can be caught before they escalate.

**Required capabilities:**

**Trust score:**
- New members start with a low trust score that increases with time in server, message count, and verified interactions
- Trust score visible to mods via slash command
- Low-trust members flagged automatically if they trigger certain behaviours — mass mentions, rapid posting, link sharing
- Configurable trust thresholds that trigger automatic actions or alerts

**Watchlist:**
- Mods can soft-flag any member with a reason and expiry date
- Watchlisted member activity generates passive alerts in a private mod channel — messages, joins, channel changes
- No action taken automatically — purely a monitoring tool
- Watchlist visible only to authorized roles
- Flag expiry removes the member from the watchlist automatically

**Scam link detection:**
- Real-time check of posted URLs against known scam and phishing databases
- Auto-delete or flag messages containing matched URLs
- Alert to mod channel with the flagged message and matched database entry
- Configurable response — delete only, delete and warn, delete and mute

> **Implementation note:** The watchlist specifically must never be visible to the member being watched. The trust score should never be gameable in obvious ways — posting spam to farm message count should not increase trust. Message quality signals matter more than quantity.

---

### Module 29 — Member Spotlight & Server Digest

**Purpose:** Surface the human side of the community automatically — celebrating active members and keeping everyone informed of what happened this week.

**Required capabilities:**

**Member spotlight:**
- Weekly automated post highlighting an active member — most messages, most reactions received, or most voice time
- Customizable spotlight embed — includes member avatar, join date, a generated fun fact or stat
- Members can opt out of spotlight selection
- Staff can nominate a specific member to override the automatic pick
- Spotlight role — temporary role given to the spotlight member for the week

**Server digest:**
- Weekly or daily summary posted to a configured channel
- Content — top messages by reactions, new members, milestone events, upcoming events, most active channels
- Digest format configurable — long form embed or short bullet summary
- Optional digest DM to members who want it

> **Implementation note:** The digest is a genuine retention driver. Members who check in once a week and see a digest of what they missed are far more likely to return than members who open a dead channel and leave. The design should feel like a curated newsletter, not a raw data dump.

---

### Module 30 — Time Capsule

**Purpose:** Let members send messages into the future — individually or as a group — to be revealed at a date the server or individual sets.

**Required capabilities:**
- Members submit a message via slash command with a target reveal date
- Bot stores the message and reveals it in a configured channel at the specified time
- Server-wide capsule mode — admin sets a date, members contribute until a deadline, all revealed together
- Individual capsule mode — private, revealed only to the submitter via DM
- Capsule announcement — bot posts a countdown or reminder as the reveal date approaches
- Edit window — members can update their capsule submission up until a lock date
- Anonymous capsule option — name not revealed with the message

> **Implementation note:** Time capsules work best as server events, not just individual novelties. A "New Year capsule" where the whole server writes notes in December and they all drop on January 1st is a concrete use case that drives event-like participation without requiring mod planning.

---

### Module 31 — Role Quiz & Onboarding Questionnaire

**Purpose:** Replace static role assignment with an interactive quiz that routes new members to the right channels and roles based on their answers — making onboarding feel personal without requiring mod attention.

**Required capabilities:**
- Admin builds a multi-step quiz with custom questions and answer options
- Each answer can assign a role, remove a role, or branch to a different next question
- Quiz triggered on join, on button click, or on slash command
- Progress tracked per member — bot remembers where they are if they drop off
- Completion role — a role granted when the quiz is finished
- Results summary posted to a private mod channel optionally
- Re-take allowed or locked per quiz config
- Time limit per question optionally
- Skip option for questions marked as optional

> **Implementation note:** This replaces the common practice of posting a list of react-for-role messages that nobody reads. A guided quiz feels like a product — it communicates that the server is organized and that the roles actually mean something.

---

### Module 32 — Cross-Server Alliance Tools

**Purpose:** Let trusted partner servers share bans, coordinate events, and communicate across server boundaries through the bot — without any third-party integration.

**Required capabilities:**
- Ban sync — share a ban list between allied servers; a ban in one propagates to others in the alliance
- Alliance announcement relay — post an announcement in one server and have it mirrored to partner servers
- Cross-server leaderboard — combined XP or economy rankings across allied servers
- Alliance member registry — track members who are in multiple allied servers
- Partnership embed — a living embed in a designated channel that shows alliance partner servers with invite links and member counts
- Alliance audit log — record of all cross-server actions taken through the system

> **Implementation note:** Ban sync requires explicit opt-in from every server in the alliance and should require a matching alliance code to link. No server should be silently added to a sync group. All propagated bans should be labeled as alliance-synced in the ban reason so they are traceable.

---

### Module 33 — Advanced Economy & Casino

**Purpose:** Extend the economy system with gambling mechanics, a player-to-player marketplace, and timed reward loops that bring members back daily.

**Required capabilities:**

**Daily rewards:**
- `/daily` command — claim a daily currency reward with streak bonuses
- `/weekly` command — larger weekly claim
- Streak protection — one missed day forgiven per week before streak resets

**Gambling:**
- Coin flip — bet currency on heads or tails
- Slots — three-reel slot machine with configurable symbol payouts
- Blackjack — playable against the bot
- Dice duel — challenge another member, winner takes the pot
- Configurable house edge per game
- Gambling channel lock — restrict games to a specific channel
- Loss limit — configurable max loss per day per member

**Marketplace:**
- Members list economy items for sale to other members
- Buy, sell, and offer system
- Market history — price trends for traded items
- Admin-minted limited edition items with artificial scarcity

> **Implementation note:** Gambling features must be behind a clear admin opt-in with an explicit acknowledgment that these are simulated games with no real-money value. Every gambling command should include a reminder that it is server currency only. All games should be provably fair — seed-based randomness with verifiable outcomes.

---

### Module 34 — Collaborative Story

**Purpose:** Let the whole community build a living story together, one message at a time — a creative engagement format that has no direct equivalent on any major bot.

**Required capabilities:**
- Admin starts a story with a title and opening sentence in a designated channel
- Members add one sentence per turn via bot command, not raw message
- Bot validates the contribution — minimum and maximum word count, no duplicate consecutive contributors
- Cooldown between contributions per member
- Bot maintains the full story text and posts a compiled version on request
- Chapter system — admin can close a chapter and start a new one, archiving the previous
- Story export — generate the full story as a formatted text file
- Voting on contributions — optionally require a reaction threshold before a sentence is added to the canon
- Hall of fame — highlight the most-reacted contributions

> **Implementation note:** The key design decision is enforcement versus creativity. Too strict and it kills momentum, too loose and it devolves into spam. The minimum/maximum word count per contribution with a per-user cooldown is the right balance. The voting gate is optional because it suits structured communities more than casual ones.

---

### Module 35 — Dynamic Channel Names

**Purpose:** Keep voice and text channel names updated automatically to reflect live data — server stats, game status, weather, crypto prices, or any external feed.

**Required capabilities:**
- Channel name templates using live data sources:
  - Member count — `Members: {count}`
  - Online count — `Online: {online}`
  - Boost level — `Boost Level: {level}`
  - Custom API endpoint — fetch a value from any JSON endpoint and insert it
  - Time/date — `Updated: {time}`
- Configurable refresh interval — minimum 10 minutes (Discord rate limits channel renames)
- Multiple dynamic channels simultaneously
- Fallback value if the data source is unavailable
- Alert if a channel has not updated in longer than expected

> **Implementation note:** Discord limits channel rename frequency aggressively. The dashboard should display the real update cadence clearly so admins do not expect live-second updates. The custom API endpoint feature is the most powerful option — it opens dynamic channels to any data a server wants to track without requiring custom bot code.

---

## Reference Links (Updated)

| Reference | URL |
|-----------|-----|
| Welcome & Goodbye reference | https://help.mee6.xyz/en/collections/1400754-welcome-goodbye-plugin |
| Welcome message tutorial reference | https://mee6.xyz/en/tutorials/how-to-create-and-send-a-welcome-message-on-discord |
| MEE6 moderation/management reference | https://mee6.xyz/en/plugins/management |
| MEE6 moderator wiki reference | https://wiki.mee6.xyz/en/plugins/moderator |
| Discord Auto Moderation reference | https://discord.com/safety/auto-moderation-in-discord |
| MEE6 utilities reference | https://mee6.xyz/en/plugins/utilities |
| Discord Guild Scheduled Event reference | https://docs.discord.com/developers/resources/guild-scheduled-event |
| LibreTranslate documentation | https://docs.libretranslate.com/ |
| LibreTranslate API usage | https://docs.libretranslate.com/guides/api_usage/ |
| LibreTranslate Swagger/API reference | https://libretranslate.com/docs/ |
| Discord webhook reference | https://docs.discord.com/developers/resources/webhook |
| Discord message/reply reference | https://docs.discord.com/developers/resources/message |
| Bot Personalizer token reference | https://mee6.xyz/en/tutorials/how-to-generate-a-bot-personalizer-token |

---

> **Implementation boundary:** Final implementation should prioritize your bot's own branding, permission model, safety model, and security model. Screenshots above are visual references only; links are implementation references.
