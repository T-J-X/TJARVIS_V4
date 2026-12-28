const assert = require("node:assert/strict");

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
  const order = Object.entries(counts).flatMap(([label, n]) => Array(n).fill(label));

  async function results(n) {
    const text = new RegExp("\\b" + n + "\\s+of\\s+35\\s+modules\\b");
    await main.getByRole("status").filter({ hasText: text }).waitFor();
    assert.equal(await cards.count(), n, path);
    assert.equal(new URL(page.url()).pathname, path);
    await fits(path);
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
  assert.equal(await group.getByRole("button").count(), Object.keys(counts).length + 1);
  for (const [name, n] of Object.entries({ All: 35, ...counts })) {
    const option = button(name);
    assert.equal(await option.getAttribute("aria-pressed"), String(name === "All"));
    assert.equal(await option.getAttribute("aria-description"), n + (n === 1 ? " module" : " modules"));
    assert.match(await option.innerText(), new RegExp("(?:^|\\D)" + n + "(?!\\d)"), name);
  }
  for (const [name, n] of Object.entries(counts)) {
    await select(name);
    await results(n);
    assert.deepEqual(await cards.locator(".module-status-badge").allInnerTexts(), Array(n).fill(name));
    assert.ok(await clear.isVisible());
    if (name === "Roadmap") assert.equal(await cards.getByRole("link").count(), 0);
  }
  await select("All");
  await results(35);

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

  await select(primary ? "Attention" : "No status");
  await results(primary ? 1 : 2);
  assert.deepEqual(await cards.locator(".module-status-badge").allInnerTexts(),
    primary ? ["Attention"] : ["No status", "No status"]);
  assert.equal(await search.inputValue(), "Core");
  await search.fill("recurring events");
  await results(primary ? 0 : 1);
  await clear.click();
  await results(35);
  assert.ok(await search.evaluate((node) => node === document.activeElement));
  assert.equal(await search.inputValue(), "");
  assert.equal(await button("All").getAttribute("aria-pressed"), "true");
  assert.equal(await clear.isVisible(), false);
  assert.deepEqual(await cards.locator(".module-status-badge").allInnerTexts(), order);
}

module.exports = { checkCatalogue };
