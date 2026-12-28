const assert = require("node:assert/strict");
const { previewFlights, switchPreview } = require("./preview-flight.cjs");

const suffix = "/modules/moderation-and-auto-mod";
const name = "Ban check example";
const moderationMarkers = /moderation-hierarchy|ModerationPreview|moderation-preview-title|Ban check example|Ban permission|Member[’']s highest role|BelowBot|EqualToBot|AboveBot|Role position unknown|Role must be lower|Both checks pass in this example/i;
// The server wrapper is visible in Flight even if the client component's text isn't.
const missingExample = /^(?![\s\S]*"data-example"\s*:\s*"moderation-hierarchy")/;
const moderationFlights = () => previewFlights(suffix, moderationMarkers);
const permissions = ["Missing", "Denied", "Granted"];
const roles = [
  ["Unknown", "Unknown"], ["BelowBot", "Below bot"],
  ["EqualToBot", "Equal to bot"], ["AboveBot", "Above bot"],
];
const granted = {
  Unknown: "Role position unknown",
  EqualToBot: "Role must be lower",
  AboveBot: "Role must be lower",
  BelowBot: "Both checks pass in this example",
};

async function checkModerationPreview(context) {
  const { page, first, second, visit, flight, fits, width } = context;
  const main = page.getByRole("main");
  const preview = main.getByRole("region", { name, exact: true });
  const permission = preview.getByRole("combobox", { name: "Ban permission", exact: true });
  const role = preview.getByRole("combobox", { name: "Member’s highest role", exact: true });
  const status = preview.getByRole("status");
  const badge = main.locator(".module-card .module-status-badge");
  const unavailable = main.getByRole("heading", { name: "Configuration unavailable", exact: true });
  const actions = main.locator("button, [role=button], input, textarea, form, [contenteditable]");

  async function state(value, position) {
    const heading = value === "Granted" ? granted[position] : "Ban permission required";
    await status.getByRole("heading", { name: heading, level: 3, exact: true }).waitFor();
    assert.equal(await permission.inputValue(), value);
    assert.equal(await role.inputValue(), position);
    // The live summary must change even when the explanation stays the same.
    assert.deepEqual(await status.locator("dd").allTextContents(), [value, roles.find(([key]) => key === position)[1]]);
    assert.equal(await status.getByRole("heading").count(), 1);
    assert.equal(await main.locator("select").count(), 2);
    assert.equal(await actions.count(), 0);
    assert.equal(await preview.locator("a, [role=link]").count(), 0);
    assert.equal(await badge.innerText(), "Disabled");
    assert.ok(await unavailable.isVisible());
    assert.ok(await preview.evaluate(el => el.scrollWidth <= el.clientWidth));
    await fits(first + suffix);
  }

  async function detail(base, forged = false) {
    const path = base + suffix + (forged ? "?owner=true&admin=true" : "");
    const missing = base !== first && base !== second;
    const response = await visit(path);
    assert.equal(response.status(), missing ? 404 : 200);
    const html = await response.text();
    await flight(path, missing, base === first ? missingExample : moderationMarkers);
    if (!missing) await unavailable.waitFor();
    if (base === first) {
      assert.ok(html.includes('data-example="moderation-hierarchy"') && html.includes(name));
      const title = preview.getByRole("heading", { level: 2, name, exact: true });
      assert.equal(await title.getAttribute("id"), "moderation-preview-title");
      assert.equal(await main.locator('[data-example="moderation-hierarchy"] #moderation-preview-title').count(), 1);
      await state("Missing", "Unknown");
    } else {
      assert.ok(!moderationMarkers.test(html));
      assert.ok(!moderationMarkers.test(await page.locator("body").innerHTML()));
      assert.equal(await preview.count(), 0);
      if (missing) assert.equal(await page.locator(".app-shell").count(), 0);
      else {
        assert.equal(await badge.innerText(), "No status");
        assert.equal(await main.locator("select").count(), 0);
        assert.equal(await actions.count(), 0);
      }
      await fits(path);
    }
  }

  await detail("/server/unknown-guild", true);
  await detail(second);
  await detail(second, true);
  await detail(first, true);
  await detail(first);

  assert.equal(await status.getAttribute("aria-live"), "polite");
  assert.equal(await status.getAttribute("aria-atomic"), "true");
  for (const [box, choices] of [[permission, permissions.map(p => [p, p])], [role, roles]]) {
    assert.ok(await box.isEnabled());
    assert.ok((await box.boundingBox()).height >= 44);
    assert.deepEqual(await box.locator("option").evaluateAll(opts => opts.map(o => [o.value, o.label])), choices);
  }

  const settle = () => page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  await permission.scrollIntoViewIfNeeded();
  await settle();
  const unchanged = await page.evaluateHandle(() => {
    const entries = store => Object.keys(store).sort().map(key => [key, store.getItem(key)]);
    const snapshot = () => JSON.stringify([location.href, entries(localStorage), entries(sessionStorage)]);
    const before = snapshot();
    return () => before === snapshot();
  });
  let requested = false;
  const onRequest = () => { requested = true; };
  const local = async () => assert.ok(!requested && await unchanged.evaluate(check => check()));
  page.on("request", onRequest);
  try {
    if (width >= 1024) {
      await permission.press("ArrowDown");
      await page.keyboard.press("Tab");
      assert.ok(await role.evaluate(el => el.matches(":focus-visible")));
      await role.press("ArrowDown");
    } else {
      await permission.tap();
      await permission.selectOption("Denied");
      await role.tap();
      await role.selectOption("BelowBot");
    }
    await state("Denied", "BelowBot");
    await local();
    // Finish with the passing example so both changed selections must reset on return.
    for (const value of permissions) {
      await permission.selectOption(value);
      for (const position of Object.keys(granted)) {
        await role.selectOption(position);
        await state(value, position);
        await local();
      }
    }
    await settle();
    await local();
  } finally {
    page.off("request", onRequest);
    await unchanged.dispose();
  }

  await switchPreview(context, {
    suffix, forbidden: moderationMarkers, title: "Moderation and Auto-Mod", preview,
  });
  await state("Missing", "Unknown");
}

module.exports = { checkModerationPreview, moderationFlights, moderationMarkers };
