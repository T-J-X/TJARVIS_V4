const assert = require("node:assert/strict");

// Reuse the guild suite's guarded visit. Only the first synthetic workspace
// has a preview. Leave its final selection primed for the second visit.
const stages = [
  ["panel", "Support panel", "Get help"],
  ["form", "Optional form", "Request details"],
  ["intro", "Ticket intro", "Ticket introduction"],
  ["summary", "Transcript summary", "Closed ticket summary"],
];
const topics = [
  ["general", "General help", "Ask a question", "Question title", "Additional context", "Goal and steps tried"],
  ["access", "Server access", "Get access help", "Access issue", "Expected access", "Missing access and steps tried"],
];
const forbidden = new RegExp([
  "#general", "channelName", "TicketPanelPreview", "ticket-panel-preview", "Ticket panel preview", "Example stage", "Example topic",
  "No messages, staff notes or transcript files", ...[...stages, ...topics].flatMap(row => row.slice(1)),
].join("|"), "i");

async function checkTicketPreview({ page, path, html, primary, width, fits, flight }) {
  const preview = page.getByRole("region", { name: "Ticket panel preview", exact: true });
  const badge = page.locator(".module-card .module-status-badge");
  assert.equal(await badge.innerText(), primary ? "Disabled" : "No status");
  await fits(path);
  if (!primary) {
    assert.equal(await preview.count(), 0);
    assert.ok(!forbidden.test(html) && !forbidden.test(await page.locator(".app-shell").innerHTML()));
    await flight(path, false, forbidden);
    return;
  }

  const stage = preview.getByRole("combobox", { name: "Example stage", exact: true });
  const topic = preview.getByRole("combobox", { name: "Example topic", exact: true });
  const status = preview.getByRole("status");
  await status.getByText("#general", { exact: true }).waitFor();
  await preview.getByText("Explore a synthetic example. Nothing is saved or sent to Discord.", { exact: true }).waitFor();
  assert.equal(await preview.locator("button, input, textarea, a, form, [contenteditable]").count(), 0);
  assert.equal(await preview.locator("select").count(), 2);
  assert.equal(await status.getAttribute("aria-live"), "polite");
  assert.equal(await status.getAttribute("aria-atomic"), "true");
  for (const [select, items] of [[stage, stages], [topic, topics]]) {
    const options = await select.locator("option").evaluateAll(nodes => nodes.map(o => [o.value, o.label]));
    assert.deepEqual(options, items.map(([value, label]) => [value, label]));
    assert.ok((await select.boundingBox()).height >= 44);
  }

  async function example([value, , heading], [key, label, button, title, details, guidance]) {
    await status.filter({ hasText: label }).getByRole("heading", { level: 3, name: heading, exact: true }).waitFor();
    assert.equal(await stage.inputValue(), value);
    assert.equal(await topic.inputValue(), key);
    const fields = {
      panel: [label, button], form: [label, title, details],
      intro: [label, guidance], summary: [label, "Markdown", "Not shown"],
    };
    assert.deepEqual(await status.locator("dd").allTextContents(), fields[value]);
    if (value === "summary") {
      assert.ok((await status.innerText()).includes("No messages, staff notes or transcript files are shown."));
    }
    assert.ok(await preview.evaluate(el => el.scrollWidth <= el.clientWidth));
    await fits(path);
    assert.ok(!requested && await unchanged.evaluate(check => check()));
  }

  await stage.scrollIntoViewIfNeeded();
  const settle = () => page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  await settle();
  // Compare in the page so only a boolean leaves the storage check.
  const unchanged = await page.evaluateHandle(() => {
    const entries = store => Object.keys(store).sort().map(key => [key, store.getItem(key)]);
    const snapshot = () => JSON.stringify([location.href, entries(localStorage), entries(sessionStorage)]);
    const before = snapshot();
    return () => before === snapshot();
  });
  let requested = false;
  const onRequest = () => { requested = true; };
  page.on("request", onRequest);
  try {
    await example(stages[0], topics[0]);
    if (width >= 1024) {
      await stage.press("ArrowDown");
      assert.ok(await stage.evaluate(el => el.matches(":focus-visible")));
    } else {
      await stage.tap();
      await stage.selectOption("form");
    }
    await example(stages[1], topics[0]);
    for (const item of stages.slice(2)) {
      await stage.selectOption(item[0]);
      await example(item, topics[0]);
    }
    if (width >= 1024) {
      await stage.focus();
      await page.keyboard.press("Tab");
      assert.ok(await topic.evaluate(el => el === document.activeElement));
      await topic.press("ArrowDown");
    } else {
      await topic.tap();
      await topic.selectOption("access");
    }
    await example(stages[3], topics[1]);
    for (const item of stages) {
      await stage.selectOption(item[0]);
      await example(item, topics[1]);
    }
    await settle();
    assert.ok(!requested && await unchanged.evaluate(check => check()));
  } finally {
    page.off("request", onRequest);
    await unchanged.dispose();
  }
}

module.exports = { checkTicketPreview, ticketMarkers: forbidden };
