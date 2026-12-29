"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample, schedule: { workshopDraft, workshopSchedule }, series } = require("./example-fixtures.cjs");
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
  invalid({ ...workshopDraft, zone: "Australia/Lord_Howe" }, weekly, "zone");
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
  assert.equal(workshopPlan({ ...draft, zone: "Europe/London" }, ongoing).ok, false);
  assert.equal(workshopPlan({ ...draft, start: "9999-12-31T18:00" }, ongoing).field, "start");
  assert.deepEqual(workshopPlan(draft, { ...ongoing, mode: "once" }), workshopPlan(draft, once));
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
