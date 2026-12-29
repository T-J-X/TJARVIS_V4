"use strict";

const assert = require("node:assert/strict");
const { expect } = require("playwright/test");
const { previewFlights, switchPreview } = require("./preview-flight.cjs");

const suffix = "/modules/dynamic-channel-names";
const name = "Channel name preview";
const markers = /Channel name preview|channel-preview-title|ChannelRenamePreview|#general-18-30|Rate clearance|The refresh interval is still running/;
const internals = /\bc-1\b|sample-revision|sample-window|template_hash|channel_id|rate_limits_clear|minimum_seconds|dynamic_channel:update:/;
const forbidden = new RegExp(markers.source + "|" + internals.source);
const channelFlights = () => previewFlights(suffix, forbidden);

async function checkChannelPreview(context) {
  const { page, first, second, visit, flight, fits, width } = context;
  const main = page.getByRole("main");
  const preview = main.getByRole("region", { name, exact: true });
  const radios = preview.getByRole("radio");
  const result = preview.getByRole("status");
  const cases = [
    ["Waiting", "#general-18-30", "15 min", "5 min", "Clear", /still running/],
    ["Same name", "#general", "10 min", "0 min", "Clear", /Skip this update/],
    ["Rate check", "#general-18-30", "10 min", "0 min", "Unavailable", /Clearance is missing/],
    ["Interval met", "#general-18-30", "15 min", "0 min", "Clear", /fresh permission and rate checks/],
  ];

  async function state(index) {
    const [label, proposed, interval, remaining, clearance, note] = cases[index];
    await expect(preview.getByRole("radio", { name: label, exact: true })).toBeChecked();
    assert.equal(await radios.count(), 4);
    assert.equal(await preview.locator("input:checked").count(), 1);
    await expect(result.locator("dd")).toHaveText(["#general", proposed, interval, remaining, clearance]);
    assert.match(await result.innerText(), note);
    assert.equal(await main.locator(".module-status-badge").innerText(), "Disabled");
    assert.equal(await main.locator("[data-activation]").innerText(), "Disabled");
    assert.equal(await main.locator(".inspector-facts dd").nth(1).innerText(), "Unavailable");
    assert.equal(await main.locator("form, button, [role=button], textarea, select, input:not([type=radio])").count(), 0);
    assert.ok(await preview.evaluate(el => el.scrollWidth <= el.clientWidth));
    await fits(suffix);
  }

  for (const base of ["/server/unknown-guild", second, first]) {
    const path = base + suffix + (base === first ? "" : "?owner=true&entitled=true");
    const missing = base !== second && base !== first;
    const response = await visit(path);
    assert.equal(response.status(), missing ? 404 : 200);
    const html = await response.text();
    if (base === first) {
      assert.doesNotMatch(html, internals);
      assert.ok(html.includes(name) && html.includes("#general-18-30"));
      await flight(path, false, internals, body => assert.ok(body.includes("#general-18-30")));
      await state(0);
    } else {
      assert.doesNotMatch(html, forbidden);
      await flight(path, missing, forbidden);
      assert.equal(await preview.count(), 0);
      assert.equal(await main.getByRole("radio").count(), 0);
    }
  }

  const original = page.url();
  const requests = [];
  const onRequest = req => { if (!new URL(req.url()).pathname.startsWith("/_next/static/")) requests.push(req.method()); };
  page.on("request", onRequest);
  try {
    await radios.first().focus();
    for (const index of [1, 2, 3]) {
      const label = preview.locator("label").nth(index);
      assert.ok((await label.boundingBox()).height >= 44);
      if (width < 1024) await label.tap();
      else {
        await page.keyboard.press("ArrowDown");
        await expect(radios.nth(index)).toBeFocused();
      }
      await state(index);
      assert.equal(page.url(), original);
    }
    assert.deepEqual(await page.evaluate(() => [localStorage.length, sessionStorage.length]), [0, 0]);
    assert.deepEqual(requests, []);
  } finally {
    page.off("request", onRequest);
  }
  await switchPreview(context, { suffix, forbidden, title: "Dynamic Channel Names", preview });
  await state(0);
}

module.exports = { channelFlights, checkChannelPreview };
