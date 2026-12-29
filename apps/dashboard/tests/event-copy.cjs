"use strict";

const assert = require("node:assert/strict");
const { expect } = require("playwright/test");
const { teams: [a, b], edit_b: edited } = require("./fixtures/reset-slots.json");

async function checkEventCopy({ page, width, fits, path }) {
  const main = page.getByRole("main");
  const by = (parent, role, name) => parent.getByRole(role, { name, exact: true });
  const studio = by(main, "region", "Event studio");
  const editor = by(studio, "region", "Schedule");
  const example = by(studio, "region", "Event studio example");
  const panel = example.locator('[aria-live="polite"][aria-atomic="true"]');
  const field = name => editor.getByLabel(name, { exact: true });
  const view = name => by(example, "radio", name).check();
  const button = name => by(studio, "button", name);
  const activate = item => width < 1024 ? item.tap() : item.press("Enter");
  const duplicate = button("Duplicate schedule");
  const discard = button("Discard copy");
  const available = studio.getByRole("button", { name: "Duplicate schedule", exact: true, disabled: false });
  const picker = by(studio, "combobox", "Editing schedule");
  const dates = by(studio, "combobox", "Preview date");
  const zone = by(editor, "combobox", "Event time zone");
  const channel = by(main, "combobox", "Target channel");
  const alias = by(main, "combobox", "Webhook alias");
  const clock = field("Start time");
  const end = field("Add end time");
  const notice = field("15 minutes before");
  const inherited = /#announcements|#general|primary-events|global-fallback|Paper plane workshop|Fold a glider|Workshop (reminder|waitlist)|Signup responses/i;
  const before = page.url();
  let requests = 0;
  const record = () => { requests++; };

  async function layout(...controls) {
    for (const control of controls) {
      await expect(control).toBeVisible();
      assert.ok(await control.evaluate(el => {
        const box = el.getBoundingClientRect();
        return box.width >= 44 && box.height >= 44 && el.scrollWidth <= el.clientWidth + 1 &&
          el.scrollHeight <= el.clientHeight + 1;
      }), "The schedule controls must fit and remain usable by touch.");
    }
    await fits(path);
  }

  async function originalOnly() {
    await expect(picker).toHaveCount(0);
    await expect(discard).toHaveCount(0);
    await expect(duplicate).toBeEnabled();
  }

  async function copyCard() {
    await view("Event card");
    await expect(panel.locator("h3")).toHaveText("New event");
    await expect(panel).toContainText("No destination");
    await expect(picker).toHaveValue("copy");
    await expect(available).toHaveCount(0);
    await expect(studio.getByRole("button", { name: /save|publish|test|send/i })).toHaveCount(0);
  }

  async function switchTo(value) {
    if (width < 1024) {
      await picker.tap();
      await picker.selectOption(value);
    } else {
      await picker.press(value === "original" ? "ArrowUp" : "ArrowDown");
    }
    await expect(picker).toHaveValue(value);
    await expect(available).toHaveCount(0);
  }

  async function start(slot) {
    const [date, time] = slot.start_utc.split("T");
    await field("Start date").fill(date);
    await clock.fill(time);
  }

  async function checkSlot(slot) {
    await expect(zone).toHaveValue("UTC");
    await expect(notice).toBeChecked();
    await expect(dates).toHaveValue("0");
    for (const [name, key] of [["Event card", "start"], ["Reminder", "reminder"]]) {
      await view(name);
      const utc = slot[key + "_utc"] + ":00.000Z";
      await expect(editor.locator("[data-" + key + "]")).toHaveAttribute("data-" + key, utc);
      await expect(studio.locator("time")).toHaveAttribute("datetime", utc);
      await expect(studio.locator("code")).toHaveText(slot[key + "_discord"]);
    }
  }

  async function pattern(index) {
    await expect(zone).toHaveValue("Europe/London");
    await expect(field("Weekly")).toBeChecked();
    await expect(field("Sunday")).toBeChecked();
    await expect(field("Every (weeks)")).toHaveValue("2");
    await expect(field("Total events")).toHaveValue("4");
    await expect(field("1 hour before")).toBeChecked();
    await expect(editor.locator("[data-end]")).toHaveAttribute("data-end", "2027-01-02T23:30:00.000Z");
    await expect(dates).toHaveValue(index);
    await view("Reminder");
    await expect(studio.locator("time")).toHaveAttribute("datetime",
      index === "0" ? "2027-01-02T22:00:00.000Z" : "2027-01-03T22:00:00.000Z");
  }

  async function weeklySlot(slot) {
    await field("Sunday").uncheck();
    await field("Every (weeks)").fill("1");
    await field("Total events").fill("44");
    await zone.selectOption("UTC");
    await notice.check();
    await start(slot);
    await checkSlot(slot);
  }

  page.on("request", record);
  try {
    await originalOnly();
    await layout(duplicate);
    await clock.clear();
    await expect(editor.getByRole("alert")).toBeVisible();
    await expect(duplicate).toBeDisabled();
    await activate(button("Reset schedule"));
    await channel.selectOption("#general");
    await alias.selectOption("global-fallback");

    // Only the original one-off example has signup totals. A series alone
    // would mask accidental reuse of that roster.
    await activate(duplicate);
    await copyCard();
    await layout(picker, discard);
    assert.deepEqual(await picker.evaluate(el => Array.from(el.options, o => o.value)), ["original", "copy"]);
    for (const label of ["Event card", "Channel line", "Signups", "Waitlist", "Reminder"]) {
      await view(label);
      await expect(example).not.toContainText(inherited);
      await expect(panel).not.toContainText(/(?:Going|Maybe|Declined|Waitlisted)\s*\d+/i);
      await expect(panel.locator("dd").filter({ hasText: /^\s*\d+\s*$/ })).toHaveCount(0);
    }
    await activate(discard);
    await originalOnly();
    await view("Signups");
    await expect(panel.locator("dd")).toHaveText(["8", "3", "1", "2"]);

    // Discarding a copy cannot repair an invalid original. Its disabled
    // duplicate button cannot receive keyboard focus, so return to Schedule.
    await activate(duplicate);
    await expect(picker).toBeFocused();
    await switchTo("original");
    await clock.clear();
    await expect(editor.getByRole("alert")).toBeVisible();
    await switchTo("copy");
    await copyCard();
    await activate(discard);
    await expect(duplicate).toBeDisabled();
    await expect(by(editor, "heading", "Schedule")).toBeFocused();
    await expect(clock).toHaveValue("");
    await expect(studio.locator("time, code")).toHaveCount(0);
    await activate(button("Reset schedule"));
    await originalOnly();

    // Copy a non-default rule while viewing its second date.
    await start(a);
    await end.check();
    await expect(duplicate).toBeDisabled();
    await field("End time").fill("23:30");
    await zone.selectOption("Europe/London");
    await field("Weekly").check();
    await field("Sunday").check();
    await field("Every (weeks)").fill("2");
    await field("Total events").fill("4");
    await field("1 hour before").check();
    await activate(button("Next occurrence"));
    await pattern("1");
    await activate(duplicate);
    await copyCard();
    await pattern("0");
    await end.uncheck();
    await weeklySlot(b);
    await activate(button("Next occurrence"));
    await switchTo("original");
    await pattern("1");
    await weeklySlot(a);
    await dates.selectOption("2");
    await switchTo("copy");
    await expect(dates).toHaveValue("1");
    await expect(end).not.toBeChecked();
    await view("Reminder");
    await expect(studio.locator("time")).toHaveAttribute("datetime", "2027-01-10T00:45:00.000Z");
    await start(edited);
    await checkSlot(edited);
    await clock.clear();
    await expect(editor.getByRole("alert")).toBeVisible();
    await expect(studio.locator("time, code, [data-start], [data-end], [data-reminder]")).toHaveCount(0);
    await expect(panel.locator("h3, dd")).toHaveCount(0);
    await expect(dates).toHaveCount(0);
    await layout(picker, discard);

    await activate(discard);
    await originalOnly();
    await expect(dates).toHaveValue("2");
    await expect(end).toBeChecked();
    await view("Reminder");
    await expect(studio.locator("time")).toHaveAttribute("datetime", "2027-01-16T22:45:00.000Z");
    await expect(channel).toHaveValue("#general");
    await expect(alias).toHaveValue("global-fallback");
    await activate(by(main, "button", "Reset selection"));
    await activate(button("Reset schedule"));
    await view("Event card");
    await expect(panel.locator("h3")).toHaveText("Paper plane workshop");
    await expect(panel).toContainText("#announcements");
    await expect(editor.locator("[data-start]")).toHaveAttribute("data-start", "2027-02-13T18:00:00.000Z");
    await expect(field("Once")).toBeChecked();
    await expect(zone).toHaveValue("UTC");
    await expect(dates).toHaveCount(0);
    await expect(end).not.toBeChecked();
    await expect(notice).toBeChecked();
    await expect(channel).toHaveValue("");
    await expect(alias).toHaveValue("");
    await fits(path);
    assert.equal(page.url(), before);
    assert.equal(requests, 0);
  } finally {
    page.off("request", record);
  }
}

module.exports = { checkEventCopy };
