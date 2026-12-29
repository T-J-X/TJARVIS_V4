const assert = require("node:assert/strict");
const { expect } = require("playwright/test");

const { checkDiscovery } = require("./catalogue-discovery.cjs");

async function checkCatalogue({ page, base, primary, width, fits }) {
  const path = base + "/modules";
  const main = page.getByRole("main");
  assert.equal(await main.count(), 1, path);
  await main.getByRole("heading", { name: "Module Control Centre", exact: true }).waitFor();
  const search = main.getByRole("searchbox", { name: "Search modules", exact: true });
  const group = main.getByRole("group", { name: "Filter by status", exact: true });
  const button = name => group.getByRole("button", { name, exact: true });
  const clear = main.getByRole("button", { name: "Clear filters", exact: true });
  const cards = main.locator("article.module-card:visible");
  const counts = primary
    ? { Attention: 1, Active: 1, Disabled: 32, Roadmap: 1 }
    : { "No status": 34, Roadmap: 1 };
  const firstStatus = primary ? "Attention" : "No status";
  const order = Object.entries(counts).flatMap(([label, n]) => Array(n).fill(label));

  async function results(n) {
    const text = new RegExp("\\b" + n + "\\s+of\\s+35\\s+modules\\b");
    await main.getByRole("status").filter({ hasText: text }).waitFor();
    assert.equal(await cards.count(), n, path);
    assert.equal(new URL(page.url()).pathname, path);
    await fits(path);
  }
  async function checkFilters(selected) {
    const seen = new Set();
    assert.equal(await group.getByRole("button").count(), Object.keys(counts).length + 1);
    for (const [name, n] of Object.entries({ All: 35, ...counts })) {
      const option = button(name);
      assert.equal(await option.count(), 1, "Expected one button named " + name);
      assert.equal(await option.getAttribute("aria-pressed"), String(name === selected), name);
      assert.equal(await option.getAttribute("aria-description"), null, name);
      await expect(option).toHaveAccessibleDescription(n + (n === 1 ? " module" : " modules"));
      const { id, visibleCount, clippedUnit } = await option.evaluate(node => {
        const id = (node.getAttribute("aria-describedby") || "").trim();
        const targets = Array.from(document.querySelectorAll("[id]")).filter(target => target.id === id);
        const count = targets.length === 1 && node.contains(targets[0]) ? targets[0] : null;
        const box = count?.getBoundingClientRect();
        const unit = count?.querySelector("span");
        const style = unit && getComputedStyle(unit);
        return {
          id,
          visibleCount: !!box && box.width > 1 && box.height > 1 && getComputedStyle(count).visibility === "visible",
          clippedUnit: !!unit && style.position === "absolute" && style.overflow === "hidden"
            && unit.offsetWidth <= 1 && unit.offsetHeight <= 1,
        };
      });
      assert.match(id, /^\S+$/, "One description reference for " + name);
      assert.ok(!seen.has(id), "Reused description for " + name);
      seen.add(id);
      assert.ok(visibleCount && clippedUnit, "Expected a visible count and a screen reader unit for " + name);
      assert.match(await option.innerText(), new RegExp("(?:^|\\D)" + n + "(?!\\d)"), name);
    }
  }
  async function select(name) {
    const option = button(name);
    if (width < 1024) await option.tap();
    else await option.press("Enter");
    assert.equal(await option.getAttribute("aria-pressed"), "true", name);
    assert.equal(await group.getByRole("button", { pressed: true }).count(), 1);
  }

  await results(35);
  assert.deepEqual(await cards.locator(".module-status-badge").allInnerTexts(), order);
  assert.equal(await search.inputValue(), "");
  assert.equal(await clear.isVisible(), false);
  await button("Roadmap").focus();
  await page.keyboard.press("Tab");
  const next = primary ? cards.first().locator("summary") : cards.first().getByRole("link");
  assert.ok(await next.evaluate((node) => node === document.activeElement), "Keyboard reaches the first card");
  const bounds = await next.boundingBox();
  const bottom = await page.locator(".mobile-bottom-nav").boundingBox();
  assert.ok(bounds && bounds.height >= 44 && bounds.y >= 0, "Card control must be visible");
  assert.ok(!bottom || bounds.y + bounds.height <= bottom.y, "Fixed navigation covers the focused card");
  if (primary) {
    await page.keyboard.press("Enter");
    await cards.first().getByText("Webhook alias not yet configured.").waitFor();
    await page.keyboard.press("Enter");
    assert.equal(await cards.first().locator("details").getAttribute("open"), null);
  }
  await checkFilters("All");
  const lock = main.locator(".module-lock");
  assert.equal(await lock.count(), primary ? 1 : 0);
  if (primary) {
    const lockedCard = cards.filter({ hasText: "Locked in this preview" });
    assert.equal(await lockedCard.locator("h2").innerText(), "Trust and Watchlist System");
    assert.equal(await lockedCard.locator(".module-status-badge").innerText(), "Disabled");
    assert.equal(await lockedCard.locator("details").count(), 0);
    assert.deepEqual(await cards.locator("details p:first-of-type").allTextContents(), ["Module disabled", "Module enabled"]);
  }

  // Use the real tab order and Space at every width, including touch layouts.
  await search.press("Tab");
  await expect(main.getByRole("combobox", { name: "Module category" })).toBeFocused();
  for (const name of ["Grid view", "List view"]) {
    await page.keyboard.press("Tab");
    await expect(main.getByRole("button", { name, exact: true })).toBeFocused();
  }
  await page.keyboard.press("Tab");
  assert.ok(await button("All").evaluate(node => node === document.activeElement));
  await page.keyboard.press("Tab");
  assert.ok(await button(firstStatus).evaluate(node => node === document.activeElement));
  await page.keyboard.press("Space");
  await results(counts[firstStatus]);
  await checkFilters(firstStatus);
  assert.ok(await button(firstStatus).evaluate(node => node === document.activeElement));
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Enter");
  await results(35);
  assert.ok(await button("All").evaluate(node => node === document.activeElement));
  await checkFilters("All");
  for (const [name, n] of Object.entries(counts)) {
    await select(name);
    await results(n);
    assert.deepEqual(await cards.locator(".module-status-badge").allInnerTexts(), Array(n).fill(name));
    assert.ok(await clear.isVisible());
    if (name === "Roadmap") assert.equal(await cards.getByRole("link").count(), 0);
  }
  await select("All");
  await results(35);

  for (const [query, label, count] of [[" Free ", "Free", 23], ["mixed", "Mixed", 9], ["PAID", "Pro", 2]]) {
    await search.fill(query);
    await results(count);
    assert.equal(await cards.locator(`.module-class[data-class="${label}"]`).count(), count);
  }
  await search.fill("  TRanslations   &  language  ");
  await results(1);
  assert.equal(await cards.locator("h2, h3").innerText(), "Translations & Language Mesh");
  const inspect = cards.getByRole("link", { name: "Inspect Translations & Language Mesh", exact: true });
  assert.equal(await inspect.getAttribute("href"), path + "/translations-and-language-mesh");
  assert.ok(await clear.isVisible());
  await search.fill(".*");
  await results(0);
  await search.fill("recurring events");
  await results(1);
  assert.equal(await cards.locator("h2, h3").innerText(), "Events");
  await search.fill("Core");
  await results(2);
  assert.deepEqual((await cards.locator("h2, h3").allInnerTexts()).sort(),
    ["Server Management", "Translations & Language Mesh"]);

  await select(firstStatus);
  await results(primary ? 1 : 2);
  await checkFilters(firstStatus);
  assert.deepEqual(await cards.locator(".module-status-badge").allInnerTexts(),
    primary ? ["Attention"] : ["No status", "No status"]);
  assert.equal(await search.inputValue(), "Core");
  await search.fill("recurring events");
  await results(primary ? 0 : 1);
  await clear.click();
  await results(35);
  assert.ok(await search.evaluate((node) => node === document.activeElement));
  assert.equal(await search.inputValue(), "");
  await checkFilters("All");
  assert.equal(await clear.isVisible(), false);
  assert.deepEqual(await cards.locator(".module-status-badge").allInnerTexts(), order);
  assert.equal(await cards.locator('.module-class[data-class="Free"]').count(), 23);
  assert.equal(await cards.locator('.module-class[data-class="Mixed"]').count(), 9);
  const pro = cards.filter({ has: page.locator('.module-class[data-class="Pro"]') });
  assert.deepEqual((await pro.locator("h2").allInnerTexts()).sort(), ["Events", "Trust and Watchlist System"]);
  await expect(pro.locator(".module-class")).toHaveText([/Paid · Pro/, /Paid · Pro/]);
  assert.equal(await cards.locator(".module-class").count(), 34);
  await checkDiscovery({ page, base, primary, width, fits });
}

module.exports = { checkCatalogue };
