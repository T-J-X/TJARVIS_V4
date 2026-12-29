"use strict";

const assert = require("node:assert/strict");
const { expect } = require("playwright/test");
const reset = require("./fixtures/reset-slots.json");

async function checkEventSchedule({ page, width, fits, path }) {
  const main = page.getByRole("main");
  const editor = main.getByRole("region", { name: "Schedule", exact: true });
  const panel = main.getByRole("region", { name: "Event studio example", exact: true });
  const preview = panel.locator('[aria-live="polite"]');
  const studio = main.getByRole("region", { name: "Event studio", exact: true });
  const token = studio.locator("code");
  const local = studio.locator("time");
  const control = name => editor.getByLabel(name, { exact: true });
  const zone = editor.getByRole("combobox", { name: "Event time zone", exact: true });
  const date = control("Start date");
  const time = control("Start time");
  const checkbox = control("Add end time");
  const invalid = editor.getByRole("alert");
  const instant = editor.locator("[data-start]");
  const before = page.url();
  const traffic = [];
  const record = request => {
    if (!new URL(request.url()).pathname.startsWith("/_next/static/")) traffic.push(request.method());
  };
  const press = async item => width < 1024 ? item.tap() : item.press("Enter");

  async function error(pattern) {
    await expect(invalid).toHaveText(pattern);
    assert.equal(await editor.locator("[data-start], [data-end]").count(), 0);
    assert.equal(await preview.locator("dd, h3").count(), 0);
    await expect(token).toHaveCount(0);
    await expect(local).toHaveCount(0);
    assert.ok(await editor.locator('[aria-invalid="true"][aria-describedby="schedule-error"]').count());
    await fits(path);
  }
  page.on("request", record);
  try {
    await expect(zone).toHaveValue("UTC");
    await expect(instant).toHaveAttribute("data-start", "2027-02-13T18:00:00.000Z");
    await expect(panel.getByRole("radio", { name: "Reminder" })).toBeChecked();
    assert.equal(await main.locator("form, textarea, [type=submit]").count(), 0);
    assert.equal(await main.getByRole("button", { name: /save|test|publish|send/i }).count(), 0);
    for (const field of [zone, date, time]) assert.ok((await field.boundingBox()).height >= 44);
    const longest = await zone.evaluate(select => Array.from(select.options, item => item.value)
      .sort((a, b) => b.length - a.length)[0]);
    assert.ok(longest.length > 23);
    await zone.selectOption(longest);
    await expect(editor.locator("#zone-hint bdi")).toHaveText(longest.replaceAll("_", " "));
    await fits(path);
    await zone.selectOption("UTC");
    await expect(editor.locator("#zone-hint bdi")).toHaveCount(0);
    const next = editor.getByRole("button", { name: "Next week" });
    if (await next.isVisible()) {
      await press(next);
      await expect(date).toHaveValue("2027-02-20");
      await press(editor.getByRole("button", { name: "Previous week" }));
      await expect(date).toHaveValue("2027-02-13");
      const day = editor.getByRole("radio", { name: "Sun 14 Feb 2027" });
      if (width < 1024) await day.tap();
      else await editor.getByRole("radio", { name: "Sat 13 Feb 2027" }).press("ArrowRight");
      await expect(date).toHaveValue("2027-02-14");
    }

    await date.fill("2027-03-14");
    await time.fill("02:30");
    await zone.selectOption("America/New_York");
    await expect(time).toHaveValue("02:30");
    await error(/does not exist/);
    await date.fill("2027-11-07");
    await time.fill("01:30");
    await error(/occurs twice/);
    await date.fill("2027-03-14");
    await time.fill("03:15");
    await expect(instant).toHaveAttribute("data-start", "2027-03-14T07:15:00.000Z");
    await expect(preview.locator("dd")).toHaveText(["Sun 14 Mar 2027", "07:00 UTC"]);
    await checkbox.check();
    await error(/valid end/);
    await control("End time").fill("03:00");
    await error(/after the start/);
    await control("End time").fill("04:00");
    await expect(editor.locator("[data-end]")).toHaveAttribute("data-end", "2027-03-14T08:00:00.000Z");
    const jump = editor.getByRole("button", { name: "View preview" });
    if (await jump.isVisible()) {
      await press(jump);
      await expect(main.locator("#studio-output")).toBeFocused();
    }
    await panel.getByRole("radio", { name: "Event card" }).check();
    await expect(preview.locator("dd")).toHaveText(["Sun 14 Mar 2027", "07:15 UTC", "08:00 UTC"]);
    await panel.getByRole("radio", { name: "Channel line" }).check();
    await expect(preview).toContainText("07:15 UTC – 08:00 UTC");
    await checkbox.uncheck();
    await expect(editor.locator("[data-end]")).toHaveCount(0);
    await expect(preview).not.toContainText("08:00 UTC");
    await time.clear();
    await error(/valid start/);
    await time.fill("03:15");
    await expect(preview).toContainText("07:15 UTC");
    await expect(preview).not.toContainText("08:00 UTC");
    assert.equal(await main.getByRole("combobox", { name: "Target channel" }).inputValue(), "#general");
    await expect(preview).toContainText("#announcements");
    const back = main.getByRole("button", { name: "Edit schedule" });
    if (await back.isVisible()) {
      await press(back);
      await expect(main.locator("#workshop-schedule")).toBeFocused();
    }
    await press(editor.getByRole("button", { name: "Reset schedule" }));
    await expect(checkbox).not.toBeChecked();
    await expect(zone).toHaveValue("UTC");
    await expect(instant).toHaveAttribute("data-start", "2027-02-13T18:00:00.000Z");
    for (const slot of [...reset.teams, reset.edit_b, reset.teams[0]]) {
      const [day, start] = slot.start_utc.split("T");
      await date.fill(day);
      await time.fill(start);
      for (const [name, key] of [["Event card", "start"], ["Reminder", "reminder"]]) {
        await panel.getByRole("radio", { name, exact: true }).check();
        const utc = slot[key + "_utc"];
        await expect(preview.locator("dd").last()).toHaveText(utc.slice(11) + " UTC");
        await expect(token).toHaveText(slot[key + "_discord"]);
        await expect(local).toHaveAttribute("datetime", utc + ":00.000Z");
        await expect(local).toContainText("GMT");
      }
    }
    await time.clear();
    await error(/valid start/);
    await press(editor.getByRole("button", { name: "Reset schedule" }));
    await expect(local).toHaveAttribute("datetime", "2027-02-13T17:45:00.000Z");
    // Leave a changed draft before the existing same-document server switch.
    await time.fill("00:05");
    await panel.getByRole("radio", { name: "Reminder" }).check();
    await expect(preview.locator("dd")).toHaveText(["Fri 12 Feb 2027", "23:50 UTC"]);
    assert.equal(page.url(), before);
    assert.deepEqual(traffic, []);
    await fits(path);
  } finally {
    page.off("request", record);
  }
}

module.exports = { checkEventSchedule };
