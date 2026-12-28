const assert = require("node:assert/strict");

const { previewFlights, switchPreview } = require("./preview-flight.cjs");
const suffix = "/modules/verification-and-anti-raid";
const methods = [
  ["button", "Button"], ["reaction", "Reaction"], ["captcha", "CAPTCHA"],
  ["question", "Question and answer"], ["multi_step", "Multi-step"],
];
const name = "Verification and Anti-Raid preview";
// Even an unexpected label must stay out of the second guild's response.
const verificationMarkers = /VerificationPreview|verification-preview-title|Verification and Anti-Raid preview|Verification method|Anti-Raid only|Verification only|Example moderator alert|a welcome gate or a moderator alert|\b(?:roleName|channelName)\b/i;
// The suite's flight helper rejects a matching expression. On the primary
// route reject a stream missing either display prop, in either key order.
const missingProps = /^(?![\s\S]*"roleName"\s*:\s*"Viewer")|^(?![\s\S]*"channelName"\s*:\s*"#general")/;

const verificationFlights = () => previewFlights(suffix, verificationMarkers);

async function checkVerificationPreview(context) {
  const { page, first, second, visit, flight, fits, width } = context;
  const query = "?owner=true&admin=true";
  const preview = page.getByRole("region", { name, exact: true });
  const gate = preview.getByRole("checkbox", { name: "Verification gate", exact: true });
  const raid = preview.getByRole("checkbox", { name: "Anti-Raid", exact: true });
  const method = preview.getByRole("combobox", { name: "Verification method", exact: true });
  const status = preview.getByRole("status");
  const badge = page.locator(".module-card .module-status-badge");
  const unavailable = page.getByRole("heading", { name: "Configuration unavailable", exact: true });

  async function state(enabled, antiRaid, [value, label]) {
    const heading = enabled
      ? (antiRaid ? "Verification and Anti-Raid" : "Verification only")
      : (antiRaid ? "Anti-Raid only" : "No sections selected");
    await status.getByRole("heading", { level: 3, name: heading, exact: true }).waitFor();
    assert.equal(await gate.isChecked(), enabled);
    assert.equal(await raid.isChecked(), antiRaid);
    assert.ok(await method.isVisible());
    assert.equal(await method.isDisabled(), !enabled);
    assert.equal(await method.inputValue(), value);
    if (enabled) {
      await status.getByText(label + " · #general", { exact: true }).waitFor();
      await status.getByText("Viewer", { exact: true }).waitFor();
    } else {
      assert.ok(!/#general|Example role/.test(await status.innerText()));
    }
    assert.equal(await status.getByText("Example moderator alert", { exact: true }).count(), Number(antiRaid));
    assert.equal(await preview.locator("input[type=checkbox]").count(), 2);
    assert.equal(await preview.locator("select").count(), 1);
    assert.equal(await preview.locator("button, [role=button], input:not([type=checkbox]), textarea, a, form, [contenteditable]").count(), 0);
    assert.ok(await preview.evaluate(el => el.scrollWidth <= el.clientWidth));
    assert.equal(await badge.innerText(), "Disabled");
    assert.ok(await unavailable.isVisible());
    await fits(first + suffix);
  }

  async function detail(base, admin = false) {
    const path = base + suffix + (admin ? query : "");
    const response = await visit(path);
    const missing = base !== first && base !== second;
    assert.equal(response.status(), missing ? 404 : 200);
    const html = await response.text();
    await flight(path, missing, base === first ? missingProps : verificationMarkers);
    if (!missing) await unavailable.waitFor();
    if (base === first) {
      assert.ok(html.includes(name));
      await state(false, false, methods[0]);
    } else {
      assert.equal(await preview.count(), 0);
      assert.ok(!verificationMarkers.test(html));
      assert.ok(!verificationMarkers.test(await page.locator("body").innerHTML()));
      if (missing) assert.equal(await page.locator(".app-shell").count(), 0);
      else assert.equal(await badge.innerText(), "No status");
      await fits(path);
    }
  }

  await detail("/server/unknown-guild");
  await detail(second);
  await detail(second, true);
  await detail(first, true);
  await detail(first);

  assert.equal(await status.getAttribute("aria-live"), "polite");
  assert.equal(await status.getAttribute("aria-atomic"), "true");
  assert.deepEqual(await method.locator("option").evaluateAll(opts => opts.map(o => [o.value, o.label])), methods);
  assert.ok((await method.boundingBox()).height >= 44);
  for (const box of [gate, raid]) {
    assert.ok(await box.evaluate(el => el.labels[0].getBoundingClientRect().height >= 44));
  }

  const settle = () => page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  await gate.scrollIntoViewIfNeeded();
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
  async function toggle(box, enabled, antiRaid, choice) {
    if (width < 1024) await box.tap();
    else await box.press("Space");
    await state(enabled, antiRaid, choice);
    await local();
  }

  page.on("request", onRequest);
  try {
    await toggle(gate, true, false, methods[0]);
    if (width >= 1024) {
      await page.keyboard.press("Tab");
      assert.ok(await method.evaluate(el => el.matches(":focus-visible")));
      await method.press("ArrowDown");
    } else {
      await method.tap();
      await method.selectOption("reaction");
    }
    await state(true, false, methods[1]);
    await local();
    for (const choice of methods.slice(2)) {
      await method.selectOption(choice[0]);
      await state(true, false, choice);
      await local();
    }
    const selected = methods.at(-1);
    await toggle(gate, false, false, selected);
    await toggle(raid, false, true, selected);
    await toggle(gate, true, true, selected);
    await toggle(raid, true, false, selected);
    await toggle(raid, true, true, selected);
    await settle();
    await local();
  } finally {
    page.off("request", onRequest);
    await unchanged.dispose();
  }

  await switchPreview(context, {
    suffix, forbidden: verificationMarkers, title: "Verification and Anti-Raid", preview,
  });
  await state(false, false, methods[0]);
}

module.exports = { checkVerificationPreview, verificationFlights };
