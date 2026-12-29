const assert = require("node:assert/strict");
const { expect } = require("playwright/test");

async function checkDiscovery({ page, base, primary, width, fits }) {
  const path = base + "/modules";
  const region = page.getByRole("region", { name: "Module catalogue", exact: true });
  const category = region.getByRole("combobox", { name: "Module category", exact: true });
  const layout = region.getByRole("group", { name: "Module layout", exact: true });
  const status = region.getByRole("group", { name: "Filter by status", exact: true });
  const search = region.getByRole("searchbox", { name: "Search modules", exact: true });
  const clear = region.getByRole("button", { name: "Clear filters", exact: true });
  const grid = layout.getByRole("button", { name: "Grid view", exact: true });
  const list = layout.getByRole("button", { name: "List view", exact: true });
  const cards = region.locator("article.module-card:visible");
  const titles = cards.locator("h2, h3");
  const totals = await status.getByRole("button").allInnerTexts();
  const original = await titles.allInnerTexts();
  const activate = control => width < 1024 ? control.tap() : control.press("Space");

  // The roadmap card displays "Planned" but exposes its listing category as Roadmap.
  const categories = await cards.locator(".module-category").evaluateAll(nodes =>
    [...new Set(nodes.map(node => node.dataset.category))].sort()
  );
  const options = await category.locator("option").evaluateAll(nodes => nodes.map(o => [o.value, o.label]));
  assert.deepEqual(options.sort(), [["", "All categories"], ...categories.map(name => [name, name])]);
  assert.equal(await category.inputValue(), "");
  for (const control of [category, grid, list]) {
    const box = await control.boundingBox();
    assert.ok(box && box.width >= 44 && box.height >= 44, "Discovery target too small");
  }

  if (primary) {
    const large = await page.addStyleTag({ content: "html { font-size: 200% !important; }" });
    try {
      await fits(path);
      // A word can split across lines even when the page has no overflow.
      const labels = await page.locator(".server-link:visible, .brand-wordmark").evaluateAll(nodes =>
        nodes.map(node => {
          const range = document.createRange();
          range.selectNodeContents(node.lastChild);
          const box = node.getBoundingClientRect();
          return range.getClientRects().length === 1 &&
            (node.tagName !== "A" || box.height >= 44) &&
            (!node.closest(".mobile-bottom-nav") || box.bottom <= window.innerHeight);
        })
      );
      assert.deepEqual(labels, Array(5).fill(true), "Keep the wordmark and all four navigation labels intact");
      const clipped = await page.locator("#server-selector, .catalogue-category select, .catalogue-search input")
        .evaluateAll(controls => {
          const pen = document.createElement("canvas").getContext("2d");
          return controls.flatMap(el => {
            if (!el.clientWidth) return [];
            const style = getComputedStyle(el);
            pen.font = [style.fontWeight, style.fontSize, style.fontFamily].join(" ");
            const width = el.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
            const labels = el.options ? Array.from(el.options, option => option.label) : [el.placeholder];
            return labels.filter(text => pen.measureText(text).width > width + 1);
          });
        });
      assert.deepEqual(clipped, [], "Clipped control label at double text size, width " + width);
      await list.press("Space");
      await expect(list).toBeFocused();
      await expect(list).toHaveAttribute("aria-pressed", "true");
      await fits(path);
      await grid.press("Space");
      await status.getByRole("button", { name: "Roadmap" }).press("Tab");
      const summary = cards.first().locator("summary");
      await expect(summary).toBeFocused();
      const box = await summary.boundingBox();
      const nav = await page.locator(".mobile-bottom-nav").boundingBox();
      assert.ok(box && box.y >= 0 && box.y + box.height <= (nav?.y ?? page.viewportSize().height));
    } finally {
      await large.evaluate(node => node.remove());
    }
  }

  const unchanged = await page.evaluateHandle(() => {
    const entries = store => Object.keys(store).sort().map(key => [key, store.getItem(key)]);
    const snapshot = () => JSON.stringify([location.href, entries(localStorage), entries(sessionStorage)]);
    const before = snapshot();
    return () => before === snapshot();
  });
  async function state(count, view) {
    await expect(region.getByRole("status")).toHaveText(count + " of 35 modules");
    assert.equal(await cards.count(), count);
    assert.equal(await grid.getAttribute("aria-pressed"), String(view === "grid"));
    assert.equal(await list.getAttribute("aria-pressed"), String(view === "list"));
    if (count) assert.equal(await region.locator(".module-grid").getAttribute("data-layout"), view);
    assert.deepEqual(await status.getByRole("button").allInnerTexts(), totals);
    if (!primary) assert.equal(await region.locator("details").count(), 0);
    assert.ok(await region.locator("article a").evaluateAll((links, prefix) =>
      links.every(link => link.origin === location.origin && link.pathname.startsWith(prefix)), path + "/"));
    assert.ok(await unchanged.evaluate(check => check()), "Catalogue changed the URL or browser storage");
    await fits(path);
  }

  try {
    await state(35, "grid");
    await category.selectOption("Core");
    await state(2, "grid");
    assert.ok(await clear.isVisible());
    const core = await titles.allInnerTexts();
    assert.deepEqual([...core].sort(), ["Server Management", "Translations & Language Mesh"]);
    await activate(list);
    await state(2, "list");
    assert.deepEqual(await titles.allInnerTexts(), core);
    assert.ok(await cards.evaluateAll(([a, b]) => a.getBoundingClientRect().bottom <= b.getBoundingClientRect().top));
    const selected = status.getByRole("button", { name: primary ? "Attention" : "No status", exact: true });
    await activate(selected);
    await state(primary ? 1 : 2, "list");
    await search.fill("translations");
    await state(1, "list");
    assert.equal(await titles.innerText(), "Translations & Language Mesh");
    await search.fill("recurring events");
    await state(0, "list");
    assert.equal(await category.inputValue(), "Core");
    assert.equal(await selected.getAttribute("aria-pressed"), "true");
    await region.getByRole("heading", { name: "No matching modules", exact: true }).waitFor();
    await clear.press("Enter");
    await state(35, "list");
    await expect(search).toBeFocused();
    assert.equal(await search.inputValue(), "");
    assert.equal(await category.inputValue(), "");
    assert.equal(await status.getByRole("button", { name: "All", exact: true }).getAttribute("aria-pressed"), "true");
    assert.equal(await clear.isVisible(), false);
    await activate(grid);
    await state(35, "grid");
    assert.deepEqual(await titles.allInnerTexts(), original);
    await search.focus();
  } finally {
    await unchanged.dispose();
  }
}

module.exports = { checkDiscovery };
