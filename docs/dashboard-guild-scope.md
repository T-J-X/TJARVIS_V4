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
- [x] Each catalogue filter has a stable name, a separate count with
  singular or plural units, and a pressed state. Tab reaches the first
  filter from search. Space and Enter select filters without moving
  focus. Counts describe each status across the selected server, while
  the results line reflects the current search.
- [x] Events and Translations show only their matching sample aliases and
  the shared alias in the scoped preview. Browsing aliases cannot authorize
  delivery. No test sends a Discord request or performs a write.
- [x] The [translation example](../modules/08-translations-and-language-mesh.md#inspect-a-webhook-destination)
  narrows the list to an exact channel. Reset and server changes clear
  the choice. A missing fixture has no destination controls in the page
  or channel and alias labels in the streamed response.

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
external browser requests and non-GET requests. These checks do not verify
physical devices, real authentication, billing, admin access or Discord.
