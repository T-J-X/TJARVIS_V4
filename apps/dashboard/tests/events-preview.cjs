const assert = require("node:assert/strict");
const { expect } = require("playwright/test");
const { checkDestinationLabel } = require("./destination-check.cjs");
const { checkEventCopy } = require("./event-copy.cjs");
const { checkEventSchedule } = require("./event-schedule.cjs");
const { eventSeries } = require("./event-series.cjs");
const { checkEventSample, inspectEventSample } = require("./event-studio-check.cjs");
const { componentType, previewFlights } = require("./preview-flight.cjs");

const suffix = "/modules/events";
const targets = { "#general": "global-fallback", "#announcements": "primary-events", "#alerts": null };
const aliases = Object.values(targets).filter(Boolean);
const privateFields = /translations-forward|\b(?:wa|c)-\d+\b|targetChannelId|moduleScope|channelScope|webhookAliases/i;
const eventsMarkers = new RegExp([
  privateFields.source, ...Object.keys(targets), ...aliases, "EventDestinationPreview",
  "Event destination example", "Target channel", "Webhook alias", "Reset selection", "No event alias",
  "Duplicate schedule", "Editing schedule", "Discard copy", "schedule-duplicate", "schedule-choice",
  "schedule-error", "workshop-schedule", "Event time zone", "Reset schedule", "workshop-day",
  "workshop-repeat", "workshop-occurrence", "Previous occurrence", "Next occurrence", "repeat-range",
  "eventSample", "EventStudioPreview", "Event studio example", "Paper plane workshop", "Workshop waitlist", "Workshop reminder",
].join("|"), "i");
const eventsFlights = () => previewFlights(suffix, eventsMarkers);

// Inspect both Events projections. The surrounding shell has its own server
// selector and the pre-existing Required role field has separate option values.
function inspectDestinations(body) {
  inspectEventSample(body);
  let found = 0;
  for (const row of body.split("\n")) {
    if (!row.includes('"destinations"')) continue;
    JSON.parse(row.slice(row.indexOf(":") + 1), (_, value) => {
      if (value && typeof value === "object" && Object.hasOwn(value, "destinations")) {
        found++;
        assert.deepEqual(Object.keys(value), ["destinations"]);
        const view = value.destinations;
        assert.deepEqual(Object.keys(view).sort(), ["aliases", "channels"]);
        assert.ok(Array.isArray(view.channels) && Array.isArray(view.aliases));
        assert.deepEqual([...view.aliases].sort(), [...aliases].sort());
        assert.equal(view.channels.length, Object.keys(targets).length);
        for (const [name, alias] of Object.entries(targets)) {
          assert.deepEqual(view.channels.find(item => item.name === name), { name, aliases: alias ? [alias] : [] });
        }
      }
      return value;
    });
  }
  assert.equal(found, 1);
}

async function checkEventsPreview({ page, first, second, response, visit, flight, fits, width, switchServer, flights }) {
  const origin = new URL(page.url()).origin;
  const path = first + suffix;
  const main = page.getByRole("main");
  const heading = main.getByRole("heading", { level: 3, name: "Event destination example", exact: true });
  const channel = main.getByRole("combobox", { name: "Target channel", exact: true });
  const alias = main.getByRole("combobox", { name: "Webhook alias", exact: true });
  const reset = main.getByRole("button", { name: "Reset selection", exact: true });
  const status = main.getByRole("status");
  const badge = main.locator(".module-card .module-status-badge");
  let stage = "checking display-only destination data";

  async function choices(control, names, disabled) {
    const options = await control.evaluate(el => Array.from(el.options, opt => [opt.label, opt.value]));
    assert.deepEqual(options[0], ["Select option", ""]);
    assert.deepEqual(options.slice(1).sort(), names.map(label => [label, label]).sort());
    assert.equal(await control.inputValue(), "");
    assert.equal(await control.isDisabled(), disabled);
    await checkDestinationLabel(control);
  }

  async function discovery() {
    await heading.waitFor();
    assert.equal(await badge.innerText(), "Active");
    await choices(channel, Object.keys(targets), false);
    await choices(alias, aliases, true);
    assert.equal(await status.innerText(), "Choose a channel to narrow the list.");
    assert.ok(await main.getByText("This example cannot verify permissions or delivery.", { exact: true }).isVisible());
    assert.ok(!/Translation destination|Automatic mirroring/.test(await main.innerText()));
    await fits(path);
  }

  async function choose(target) {
    stage = "checking " + target;
    if (width < 1024) await channel.tap();
    await channel.selectOption({ label: target });
    assert.equal(await channel.inputValue(), target);
    await checkDestinationLabel(channel);
    const label = targets[target];
    await choices(alias, label ? [label] : [], !label);
    if (label) {
      assert.equal(await status.innerText(), "Choose an alias for " + target + ".");
      if (width < 1024) {
        await alias.tap();
        await alias.selectOption({ label });
      } else {
        await channel.focus();
        await page.keyboard.press("Tab");
        assert.ok(await alias.evaluate(el => el.matches(":focus-visible")));
        await alias.press("ArrowDown");
      }
      assert.equal(await alias.inputValue(), label);
      await checkDestinationLabel(alias);
      assert.equal(await status.innerText(), label + " points to " + target + ".");
    } else {
      assert.equal(await status.innerText(), "No event alias points to " + target + ". Try another channel.");
    }
    assert.equal(page.url(), origin + path);
    await fits(path);
  }

  async function unavailable() {
    await main.getByRole("heading", { name: "Configuration unavailable", exact: true }).waitFor();
    assert.equal(await badge.innerText(), "No status");
    assert.equal(await main.locator("select, form, input, textarea, button").count(), 0);
    assert.ok(!eventsMarkers.test(await page.locator(".app-shell").innerHTML()));
    await fits(second + suffix);
  }

  async function open(base) {
    await switchServer(base);
    const nav = page.getByRole("navigation", { name: width < 768 ? "Mobile navigation" : "Server navigation" });
    await nav.getByRole("link", { name: "Modules", exact: true }).click();
    await page.waitForURL(origin + base + "/modules");
    const link = main.getByRole("link", { name: "Inspect Events", exact: true });
    assert.equal(await link.getAttribute("href"), base + suffix);
    if (base === second) {
      const [stream] = await Promise.all([
        page.waitForResponse(res => {
          const url = new URL(res.url());
          return url.origin === origin && url.pathname === base + suffix && componentType.test(res.headers()["content-type"]);
        }),
        link.click(),
      ]);
      assert.ok(flights.verified(stream));
    } else {
      await link.click();
    }
    await page.waitForURL(origin + base + suffix);
  }

  try {
    // Reuse the guild smoke loop's first Events document.
    const html = await response.text();
    assert.ok(html.includes("Event destination example") && html.includes("Event studio example") && !privateFields.test(html));
    await flight(path, false, privateFields, inspectDestinations);
    await discovery();
    assert.equal(await status.getAttribute("aria-live"), "polite");
    assert.equal(await status.getAttribute("aria-atomic"), "true");
    for (const control of [channel, alias, reset]) assert.ok((await control.boundingBox()).height >= 44);
    // A reload would destroy this handle and hide a stale in-page selection.
    const unchanged = await page.evaluateHandle(() => {
      const entries = store => Object.keys(store).sort().map(key => [key, store.getItem(key)]);
      const snapshot = () => JSON.stringify([entries(localStorage), entries(sessionStorage)]);
      const before = snapshot();
      return () => before === snapshot();
    });
    try {
      stage = "copying dates without a destination or roster";
      await checkEventCopy({ page, width, fits, path });
      stage = "switching between the five event examples";
      const verifyReminder = await checkEventSample({ page, width, interact: true });
      await choose("#general");
      await choose("#announcements");
      await choose("#alerts");
      await choose("#announcements");
      stage = "resetting the event selection";
      if (width < 1024) await reset.tap();
      else await reset.press("Enter");
      await discovery();
      await choose("#general");
      assert.ok(await unchanged.evaluate(check => check()));

      stage = "checking the fixed example after changing destinations";
      await verifyReminder();
      stage = "checking the one-off schedule";
      await checkEventSchedule({ page, width, fits, path });
      stage = "previewing single dates within a recurring series";
      const series = eventSeries(page, width);
      await series.exercise();
      const duplicate = main.getByRole("button", { name: "Duplicate schedule", exact: true });
      const picker = main.getByRole("combobox", { name: "Editing schedule", exact: true });
      if (width < 1024) await duplicate.tap();
      else await duplicate.press("Enter");
      await expect(picker).toHaveValue("copy");
      await expect(picker).toBeFocused();
      await fits(path);
      stage = "checking the second server's component stream";
      await open(second);
      await unavailable();
      stage = "returning without a document reload";
      await open(first);
      await discovery();
      await checkEventSample({ page, width, interact: false });
      await series.fresh();
      assert.equal(await picker.count(), 0);
      assert.ok(await duplicate.isEnabled());
      assert.equal(await main.locator("[data-start]").getAttribute("data-start"), "2027-02-13T18:00:00.000Z");
      assert.ok(await unchanged.evaluate(check => check()));
    } finally {
      await unchanged.dispose();
    }

    stage = "rejecting forged owner and administrator claims";
    for (const base of ["/server/unknown-guild", second]) {
      const claimed = base + suffix + "?owner=true&admin=true";
      const missing = base !== second;
      const result = await visit(claimed);
      assert.equal(result.status(), missing ? 404 : 200);
      assert.ok(!eventsMarkers.test(await result.text()));
      await flight(claimed, missing, eventsMarkers);
      assert.ok(!eventsMarkers.test(await page.locator("body").innerHTML()));
      if (missing) {
        assert.equal(await page.locator(".app-shell").count(), 0);
        await fits(claimed);
      } else await unavailable();
    }
  } catch {
    throw new Error("Events preview failed while " + stage);
  }
}

module.exports = { checkEventsPreview, eventsFlights, eventsMarkers };
