const assert = require("node:assert/strict");

// Run inside the guild suite's loopback-only, read-only browser context.
async function checkAuditPreview({ page, first, second, visit, flight, fits, width }) {
  const suffix = "/modules/activity-and-audit-logging";
  const path = first + suffix;
  const preview = page.getByRole("region", { name: "Staff notification preview" });
  const select = preview.getByRole("combobox", { name: "Example event" });
  const status = preview.getByRole("status");
  const codes = ["config.published", "permission.missing", "ticket.closed"];
  const forbidden = /Staff notification preview|Example event|config\.published|permission\.missing|ticket\.closed/;
  const oldLogs = /sync_completed|module_published|permission_health_check|Initial sync state imported/;

  async function example(code, label, severity) {
    assert.equal(await select.inputValue(), code);
    await status.getByRole("heading", { name: label, exact: true }).waitFor();
    assert.equal(await status.locator("code").innerText(), code);
    assert.match(await status.innerText(), new RegExp("\\b" + severity + "\\b"));
    assert.equal(new URL(page.url()).pathname, path);
    await fits(path);
  }

  await visit(first + "/modules");
  await page.getByRole("link", { name: "Inspect Activity & Audit Logging" }).click();
  await page.waitForURL((url) => url.pathname === path);
  await preview.waitFor();
  assert.match(await preview.innerText(), /synthetic event/i);
  assert.match(await page.locator(".app-empty-state").innerText(), /Configuration unavailable/);
  assert.equal(await page.locator(".module-card .module-status-badge").innerText(), "Disabled");
  assert.equal(await preview.locator("button, input, textarea, a, form").count(), 0);
  assert.equal(await status.getAttribute("aria-live"), "polite");
  assert.equal(await status.getAttribute("aria-atomic"), "true");
  assert.ok((await select.boundingBox()).height >= 44);
  assert.deepEqual(await select.locator("option").evaluateAll((opts) => opts.map((o) => o.value)), codes);
  await example(codes[0], "Configuration published", "Info");
  const original = page.url();
  if (width >= 1024) {
    await select.press("ArrowDown");
    assert.ok(await select.evaluate((el) => el.matches(":focus-visible")));
  } else {
    await select.tap();
    await select.selectOption(codes[1]);
  }
  await example(codes[1], "Permission missing", "Warning");
  await select.selectOption(codes[2]);
  await example(codes[2], "Ticket closed", "Info");
  assert.equal(page.url(), original);
  const response = await visit(path);
  assert.equal(response.status(), 200);
  assert.doesNotMatch(await response.text(), oldLogs);
  await flight(path, false, oldLogs);
  await example(codes[0], "Configuration published", "Info");
  await page.getByRole("link", { name: "Back to modules" }).click();
  await page.waitForURL((url) => url.pathname === first + "/modules");

  for (const other of [second + suffix, second + suffix + "?owner=true&admin=true", first + "/modules/events", "/server/unknown-guild" + suffix]) {
    const missing = other.startsWith("/server/unknown-guild/");
    const result = await visit(other);
    assert.equal(result.status(), missing ? 404 : 200);
    assert.doesNotMatch(await result.text(), forbidden);
    assert.equal(await preview.count(), 0);
    if (other.startsWith(second)) assert.match(await page.locator(".app-empty-state").innerText(), /Configuration unavailable/);
    await flight(other, missing, forbidden);
    await fits(other);
  }
}

module.exports = { checkAuditPreview };
