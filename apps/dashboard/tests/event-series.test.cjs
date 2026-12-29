"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample, schedule: { calendarLabel, workshopDraft, workshopSchedule }, series } = require("./example-fixtures.cjs");
const cases = require("./fixtures/workshop-series.json");
const { anchorDay, occurrenceViews, once, workshopPlan } = series;
const daily = { ...once, mode: "daily" };
const weekly = { ...once, mode: "weekly" };
const day = 86_400_000;

test("the studio produces the same UTC rule, dates and ends as the Rust preview cases", () => {
  assert.equal(cases.length, 15);
  assert.equal(cases.filter(example => example.count === null).length, 3);
  for (const { start, first, duration, mode, interval, count, extraDays, rule, days } of cases) {
    const end = duration === null ? undefined : new Date((first + duration * 60) * 1000).toISOString().slice(0, 16);
    const plan = workshopPlan({ start, end, zone: "UTC" }, {
      mode, interval, count: count ?? "6", ongoing: count === null, extraDays,
    });
    assert.ok(plan.ok);
    assert.equal(plan.rule, rule);
    assert.equal(plan.total, count === null ? null : Number(count));
    assert.deepEqual(plan.dates, days.map(offset => {
      const at = first * 1000 + offset * day;
      const slot = { start: at, reminder: at - 15 * 60_000 };
      if (duration !== null) slot.end = at + duration * 60_000;
      return slot;
    }));
  }
});

test("changing the reminder preserves every start, duration, rule and preview limit", () => {
  const draft = { start: "2028-02-28T00:05", end: "2028-02-28T01:00", zone: "UTC" };
  for (const mode of [once, daily, weekly, { ...daily, ongoing: true }, { ...weekly, ongoing: true }]) {
    const plan = workshopPlan(draft, mode);
    for (const lead of [0, 15, 60, 1440]) {
      const expected = plan.dates.map(slot => ({ ...slot, reminder: slot.start - lead * 60_000 }));
      assert.deepEqual(workshopPlan(draft, mode, lead), { ...plan, dates: expected });
    }
    const bad = workshopPlan(draft, mode, 45);
    assert.deepEqual([bad.ok, bad.field, bad.dates, bad.rule], [false, "notice", undefined, undefined]);
  }
});

test("no slot survives an invalid schedule, interval, count, weekday or unsupported zone", () => {
  function invalid(draft, options, field) {
    const plan = workshopPlan(draft, options);
    assert.equal(plan.ok, false);
    assert.equal(plan.field, field);
    assert.equal(plan.dates, undefined);
    assert.equal(plan.rule, undefined);
  }
  for (const name of ["count", "interval"]) {
    for (const value of ["", " ", "-3", "2.5", "1e3", "0", "1\n", "2147483648", 2, null]) {
      invalid(workshopDraft, { ...weekly, [name]: value }, name);
    }
  }
  invalid({ ...workshopDraft, start: "2027-02-29T12:00" }, weekly, "start");
  invalid({ ...workshopDraft, end: workshopDraft.start }, weekly, "end");
  invalid({ ...workshopDraft, start: "9999-12-31T18:00" }, daily, "count");
  invalid({ start: "9999-12-30T23:00", end: "9999-12-31T01:00", zone: "UTC" }, { ...daily, count: "2" }, "count");
  invalid({ ...workshopDraft, zone: "Unknown/Region" }, weekly, "zone");
  invalid({ start: "9999-12-31T00:15", zone: "Asia/Tokyo" }, daily, "count");
  invalid(workshopDraft, { ...daily, mode: "monthly" }, "mode");
  invalid(workshopDraft, { ...daily, extraDays: [1] }, "mode");
  for (const extraDays of [undefined, null, [0, 0], [2.3], [-1], [7], new Array(1), ["1"]]) {
    invalid(workshopDraft, { ...weekly, extraDays }, "mode");
  }
});

test("the first date stays selected and repeat days are ordered from Monday", () => {
  assert.equal(anchorDay("2027-02-13T"), undefined);
  assert.equal(anchorDay(workshopDraft.start), 5);
  const settings = { ...weekly, extraDays: [6, 0, 5] };
  const plan = workshopPlan(workshopDraft, settings);
  assert.equal(plan.rule, "FREQ=WEEKLY;INTERVAL=1;COUNT=6;BYDAY=MO,SA,SU");
  const changed = workshopPlan({ ...workshopDraft, start: "2027-02-15T18:00" }, settings);
  assert.equal(changed.dates[0].start, plan.dates[0].start + 2 * day);
  assert.equal(changed.dates[1].start, plan.dates[0].start + 7 * day);
  assert.deepEqual(settings.extraDays, [6, 0, 5]);
});

test("an enormous count stays within one calendar year and a one-off ignores hidden repeat fields", () => {
  const plan = workshopPlan({ ...workshopDraft, start: "2027-03-01T00:00" }, { ...daily, count: "2147483647" });
  assert.equal(plan.dates.length, 366);
  assert.equal(new Date(plan.dates.at(-1).start).toISOString(), "2028-02-29T00:00:00.000Z");
  const one = { ...workshopDraft, zone: "America/New_York" };
  assert.deepEqual(workshopPlan(one, { ...once, count: "", interval: "" }),
    { ok: true, dates: [workshopSchedule(one).times], total: 1 });
});

test("only an explicit ongoing series omits the count and stops at the preview horizon", () => {
  const ongoing = { ...daily, ongoing: true, count: "" };
  const draft = { start: "2027-03-01T00:05", zone: "UTC" };
  const plan = workshopPlan(draft, ongoing);
  assert.equal(plan.rule, "FREQ=DAILY;INTERVAL=1");
  assert.equal(plan.total, null);
  assert.equal(plan.dates.length, 366);
  assert.equal(new Date(plan.dates.at(-1).start).toISOString(), "2028-02-29T00:05:00.000Z");
  for (const value of [false, undefined, null, 1, "true", [], {}]) {
    assert.equal(workshopPlan(draft, { ...ongoing, ongoing: value }).ok, false);
  }
  assert.equal(workshopPlan(draft, { ...weekly, ongoing: "false" }).ok, false);
  assert.equal(workshopPlan(draft, { ...ongoing, interval: "" }).ok, false);
  assert.equal(workshopPlan({ ...draft, zone: "local" }, ongoing).ok, false);
  assert.equal(workshopPlan({ ...draft, start: "9999-12-31T18:00" }, ongoing).field, "start");
  assert.deepEqual(workshopPlan(draft, { ...ongoing, mode: "once" }), workshopPlan(draft, once));
});

test("daily starts follow the local clock while ends and notices keep their elapsed offsets", () => {
  // Synthetic instants checked independently with Python zoneinfo.
  for (const [zone, date, time, end, expected] of [
    ["Europe/London", "2027-03-27", "00:05", "02:05", ["2027-03-27T00:05Z", "2027-03-28T00:05Z", "2027-03-28T23:05Z"]],
    ["Europe/London", "2027-10-30", "00:05", "02:05", ["2027-10-29T23:05Z", "2027-10-30T23:05Z", "2027-11-01T00:05Z"]],
    ["Australia/Lord_Howe", "2027-04-03", "09:00", "11:00", ["2027-04-02T22:00Z", "2027-04-03T22:30Z", "2027-04-04T22:30Z"]],
  ]) {
    const draft = { zone, start: date + "T" + time, end: date + "T" + end };
    for (const lead of [0, 15, 60, 1440]) {
      const plan = workshopPlan(draft, { ...daily, count: "3" }, lead);
      assert.deepEqual(plan.dates, expected.map(utc => {
        const start = Date.parse(utc);
        return { start, end: start + 120 * 60_000, reminder: start - lead * 60_000 };
      }));
    }
  }
  const across = workshopPlan({ start: "2027-03-28T00:05", end: "2027-03-28T02:05", zone: "Europe/London" }, daily);
  assert.ok(across.dates.every(slot => slot.end - slot.start === 60 * 60_000));
});

test("weekly intervals count Monday weeks in the event zone across a UTC date and leap day", () => {
  const zone = "Asia/Tokyo";
  const plan = workshopPlan({ start: "2028-02-16T00:15", zone }, { ...weekly, interval: "2", extraDays: [4, 0] });
  assert.equal(plan.rule, "FREQ=WEEKLY;INTERVAL=2;COUNT=6;BYDAY=MO,WE,FR");
  assert.deepEqual(plan.dates.map(slot => slot.start),
    ["02-15", "02-17", "02-27", "02-29", "03-02", "03-12"].map(date => Date.parse("2028-" + date + "T15:15Z")));
  assert.equal(calendarLabel(plan.dates[2].start, zone), "Mon 28 Feb 2028");
  assert.equal(calendarLabel(plan.dates[2].start), "Sun 27 Feb 2028");
});

test("a missing or repeated selected start clears the whole series and names its local date", () => {
  const { eventStudioExample, first } = sample();
  const { views } = eventStudioExample(first, "events");
  for (const [zone, prior, invalid, time, message] of [
    ["Europe/London", "2027-03-27", "2027-03-28", "01:30", /does not exist/],
    ["Europe/London", "2027-10-30", "2027-10-31", "01:30", /occurs twice/],
    ["Australia/Lord_Howe", "2027-10-02", "2027-10-03", "02:15", /does not exist/],
  ]) {
    const draft = { start: prior + "T" + time, zone };
    for (const plan of [
      workshopPlan({ ...draft, start: invalid + "T" + time }, daily),
      workshopPlan(draft, daily),
      workshopPlan(draft, { ...weekly, extraDays: [6], ongoing: true }),
    ]) {
      assert.deepEqual([plan.ok, plan.field, plan.dates, plan.rule], [false, "start", undefined, undefined]);
      assert.ok(plan.message.includes(invalid));
      assert.match(plan.message, message);
      assert.deepEqual(occurrenceViews(views, plan, 0), []);
    }
    assert.equal(workshopPlan(draft, { ...daily, count: "1" }).dates.length, 1);
    assert.equal(workshopPlan(draft, { ...daily, interval: "2" }).dates.length, 6);
    assert.equal(workshopPlan(draft, weekly).dates.length, 6);
  }
});

test("an ongoing local series is bounded even when the local and UTC anniversaries differ", () => {
  const ongoing = { ...daily, ongoing: true };
  const start = "2027-03-01T00:05";
  const london = workshopPlan({ start, zone: "Europe/London" }, ongoing);
  assert.equal(london.total, null);
  assert.equal(london.dates.length, 366);
  assert.equal(london.dates.at(-1).start, Date.parse("2028-02-29T00:05Z"));
  const tokyo = workshopPlan({ start, zone: "Asia/Tokyo" }, ongoing);
  assert.equal(tokyo.dates.length, 365);
  assert.equal(tokyo.dates.at(-1).start, Date.parse("2028-02-27T15:05Z"));
});

test("the selected occurrence drives all five views without duplicating the original signups", () => {
  const { eventStudioExample, first } = sample();
  const { views } = eventStudioExample(first, "events");
  const plan = workshopPlan({ ...workshopDraft, start: "2028-02-28T00:05" }, daily);
  const selected = occurrenceViews(views, plan, 2);
  assert.deepEqual(selected[0].fields, [["Date", "Wed 1 Mar 2028"], ["Starts", "00:05 UTC"]]);
  assert.match(selected[1].title, /Wed 1 Mar 2028 · 00:05 UTC/);
  for (const view of selected.slice(2, 4)) {
    assert.match(view.detail, /No (signup|waitlist) data is available/);
    assert.deepEqual(view.fields, selected[0].fields);
  }
  assert.deepEqual(selected[4].fields, [["Date", "Tue 29 Feb 2028"], ["Reminder", "23:50 UTC"]]);
  for (const repeat of [{ ...weekly, count: "1" }, { ...daily, interval: "500" }]) {
    const single = workshopPlan(workshopDraft, repeat);
    assert.equal(single.dates.length, 1);
    const oneDate = occurrenceViews(views, single, 0);
    assert.match(oneDate[2].detail, /No signup data/);
    assert.match(oneDate[3].detail, /No waitlist data/);
    assert.deepEqual(occurrenceViews(views, single, 1), []);
  }
  assert.deepEqual(occurrenceViews(views, workshopPlan(workshopDraft, once), 0), views);
});
