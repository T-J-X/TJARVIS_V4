const assert = require("node:assert/strict");
const { isDeepStrictEqual } = require("node:util");

const title = "Paper plane workshop";
const date = "Sat 13 Feb 2027";
const start = "18:00 UTC";
const channelName = "#announcements";
const views = [
  {
    value: "card", label: "Event card", title, detail: "Fold a glider and compare flight times.",
    fields: [["Date", date], ["Starts", start]],
  },
  {
    value: "channel", label: "Channel line", title: `${title} · ${date} · ${start}`,
    detail: "", fields: [],
  },
  {
    value: "signup", label: "Signups", title: "Signup responses", detail: title,
    fields: [["Going", "8"], ["Maybe", "3"], ["Declined", "1"], ["Waitlisted", "2"]],
  },
  {
    value: "waitlist", label: "Waitlist", title: "Workshop waitlist",
    detail: "This example assigns no seats or queue positions.", fields: [["Event", title], ["Waitlisted", "2"]],
  },
  {
    value: "reminder", label: "Reminder", title: "Workshop reminder", detail: `${title} starts at ${start}.`,
    fields: [["Date", date], ["Reminder", "17:45 UTC"]],
  },
];

// Check the whole client projection without echoing unexpected data into logs.
function inspectEventSample(body) {
  let found = 0;
  for (const row of body.split("\n")) {
    if (!row.includes('"eventSample"')) continue;
    JSON.parse(row.slice(row.indexOf(":") + 1), (_, value) => {
      if (value && typeof value === "object" && Object.hasOwn(value, "eventSample")) {
        found++;
        assert.ok(isDeepStrictEqual(value, { eventSample: { channelName, views } }), "Unexpected event sample props");
      }
      return value;
    });
  }
  assert.equal(found, 1);
}

async function checkEventSample({ page, width, interact }) {
  const card = page.getByRole("region", { name: "Event studio example", exact: true });
  const group = card.getByRole("group", { name: "Example view", exact: true });
  const radios = group.getByRole("radio");
  const panel = card.locator('div[aria-live="polite"][aria-atomic="true"]');
  await panel.waitFor();
  const actions = card.locator("a, button, form, select, textarea, [role=button], [role=link], [contenteditable]");
  assert.equal(await actions.count(), 0);
  assert.equal(await card.locator("input").count(), views.length);
  assert.deepEqual(await radios.evaluateAll(inputs => inputs.map(input => {
    const label = input.labels[0];
    const box = label.getBoundingClientRect();
    const dot = input.getBoundingClientRect();
    const fits = dot.width > 0 && dot.height > 0 && box.width >= 44 && box.height >= 44 &&
      label.scrollWidth <= label.clientWidth + 1 && label.scrollHeight <= label.clientHeight + 1 &&
      dot.left >= box.left && dot.right <= box.right && dot.top >= box.top && dot.bottom <= box.bottom;
    return [input.type, input.value, label.innerText.trim(), input.matches(":enabled"), fits];
  })), views.map(view => ["radio", view.value, view.label, true, true]));

  async function state(view) {
    await panel.getByRole("heading", { level: 3, name: view.title, exact: true }).waitFor();
    assert.deepEqual(await group.locator("input:checked").evaluateAll(rows => rows.map(row => row.value)), [view.value]);
    assert.deepEqual(await panel.locator("dl > div").evaluateAll(rows => rows.map(row => [
      row.querySelector(":scope > dt")?.innerText, row.querySelector(":scope > dt + dd")?.innerText,
    ])), view.fields);
    const expected = [channelName, view.title, view.detail, ...view.fields.flat()].filter(Boolean).join(" ");
    assert.equal((await panel.innerText()).replace(/\s+/g, " ").trim(), expected);
  }

  await state(views[0]);
  if (!interact) return;
  if (width >= 1024) await radios.first().focus();
  // Move back to the card once so every option is actively selected.
  for (const [index, view] of [views[1], ...views].entries()) {
    if (width < 1024) await group.getByText(view.label, { exact: true }).tap();
    else {
      await page.keyboard.press(index === 1 ? "ArrowLeft" : "ArrowRight");
      const selected = group.getByRole("radio", { name: view.label, exact: true });
      assert.ok(await selected.evaluate(el => el.matches(":focus-visible")));
    }
    await state(view);
  }
  // The destination controls must leave the example alone until the server switch.
  return async () => state(views.at(-1));
}

module.exports = { inspectEventSample, checkEventSample };
