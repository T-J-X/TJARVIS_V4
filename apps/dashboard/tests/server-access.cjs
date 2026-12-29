"use strict";

const assert = require("node:assert/strict");
const { expect } = require("playwright/test");

const { componentType, previewFlights } = require("./preview-flight.cjs");
const raw = /compiled_modules|locked_by_entitlement|targetChannelId|moduleScope|channelScope|\b(?:r|c|wa)-[123]\b|roleNames|primary-events|#announcements/;
const privatePreview = /Founder · Lifetime|Publishing blocked|manage webhooks|discord\.webhooks|translations-and-language-mesh|trust-and-watchlist-system|Included|\bLocked\b/i;
const foreign = new RegExp(raw.source + "|" + privatePreview.source, "i");

const accessFlights = () => previewFlights("/access", foreign, "Permissions unavailable");

async function checkServerAccess({ page, first, second, visit, flight, fits, width, switchServer, flights }) {
  const main = page.getByRole("main");
  const list = main.getByRole("region", { name: "Module access", exact: true });
  const details = list.getByRole("link", { name: /^Inspect / });
  const decisions = [
    ["events", "Events", "Mixed", "Enabled", "Included"],
    ["translations-and-language-mesh", "Translations & Language Mesh", "Mixed", "Disabled", "Included"],
    ["trust-and-watchlist-system", "Trust and Watchlist System", "Paid · Pro", "Disabled", "Locked"],
  ];
  async function check(base) {
    const active = base === first;
    await expect(main.getByRole("heading", { name: "Server access", exact: true })).toBeVisible();
    await expect(page.locator(".founder-chip")).toHaveCount(active ? 1 : 0);
    assert.equal(await main.locator("button, input, select, textarea, form, [role=switch]").count(), 0);
    assert.equal(await main.getByRole("link", { name: "Browse modules" }).getAttribute("href"), base + "/modules");
    assert.equal(await main.getByRole("link", { name: "Review setup" }).getAttribute("href"), base + "/setup");
    assert.deepEqual(await main.locator(".access-status dt").allInnerTexts(), ["Online members", "Synced channels"]);
    assert.deepEqual(await main.locator(".access-status dd").allInnerTexts(), active ? ["420", "16"] : ["130", "9"]);
    assert.equal(await details.count(), active ? 3 : 0);
    assert.doesNotMatch(await main.innerText(), /seed checks|placeholder|scaffold|Founder|discord\.webhooks\.manage/i);
    if (!active) {
      assert.doesNotMatch(await main.innerHTML(), foreign);
      assert.match(await main.innerText(), /No module access data/);
      assert.equal(await main.locator(".permission-levels, [data-access]").count(), 0);
      assert.match(await main.innerText(), /Permissions unavailable/);
    } else {
      assert.deepEqual(await list.locator("dd").allInnerTexts(), ["2", "1", "31"]);
      assert.match(await main.innerText(), /Publishing blocked/);
      assert.deepEqual(await main.locator(".permission-levels dd").allInnerTexts(), ["Publish", "View"]);
      for (const [id, name, type, enabled, access] of decisions) {
        const link = list.getByRole("link", { name: "Inspect " + name, exact: true });
        assert.equal(await link.getAttribute("href"), base + "/modules/" + id);
        await expect(link).toContainText(type);
        await expect(link.locator("[data-enabled]")).toHaveText(enabled);
        await expect(link.locator("[data-access]")).toHaveText(access);
        assert.ok((await link.boundingBox()).height >= 44);
      }
    }
    await fits(base + "/access");
  }

  for (const base of [second, first]) {
    const path = base + "/access?owner=true&admin=true&entitled=true";
    const forbidden = base === first ? raw : foreign;
    const response = await visit(path);
    assert.equal(response.status(), 200);
    assert.doesNotMatch(await response.text(), forbidden);
    await flight(path, false, forbidden, body => {
      assert.ok(body.includes(base === first ? "Publishing blocked" : "Permissions unavailable"));
    });
    await check(base);
  }
  // Follow an included but disabled module. Its inspector must agree.
  const translation = details.nth(1);
  if (width < 1024) await translation.tap();
  else await translation.press("Enter");
  await page.waitForURL("**" + first + "/modules/" + decisions[1][0]);
  await expect(main.locator(".inspector-facts [data-activation]")).toHaveText("Disabled");
  await expect(main.locator(".inspector-facts [data-access]")).toHaveText("Included");

  const nav = page.getByRole("navigation", { name: width < 768 ? "Mobile navigation" : "Server navigation" });
  for (const base of [first, second, first]) {
    if (await page.locator("#server-selector").inputValue() !== base.split("/")[2]) await switchServer(base);
    const access = nav.getByRole("link", { name: "Access", exact: true });
    if (base === second) {
      const [response] = await Promise.all([
        page.waitForResponse(res => new URL(res.url()).pathname === base + "/access" &&
          componentType.test(res.headers()["content-type"])),
        access.click(),
      ]);
      assert.ok(flights.verified(response));
    } else await access.click();
    await page.waitForURL("**" + base + "/access");
    await check(base);
  }
}

module.exports = { accessFlights, checkServerAccess };
