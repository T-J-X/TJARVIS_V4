# Module 35 — Dynamic Channel Names

## Launch status

**Launch**

## Pricing decision

**Pro/lifetime eligible**

## Purpose

Live channel name templates, custom API, time/date, fallback values, rate-limit aware cadence.

## Dashboard treatment

- Module card with brief summary, enabled/disabled state, feature count, and health state.
- Expanded card exposes quick subfeature toggles only.
- `Configure` opens the full module page when the module has meaningful setup depth.
- Mobile/iPad views must use cards, drawers, sticky save/publish, and tap-friendly controls.

## Builder decision

**Visual builder:** Full

If builder is `Full`, the module must include a structured visual editor and Discord-level preview where relevant. If `Partial`, use cards/rules/templates instead of a complex canvas.

## Webhook and alias decision

- Webhook usage: **Not primary**
- Alias support: **No**

Webhook and alias use must go through the platform Webhook & Alias Manager. Modules never store raw webhook tokens.

## Preview decision

**Discord preview:** Required

Preview should show exactly how the module output will look in Discord where useful.

## Access/RBAC

Owner and Discord Administrator have full authority. Delegated Discord roles can be granted module-specific `view`, `edit`, and `publish` access from the TJARVIS Access Control page.

## Health checks

- Missing bot permissions.
- Missing role hierarchy.
- Missing channel access.
- Broken synced channel/role/event references.
- Missing webhook capability where required.
- Entitlement/trial/lifetime state.
- Draft/live mismatch.

## Storage and retention

Use typed tables for hot operational records and JSONB for flexible config. Store minimal content where privacy or volume matters. Retention must be explicit in the module implementation.

## MVP quality bar

This module must satisfy the global product bar: no ID-pasting, clean setup, mobile/iPad usable, permission-aware, and not cluttered.

## Local acceptance · rename cadence

The [rename selector](../crates/modules/src/dynamic_channels.rs) compares an
already rendered name with the synced channel and the last successful
render. Keep at least **600 elapsed seconds** between updates, even across
window boundaries. Longer configured intervals still apply. No change
means no candidate.

Provide the guild, channel and template hash on `UpdateWindow` from the
platform's independent rate-limit check. An open window for a different
rename cannot be reused, even at the same instant with the same bucket
label. Recheck the route and global limits for this target before retrying.
An unrelated window leaves the retry key unused.

| [Acceptance area](../implementation/15-module-acceptance-checklist.md) | Check or outstanding dependency |
| --- | --- |
| Cadence | Run `cargo test --locked -p tjarvis-modules dynamic_channels::`. Check elapsed time, template and channel identity, freshness, prior names and ambiguous keys. |
| Compiled routing | Run `cargo test --locked -p tjarvis-bot --test catalogue_dispatch channel_rename`. Require the typed channel capability and target permission. A channel update must refresh sync without triggering a rename. |
| Delivery | A selection returns only the [duplicate key](../implementation/04-rate-limit-idempotency-contract.md). The platform supplies the current template hash, window and rate-limit clearance. Recheck under a per-channel guard before any future send. |

Supply both prior values only from a successful update. Two absent values
assert a confirmed first update. If history is incomplete, withhold the
template or mark it stale. No template engine, external fetch, storage,
scheduling or rename runs here. The [schema](../implementation/high-risk-schemas/dynamic-channel-names-schema.md)
also requires a preview of the actual configured template before publishing.
That preview, reset handling and an atomic queue claim remain open.

### Inspect the refresh interval

`rename_cadence` returns the configured minimum and remaining time
alongside two separate observations. The proposed name must differ
from both known names. Route and global limits need independent clearance.
The remaining interval includes fractional seconds. Zero does not predict
a Discord reset or permit a send.

Require a current viewer decision before inspecting the target. Withhold
the result for stale, mismatched or incomplete inputs. The diagnostic
contains no name, identifier or delivery key. Recheck the template,
target and limits at selection time.

Run `cargo test --locked --offline -p tjarvis-modules --test rename_cadence`
for a new success between checks and a quarter second left on the clock.
Repeat the compiled routing check above. Revocation, lost rate clearance
or lost channel access after a preview must leave the key unused.

### Compare four channel name examples

In the Acme Operations preview, open **Modules**, search for **Dynamic
Channel Names** and choose **Inspect**. The disabled module has no
configuration or verified access decision. The separate example uses
four fixed observations of a synthetic channel.

| Scenario | Expected result |
| --- | --- |
| Waiting | Five minutes remain on a fifteen-minute interval. |
| Same name | The current and proposed names match. Skip this update. |
| Rate check | The timer has elapsed but rate clearance is missing. No reset time is available. |
| Interval met | The interval has elapsed and the sample has clearance. Recheck the target and permissions before any actual action. |

- [x] Run `cargo test --locked --offline -p tjarvis-bot --test channel_rename_preview`
  to compare the [display fixture](../apps/dashboard/app/lib/channel-rename.sample.json)
  with the Rust module. Check intervals below 600 seconds as well.
- [x] Run `pnpm --dir apps/dashboard run test` with cached dependencies.
  Withhold the example if its synthetic server, channel or observations
  are ambiguous or inconsistent.
- [x] Use the [loopback suites](../implementation/28-codex-workspace-setup.md#reproduce-checks).
  Check arrow keys, touch, server switching and the second server’s
  HTML and component streams. Returning resets the choice to Waiting.

Only display labels and timings reach the picker. No template, delivery
key or channel ID is needed by the browser. This exercise cannot fetch,
publish or persist a name, or decide whether the customer has access.
