"use strict";

const assert = require("node:assert/strict");
const { expect } = require("playwright/test");

const mesh = "translations-and-language-mesh";
const trust = "trust-and-watchlist-system";
const raw = /compiled_modules|locked_by_entitlement|targetChannelId|moduleScope|channelScope|\b(?:r|c|wa)-[123]\b|removed-example|message_content_required|mapped_echo|\b(?:channel_id|mesh_id)\b/;
const restricted = new RegExp([
  raw.source, "roleNames|Required role|Feature preview|discord[.](webhooks|events)|Routing and targets",
  "mesh-(?:title|controls|destinations|map)|Sample routes only|noIntent",
  "single-panel|network-panel|Translation mode|Original sample test passed|Meet at the fountain|directions.{0,12}source",
  "primary-events|translations-forward|global-fallback|#announcements|#alerts|Webhook alias not yet configured",
].join("|"));
const foreign = new RegExp([
  restricted.source, "Founder · Lifetime|Included|Locked|Dispatcher healthy|Setup incomplete",
].join("|"));

async function checkInspection({ page, first, second, visit, flight, fits }) {
  const main = page.getByRole("main");
  const facts = main.locator(".inspector-facts dd");
  const levels = main.locator(".permission-levels dd");
  const role = main.getByRole("combobox", { name: "Required role", exact: true });

  for (const [base, id, activation, access, category, count, badge] of [
    [first, "events", "Enabled", "Included", "Paid · Pro", "7", "Active"],
    [first, mesh, "Disabled", "Included", "Mixed", "4", "Attention"],
    [first, trust, "Disabled", "Locked", "Paid · Pro", "6", "Disabled"],
    [first, "tickets-and-transcripts", "Disabled", "Unavailable", "Mixed", "8", "Disabled"],
    [second, "events", "No status", "Unavailable", "Paid · Pro", "7", "No status"],
    [second, mesh, "No status", "Unavailable", "Mixed", "4", "No status"],
    [second, trust, "No status", "Unavailable", "Paid · Pro", "6", "No status"],
  ]) {
    const path = base + "/modules/" + id + "?owner=true&admin=true&entitled=true";
    const forbidden = base === second ? foreign : access === "Included" ? raw : restricted;
    const response = await visit(path);
    assert.equal(response.status(), 200, path);
    assert.doesNotMatch(await response.text(), forbidden, path);
    await flight(path, false, forbidden);
    // The switcher lists both public sample names. Only one can be selected.
    assert.equal(await page.locator("#server-selector").inputValue(), base.split("/")[2]);
    if (base === second) assert.doesNotMatch(await main.innerText(), /Acme Operations/);
    assert.equal(await main.locator("h1").count(), 1, path);
    assert.equal(await page.locator(".founder-chip").count(), base === first ? 1 : 0);
    const back = main.getByRole("link", { name: "Back to modules", exact: true });
    assert.equal(await back.getAttribute("href"), base + "/modules", path);
    assert.equal(await main.locator(".inspector-head .module-status-badge").innerText(), badge);
    const updates = base === first ? 1 : 0;
    const workshop = base === first && id === "events";
    await expect(main.locator(".inspector-navigation time[datetime]")).toHaveCount(updates);
    // The device clock appears after hydration, only in the allowed workshop.
    const eventTime = main.getByRole("region", { name: "Event studio", exact: true }).locator("time");
    if (workshop) await expect(eventTime).toHaveAttribute("datetime", "2027-02-13T18:00:00.000Z");
    else await expect(eventTime).toHaveCount(0);
    await expect(main.locator("time[datetime]")).toHaveCount(updates + Number(workshop));
    const expected = [activation, access, category, count];
    assert.deepEqual(await facts.allInnerTexts(), expected, path);
    await fits(path);

    if (access !== "Included") {
      assert.equal(await main.locator(".inspector-grid, .permission-levels, .feature-sample").count(), 0);
      assert.equal(await role.count(), 0);
      assert.match(await main.innerText(), /Configuration unavailable/);
      if (id === trust) assert.equal(await main.locator("select, button, input").count(), 0);
      continue;
    }

    const permissions = id === mesh ? ["Publish", "View"] : ["Edit", "Edit"];
    assert.deepEqual(await levels.allInnerTexts(), permissions);
    assert.deepEqual(await main.locator(".feature-sample dd").allInnerTexts(), ["On", "Off", "On"]);
    assert.deepEqual(await role.locator("option").evaluateAll(options => options.map(o => o.value)),
      ["", "Admin", "Moderator", "Viewer"]);
    assert.equal(await role.inputValue(), "");
    await back.press("Tab");
    if (id === "events" || id === mesh) {
      const jump = main.getByRole("button", { name: "Routing and targets", exact: true });
      await expect(jump).toBeFocused();
      await jump.press("Enter");
      await expect(main.locator("#routing-title")).toBeFocused();
      await page.keyboard.press("Tab");
    }
    await expect(role).toBeFocused();
    const rect = await role.boundingBox();
    const nav = await page.locator(".mobile-bottom-nav").boundingBox();
    assert.ok(rect && rect.height >= 44 && rect.y >= 0 && (!nav || rect.y + rect.height <= nav.y), path);
    await role.selectOption("Admin");
    await expect(role).toHaveValue("Admin");
    assert.deepEqual(await levels.allInnerTexts(), permissions);
    assert.deepEqual(await facts.allInnerTexts(), expected);
    assert.equal(new URL(page.url()).search, "?owner=true&admin=true&entitled=true");
    assert.deepEqual(await page.evaluate(() => [localStorage.length, sessionStorage.length]), [0, 0]);
    const style = await page.addStyleTag({ content: "html { font-size: 200% !important; }" });
    await fits(path + " enlarged");
    await style.evaluate(node => node.remove());
  }
}

module.exports = { checkInspection };
