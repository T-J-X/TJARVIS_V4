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
