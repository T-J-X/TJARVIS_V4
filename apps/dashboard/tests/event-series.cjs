"use strict";

const assert = require("node:assert/strict");
const { expect } = require("playwright/test");

function eventSeries(page, width) {
  const main = page.getByRole("main");
  const studio = main.getByRole("region", { name: "Event studio", exact: true });
  const editor = studio.getByRole("region", { name: "Schedule", exact: true });
  const preview = studio.getByRole("region", { name: "Event studio example", exact: true });
  const dates = studio.getByRole("combobox", { name: "Preview date", exact: true });
  const zone = editor.getByRole("combobox", { name: "Event time zone", exact: true });
  const field = name => editor.getByLabel(name, { exact: true });
  const mode = name => editor.getByRole("radio", { name, exact: true });
  const view = name => preview.getByRole("radio", { name, exact: true });
  const button = name => studio.getByRole("button", { name, exact: true });
  const activate = control => width < 1024 ? control.tap() : control.press("Enter");
  const fields = preview.locator("dd");
  const ongoing = field("No end date for this series");

  async function fresh() {
    await expect(mode("Once")).toBeChecked();
    await expect(mode("15 minutes before")).toBeChecked();
    await expect(dates).toHaveCount(0);
    await expect(field("Total events")).toHaveCount(0);
    await expect(ongoing).toHaveCount(0);
    await expect(zone).toBeEnabled();
    await expect(zone).toHaveValue("UTC");
  }

  async function exercise() {
    const before = page.url();
    const requests = [];
    const capture = request => {
      if (!new URL(request.url()).pathname.startsWith("/_next/static/")) requests.push(request.method());
    };
    page.on("request", capture);
    try {
      await activate(button("Reset schedule"));
      await fresh();
      await zone.selectOption("Europe/Berlin");
      await expect(mode("Weekly")).toBeDisabled();
      await expect(mode("Daily")).toBeDisabled();
      await zone.selectOption("UTC");
      await field("Start date").fill("2028-02-16");
      if (width < 1024) await mode("Weekly").tap();
      else {
        await mode("Once").press("ArrowRight");
        await mode("Daily").press("ArrowRight");
      }
      await expect(mode("Weekly")).toBeChecked();
      await expect(zone).toBeDisabled();
      await expect(field("Wednesday")).toBeDisabled();
      await expect(field("Wednesday")).toBeChecked();
      await field("Every (weeks)").fill("2");
      await field("Friday").check();
      await field("Monday").check();
      await expect(dates.locator("option")).toHaveText([
        "Wed 16 Feb 2028", "Fri 18 Feb 2028", "Mon 28 Feb 2028",
        "Wed 1 Mar 2028", "Fri 3 Mar 2028", "Mon 13 Mar 2028",
      ]);
      await expect(button("Previous occurrence")).toBeDisabled();
      const nearby = studio.getByRole("group", { name: "Nearby dates", exact: true });
      if (width >= 768) {
        await expect(nearby.getByRole("button")).toHaveCount(6);
        const day = button("Preview Mon 28 Feb 2028");
        await activate(day);
        await expect(day).toHaveAttribute("aria-pressed", "true");
        await expect(dates).toHaveValue("2");
      } else {
        await expect(nearby).toHaveCount(0);
      }
      await dates.selectOption("5");
      await expect(button("Next occurrence")).toBeDisabled();
      if (width < 1024) await ongoing.tap();
      else await ongoing.press("Space");
      await expect(ongoing).toBeChecked();
      await expect(field("Total events")).toBeDisabled();
      await expect(field("Total events")).toHaveValue("");
      await expect(dates).toHaveValue("0");
      await expect(dates.locator("option")).toHaveCount(79);
      await expect(studio.locator("#repeat-range")).toContainText("79 dates");
      await dates.selectOption("78");
      await expect(button("Next occurrence")).toBeDisabled();
      await expect(fields).toHaveText(["Wed 14 Feb 2029", "17:45 UTC"]);
      if (width < 1024) await mode("1 hour before").tap();
      else await mode("15 minutes before").press("ArrowLeft");
      await expect(mode("1 hour before")).toBeChecked();
      await expect(dates).toHaveValue("78");
      await expect(fields).toHaveText(["Wed 14 Feb 2029", "17:00 UTC"]);
      await mode("15 minutes before").check();
      await ongoing.uncheck();
      await expect(field("Total events")).toHaveValue("6");
      await expect(studio.locator("#repeat-range")).toHaveCount(0);
      await expect(dates.locator("option")).toHaveCount(6);
      await expect(dates).toHaveValue("0");
      await dates.selectOption("5");
      await activate(button("Previous occurrence"));
      await expect(dates).toHaveValue("4");
      await expect(view("Reminder")).toBeChecked();
      await expect(fields).toHaveText(["Fri 3 Mar 2028", "17:45 UTC"]);
      await field("Start time").fill("00:05");
      await expect(dates).toHaveValue("0");
      await dates.selectOption("2");
      await activate(button("Next occurrence"));
      await expect(fields).toHaveText(["Tue 29 Feb 2028", "23:50 UTC"]);
      for (const [lead, day, clock, instant] of [
        ["24 hours before", "Tue 29 Feb 2028", "00:05 UTC", "2028-02-29T00:05:00.000Z"],
        ["At event start", "Wed 1 Mar 2028", "00:05 UTC", "2028-03-01T00:05:00.000Z"],
      ]) {
        await mode(lead).check();
        await expect(dates).toHaveValue("3");
        await expect(view("Reminder")).toBeChecked();
        await expect(fields).toHaveText([day, clock]);
        await expect(studio.locator("time")).toHaveAttribute("datetime", instant);
        await expect(studio.locator("code")).toHaveText(`<t:${Date.parse(instant) / 1000}:F>`);
      }
      for (const label of ["Signups", "Waitlist"]) {
        await view(label).check();
        await expect(preview).toContainText(/No (signup|waitlist) data is available/);
        await expect(fields).toHaveText(["Wed 1 Mar 2028", "00:05 UTC"]);
      }
      for (const [name, bad] of [["Total events", "0"], ["Every (weeks)", "1.5"]]) {
        await field(name).fill(bad);
        await expect(editor.getByRole("alert")).toBeVisible();
        await expect(field(name)).toHaveAttribute("aria-invalid", "true");
        await expect(dates).toHaveCount(0);
        await expect(fields).toHaveCount(0);
        await expect(editor.locator("[data-start]")).toHaveCount(0);
        await expect(editor.locator("[data-reminder]")).toHaveCount(0);
        await field(name).fill("1");
      }
      await field("Total events").fill("2147483647");
      await mode("Daily").check();
      await expect(field("Monday")).toHaveCount(0);
      await expect(dates.locator("option")).toHaveCount(366);
      await expect(studio.locator("#repeat-range")).toContainText("366 dates");
      await expect(main.getByRole("combobox", { name: "Target channel" })).toHaveValue("#general");
      await expect(main.locator(".permission-levels dd")).toHaveText(["Edit", "Edit"]);
      await expect(main.getByRole("button", { name: /save|test|publish|send/i })).toHaveCount(0);
      // Leave a different date selected for the same-document guild switch.
      await dates.selectOption("365");
      await expect(mode("At event start")).toBeChecked();
      await expect(fields).toHaveText(["Thu 15 Feb 2029", "00:05 UTC"]);
      assert.equal(page.url(), before);
      assert.deepEqual(requests, []);
    } finally {
      page.off("request", capture);
    }
  }
  return { exercise, fresh };
}

module.exports = { eventSeries };
