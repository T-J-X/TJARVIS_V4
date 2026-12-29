# Dashboard server selection and scope

This dashboard foundation slice covers read-only synthetic data. The selector
lists two fixtures. Their IDs identify previews and confer no authority. The
API must verify the signed-in customer, guild membership, permissions and
module access before any real data or changes are enabled. See
[Access boundaries](access-boundaries.md).

## Acceptance checklist

- [x] Unknown guilds stop in the layout and each page. A direct document
  returns 404. Client navigation can stream a not-found marker with status
  200. Neither response contains another workspace's preview.
- [x] The selector receives names and IDs only. Desktop and tablet use the
  selector. Mobile uses the server list. Switching both ways updates the
  heading, navigation, founder chip and setup state together.
- [x] Only the first fixture has configuration, setup, permission and metric
  samples. Missing data stays unavailable. Publishing, testing and installation
  remain blocked. Permission warnings are distinct from healthy checks.
- [x] All 35 cards are visible. The 34 launch links preserve the server.
  Unknown modules return 404. Music stays on the roadmap. A known module
  without matching configuration shows an empty state.
- [x] Tab moves through search, the category selector, grid and list
  controls and the status filters. Each status button has a stable name,
  a pressed state and a count for the whole server. Combine a literal
  search with one category and status. The results line announces
  matches, including zero. Clear returns focus to search and keeps the
  chosen layout. Switching servers resets the layout and filters.
- [x] Search for **Free**, **Mixed** or **Paid** to find catalogue
  classes. Both fixtures match the 35 public Axum entries by ID,
  category, launch status and class. These labels describe the
  registry. They grant no access and set no commercial terms.
- [x] The setup summary and its link follow the selected server.
  The header shows a single founder label only for the active sample.
- [x] Events and Translations show only their matching sample aliases and
  the shared alias in the scoped preview. Browsing aliases cannot authorize
  delivery. No test sends a Discord request or performs a write.
- [x] The [Events](../modules/07-events.md#inspect-an-event-destination)
  and [Translations](../modules/08-translations-and-language-mesh.md#inspect-a-webhook-destination)
  examples narrow the list to the exact selected channel. Changing the
  channel clears the alias. Reset and server changes clear both fields.
  A missing fixture has no destination controls in the page or channel
  and alias labels in the streamed response.
- [x] [Moderation](../modules/04-moderation-and-auto-mod.md#try-the-ban-check-example)
  and [Onboarding](../modules/03-onboarding-welcome-and-goodbye.md#preview-a-welcome-or-goodbye)
  keep their disabled status while showing local examples. Switching
  servers removes all choices and sample text. Neither example provides
  an action, saves a draft or uses a member record.

## Compare server access

Open **Access** in the read-only preview. The summary lists only the
decisions that also appear in the [module inspector](#inspect-a-module).
It does not query customer accounts or grant permissions.

- [x] Acme Operations has two included modules, one locked module and 31
  launch modules without access data. Music is outside the count. A
  missing decision cannot be inferred from the server tier or class.
- [x] Open Translations from its row. Check that it remains included
  and disabled. The sample requests Publish, has View and blocks
  publishing. The server health count refers to online members.
- [x] Switch to Creator Hub and reopen **Access**. Its own health counts
  remain visible. It has no module decisions or permission snapshot.
  Check the page and component responses with forged role parameters.
  Bind the click to the first navigation request for that server.
  Check background prefetches separately for private data and errors.
  A partial prefetch can omit the page heading. A navigation must show
  the unavailable state. A later clean response cannot excuse a failure.
- [x] Navigate back by keyboard or touch. Compare the summary with the
  three inspector pages. Check the catalogue and setup links stay within
  the selected server.

Run `node --test tests/server-access.test.cjs` from `apps/dashboard`
and the [loopback suites](#reproduce).

## Inspect a module

The first server has three access examples. Open **Modules**, inspect a
card and check the status, activation and access separately.

| Example | Module | Preview access | What to check |
| --- | --- | --- | --- |
| Events | Enabled | Included | Edit requested and effective. Only the event destination and shared aliases appear. |
| Translations | Disabled | Included | Setup needs attention. Selecting Admin leaves the requested Publish level at an effective View. |
| Trust and Watchlist | Disabled | Locked | The paid class and the server’s Founder label confer no access. No routing form appears. |

Tickets has no access sample. Its separate panel example stays read-only.
The second server has no module status or access sample. Neither server
can open Music for configuration.

- [x] Compare the synthetic server ID, module IDs, activation and lock
  flags with the worker plan. The fixture contains no customer identity,
  grant records or routing instructions.
- [x] Check duplicate, missing, contradictory and foreign records. Keep
  conflicting health details out of the catalogue and inspector.
- [x] Check HTML and streamed responses with self-asserted roles. Keep
  role, channel and alias identifiers out of the controls. A role choice
  affects only the local picker. It cannot change permissions or settings.
- [x] From the scoped back link, tab to **Routing and targets** on
  Events and Translations and follow it to the picker. On the other examples, tab
  directly to the picker when present. Repeat at four viewport sizes.

For the [one-off workshop](../modules/07-events.md#explore-an-event),
compare local inputs with the UTC preview on desktop, tablet and phone.
Double the text size. Check focus after each jump, keep the mobile
navigation clear and verify that an invalid time removes stale output.

For the [series editor](../modules/07-events.md#try-a-series-in-the-workshop),
choose a weekly date, then cycle through the reminder and signup views.
Check the short list of nearby dates where space allows. At 320 pixels
verify the selected date and start time stay above the navigation after
the preview jump at normal text size. With enlarged text, check that
each field and action can scroll fully into view.

With a later date selected, [compare all four reminder times](../modules/07-events.md#compare-reminder-times)
by keyboard and touch. Confirm the selected date does not move. Check
the first reminder in the editor against the selected one in the
preview. Switching servers or resetting restores the 15-minute example.

Replay [the two reset slots](../modules/07-events.md#check-two-teams-around-reset)
in London and New York. Compare the visible UTC and local clocks with the
Discord token for the selected start or reminder. The token uses seconds.
Clear the start or open Signups and verify that no earlier token remains.

For the [language mesh](../modules/08-translations-and-language-mesh.md#follow-a-message-through-the-mesh),
check written outcomes in both the list and the map. Open a missing
route, close it with Escape and check keyboard focus. On a phone check
the map toggle and sheet with touch. A blocked message clears earlier
paths. Changing servers must clear the source and example selections,
including on client navigation with no document reload.

Under [Single route](../modules/08-translations-and-language-mesh.md#preview-a-single-route),
reverse the direction, switch formats and change channels. Verify that
the original test result disappears on any edit. The native preview
requires a fresh alias choice. Check both tabs with touch, arrow keys,
Home and End. Return from the other server and confirm the default
mesh and route drafts are restored together.

Choose **Compare return route**. Check that the German source remains
visible without return format controls or an English destination message.
Select French as the destination
and compare again. Change only the return to Webhook-native. It must
start without a selected alias. Select `global-fallback` and verify that
the English example changes while the French one stays embedded.
At doubled text check both sets of controls and the channel names.
Hide and reopen the comparison, then change servers with it open.
Neither action may restore an earlier return alias.

Open the [candidate sheet](../modules/08-translations-and-language-mesh.md#inspect-a-candidate-message)
for English to German. Verify that it has no test evidence from the
single route. Switch to native, choose the alias and reopen the sheet.
It should start in Embedded. At doubled text check that the message can
scroll without hiding the title or close button. Skip any recorded or
missing destination. Confirm that German to English offers no alias.

Run these checks from the workspace root with the locked dependencies
available, then run the [loopback suites](#reproduce).

```sh
cargo test --offline --locked -p tjarvis-worker --test catalogue_routing dashboard_sample
cargo test --offline --locked -p tjarvis-bot --test event_series_preview
cargo test --offline --locked -p tjarvis-bot --test translation_mesh_preview
cargo test --offline --locked -p tjarvis-bot --test translation_route_preview
pnpm --dir apps/dashboard run test
```

No live permission or entitlement decision is available here. A customer
view still needs authenticated server and module results from the API.

## Platform administration

The [platform policy](../implementation/12-secrets-and-env-contract.md#founderinternal-grants)
requires a platform super administrator for sensitive records. The preview
has no authenticated platform decision. `/admin/founders` and `/admin/grants`
therefore show the same unavailable page without loading any records. No
admin links appear on the public landing page. The synthetic roster, grant
notes and their lookup helpers are removed. A Founder chip and Discord
server administration cannot grant platform access.

- [x] Verify HTML and React Server Component responses for both routes
  with anonymous requests and self-asserted roles. Check the landing page,
  both server choices and the static billing preview.
- [x] Keep the existing server-scoped Founder chip. Provide a way back to
  the server selector without offering a simulated sign-in.

Enabling a real admin view requires a separate trusted backend check before
any data lookup. A placeholder page cannot authorize an action.

## Reproduce

Use an isolated checkout with no service credentials. From `apps/dashboard`,
use the package manager pinned in `package.json` and a compatible Chromium.
Run the server on loopback and the smoke suite in a second shell.

```sh
pnpm install --frozen-lockfile --ignore-scripts
pnpm run typecheck
pnpm run lint
pnpm run build
pnpm run start --hostname 127.0.0.1 --port 3000
```

```sh
CHROMIUM_PATH=/usr/bin/chromium pnpm run test:guild-scope http://127.0.0.1:3000
CHROMIUM_PATH=/usr/bin/chromium pnpm run test:admin-access http://127.0.0.1:3000
```

Omit `CHROMIUM_PATH` when using an existing Playwright Chromium installation.
The test runs desktop, tablet and two phone viewports. It checks rendered
HTML, React Server Component streams and client transitions. It blocks
external browser requests and non-GET requests. After those checks, an
intercepted local GET can retry once on a connection reset. The guard
never follows redirects or retries HTTP error responses. These checks
do not verify physical devices, real authentication, billing, admin
access or Discord.
