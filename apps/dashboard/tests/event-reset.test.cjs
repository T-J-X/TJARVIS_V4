"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample, series, schedule } = require("./example-fixtures.cjs");
const fixture = require("./fixtures/reset-slots.json");
const { workshopPlan, occurrenceViews, once } = series;
const { discordEventTimestamp, resolveEventMinute } = schedule;
const [a, b] = fixture.teams;
const reset = Date.parse(fixture.reset_utc);
const week = 7 * 86_400_000;
const notice = 15 * 60_000;

function weekly(team) {
  const plan = workshopPlan({ start: team.start_utc, zone: "UTC" }, { ...once, mode: "weekly", count: "44" });
  assert.ok(plan.ok);
  assert.equal(plan.rule, team.rule);
  assert.equal(plan.dates.length, 44);
  return plan;
}

function checkTimes(slot, expected) {
  assert.equal(slot.start, Date.parse(expected.start_utc + ":00Z"));
  assert.equal(slot.reminder, Date.parse(expected.reminder_utc + ":00Z"));
  assert.equal(discordEventTimestamp(slot.start), expected.start_discord);
  assert.equal(discordEventTimestamp(slot.reminder), expected.reminder_discord);
  assert.equal(slot.start - slot.reminder, notice);
}

test("two weekly teams stay one hour either side of the same UTC reset", () => {
  assert.equal(reset, 1798934400000);
  assert.equal(fixture.reset_seconds, reset / 1000);
  assert.deepEqual(fixture.teams.map(t => [t.team, t.reset_hours]), [["Team A", -1], ["Team B", 1]]);
  for (const team of fixture.teams) {
    const plan = weekly(team);
    checkTimes(plan.dates[0], team);
    for (const [i, slot] of plan.dates.entries()) {
      assert.equal(slot.start, reset + team.reset_hours * 3_600_000 + i * week);
      assert.equal(slot.start - slot.reminder, notice);
    }
  }
});

test("the card and reminder show UTC for their own slot and carry no shared signup counts", () => {
  const { first, eventStudioExample } = sample();
  const { views } = eventStudioExample(first, "events");
  const initial = weekly(a);
  for (const [plan, date, start, due] of [
    [initial, "Sat 2 Jan 2027", "23:00 UTC", "22:45 UTC"],
    [weekly(b), "Sun 3 Jan 2027", "01:00 UTC", "00:45 UTC"],
  ]) {
    const projected = occurrenceViews(views, plan, 0);
    const view = key => projected.find(v => v.value === key);
    assert.deepEqual(view("card").fields, [["Date", date], ["Starts", start]]);
    assert.deepEqual(view("reminder").fields, [["Date", date], ["Reminder", due]]);
    assert.ok(view("reminder").detail.endsWith("at " + start + "."));
    for (const key of ["signup", "waitlist"]) {
      assert.match(view(key).detail, /No (signup|waitlist) data is available/);
      assert.deepEqual(view(key).fields, view("card").fields);
    }
  }
  const edited = schedule.workshopSchedule({ start: fixture.edit_b.start_utc, zone: "UTC" });
  assert.ok(edited.ok);
  checkTimes(edited.times, fixture.edit_b);
  assert.deepEqual(initial, weekly(a));
});

function local(instant, zone) {
  const format = new Intl.DateTimeFormat("en-GB", {
    year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit",
    timeZone: zone, timeZoneName: "longOffset", hourCycle: "h23",
  });
  const p = Object.fromEntries(format.formatToParts(instant).map(part => [part.type, part.value]));
  const offset = p.timeZoneName === "GMT" ? "+00:00" : p.timeZoneName.slice(3);
  return [p.year, p.month, p.day].join("-") + " " + p.hour + ":" + p.minute + " " + offset;
}

test("London and New York replay both slots through the spring gap and autumn fold", () => {
  const plans = [weekly(a), weekly(b)];
  assert.deepEqual(fixture.local_examples.map(row => row.week), [0, 12, 43]);
  for (const row of fixture.local_examples) {
    const instants = plans.flatMap(plan => {
      const slot = plan.dates[row.week];
      return [slot.reminder, slot.start];
    });
    for (const zone of ["Europe/London", "America/New_York"]) {
      assert.deepEqual(instants.map(t => local(t, zone)), row[zone]);
    }
  }
  const london = input => resolveEventMinute(input, "Europe/London");
  assert.deepEqual(london("2027-03-28T01:30"), { ok: false, issue: "gap" });
  assert.deepEqual(london("2027-03-28T02:00"), { ok: true, instant: plans[1].dates[12].start });
  assert.deepEqual(london("2027-10-31T01:30"), { ok: false, issue: "fold" });
});

test("Discord previews keep seconds exact and withhold invalid instants", () => {
  assert.equal(discordEventTimestamp(0), "<t:0:F>");
  assert.equal(discordEventTimestamp(reset + 1000), "<t:1798934401:F>");
  for (const invalid of [undefined, "0", null, NaN, Infinity, 1, reset + 999, 9e15]) {
    assert.equal(discordEventTimestamp(invalid), undefined);
  }
});
