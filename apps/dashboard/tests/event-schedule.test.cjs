"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample, schedule } = require("./example-fixtures.cjs");
const cases = require("./fixtures/workshop-minutes.json");

function at(local, zone) {
  const result = schedule.resolveEventMinute(local, zone);
  return result.ok ? new Date(result.instant).toISOString() : result.issue;
}

test("one-off wall times match independent IANA examples across clock changes and date rollovers", () => {
  // Synthetic expectations checked with Python zoneinfo (tzdata 2026c),
  // independently of the JS resolver. Pacific/Apia skips a whole day.
  assert.equal(cases.length, 69);
  assert.equal(new Set(cases.map(c => c.zone)).size, 10);
  const before = process.env.TZ;
  try {
    for (const host of ["Pacific/Honolulu", "Europe/Berlin", "Asia/Tokyo"]) {
      process.env.TZ = host;
      for (const { local, zone, expected } of cases) {
        assert.equal(at(local, zone), expected, host + " / " + local + " " + zone);
      }
    }
  } finally {
    if (before === undefined) delete process.env.TZ;
    else process.env.TZ = before;
  }
});

test("incomplete fields, browser normalization, invalid zones and pasted instants never get a fallback", () => {
  for (const value of [null, 0, undefined, "", "T", "2027-11-15", "2026-02-29T09:30", "2028-02-30T02:00",
    "0000-05-16T09:30", "2028-02-29T24:00", "2028-02-29T02:60", "2028-02-29T0:30",
    "2027-10-12T08:00Z", "2027-10-12T08:00:00", "2027-10-12T08:00+01:00"]) {
    assert.equal(at(value, "UTC"), "invalid");
  }
  for (const zone of [null, undefined, ["UTC"], "", " ", "*", "local", "UTC ", "+04", "Other/Unknown"]) {
    assert.equal(at("2028-02-29T09:30", zone), "zone");
  }
  assert.equal(at("2028-02-29T09:30", "UTC"), "2028-02-29T09:30:00.000Z");
  const historical = schedule.resolveEventMinute("1899-01-01T06:00", "Europe/Paris");
  assert.equal(schedule.clockLabel(historical.instant), "05:50:39");
  const earliest = schedule.workshopSchedule({ start: "0001-01-01T00:00", zone: "UTC" });
  assert.match(schedule.calendarLabel(earliest.times.reminder), /1 BC/);
  assert.doesNotMatch(schedule.calendarLabel(earliest.times.start), /BC/);
});

test("an end can be omitted, but a requested end must resolve uniquely after the start", () => {
  const base = { start: "2027-03-14T01:45", zone: "America/New_York" };
  const result = schedule.workshopSchedule(base);
  assert.ok(result.ok && !Object.hasOwn(result.times, "end"));
  for (const [end, issue] of [
    ["2027-03-14T", "invalid"], [null, "invalid"], [base.start, "order"],
    ["2027-03-14T01:44", "order"], ["2027-03-14T02:15", "gap"], ["2027-11-07T01:30", "fold"],
  ]) {
    const check = schedule.workshopSchedule({ ...base, end });
    assert.deepEqual([check.ok, check.field, check.issue], [false, "end", issue]);
    assert.ok(!("times" in check));
  }
  const valid = schedule.workshopSchedule({ ...base, end: "2027-03-14T03:15" });
  assert.equal(valid.times.end - valid.times.start, 30 * 60_000);
});

test("one UTC schedule drives the card, channel and prior-day reminder independently of signups", () => {
  const { eventStudioExample, first } = sample();
  const { views } = eventStudioExample(first, "events");
  const original = structuredClone(views);
  const day = schedule.workshopSchedule({ zone: "Asia/Kathmandu", start: "2028-03-01T05:50", end: "2028-03-02T06:00" });
  const [card, channel, signup, waitlist, reminder] = schedule.scheduleViews(views, day.times);
  assert.deepEqual(card.fields, [["Date", "Wed 1 Mar 2028"], ["Starts", "00:05 UTC"], ["Ends", "Thu 2 Mar 2028 · 00:15 UTC"]]);
  assert.equal(channel.title, "Paper plane workshop · Wed 1 Mar 2028 · 00:05 UTC – Thu 2 Mar 2028 · 00:15 UTC");
  assert.deepEqual([signup, waitlist], views.slice(2, 4));
  assert.deepEqual(reminder.fields, [["Date", "Tue 29 Feb 2028"], ["Reminder", "23:50 UTC"]]);
  assert.equal(reminder.detail, "Paper plane workshop starts on Wed 1 Mar 2028 at 00:05 UTC.");
  assert.deepEqual(views, original);
});

test("a reminder is elapsed time before the resolved start, including both London clock changes", () => {
  assert.deepEqual(schedule.workshopNotices.map(([minutes]) => minutes), [1440, 60, 15, 0]);
  const zone = "Europe/London";
  for (const [start, utc] of [["2027-03-28T02:00", "2027-03-28T01:00Z"], ["2027-10-31T02:00", "2027-10-31T02:00Z"]]) {
    const draft = { start, zone };
    const instant = Date.parse(utc);
    for (const lead of [1440, 60, 15, 0]) {
      const { times } = schedule.workshopSchedule(draft, lead);
      assert.deepEqual(times, { start: instant, reminder: instant - lead * 60_000 });
      assert.equal(schedule.discordEventTimestamp(times.reminder), `<t:${instant / 1000 - lead * 60}:F>`);
    }
    assert.deepEqual(schedule.workshopSchedule(draft), schedule.workshopSchedule(draft, 15));
  }
  for (const start of ["2027-03-28T01:15", "2027-10-31T01:15"]) {
    assert.equal(schedule.workshopSchedule({ start, zone }, 0).times, undefined);
  }
  for (const lead of [-1, 0.5, 30, 1441, NaN, Infinity, null, false, "", "15", [60]]) {
    const bad = schedule.workshopSchedule(schedule.workshopDraft, lead);
    assert.deepEqual([bad.ok, bad.field, bad.times], [false, "notice", undefined]);
  }
  const earliest = schedule.workshopSchedule({ start: "0001-01-01T00:00", zone: "UTC" }, 1440);
  assert.equal(schedule.discordEventTimestamp(earliest.times.reminder), undefined);
});

test("week navigation preserves local calendar dates across year boundaries and daylight saving", () => {
  const first = schedule.workshopWeek("2027-01-01T18:00");
  assert.equal(first.days[0].date, "2026-12-28");
  assert.equal(first.days.at(-1).date, "2027-01-03");
  const transition = schedule.workshopWeek("2027-03-28T18:00");
  assert.equal(transition.previous, "2027-03-21");
  assert.equal(transition.next, "2027-04-04");
  assert.equal(transition.days.at(-1).name, "Sun 28 Mar 2027");
  assert.equal(schedule.workshopWeek("T18:00"), undefined);
});
