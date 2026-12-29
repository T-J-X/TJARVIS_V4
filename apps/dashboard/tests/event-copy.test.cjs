"use strict";

const { test } = require("node:test");
const assert = require("node:assert/strict");
const {
  eventCopy: { duplicateSchedule, copyViews },
  schedule: { workshopDraft },
  series: { occurrenceViews, once, workshopPlan },
} = require("./example-fixtures.cjs");

const source = {
  draft: { start: "2027-01-02T23:00", end: "2027-01-02T23:30", zone: "Europe/London" },
  repeat: { mode: "weekly", count: "4", interval: "2", extraDays: [6] },
  notice: 60,
  index: 1,
};
const plan = ({ draft, repeat, notice }) => workshopPlan(draft, repeat, notice);

test("a copy starts at the first occurrence and has independent schedule settings", () => {
  const copy = duplicateSchedule(source);
  const baseline = plan(source);
  assert.ok(baseline.ok);
  assert.deepEqual(plan(copy), baseline);
  assert.equal(copy.index, 0);
  assert.equal(source.index, 1);
  assert.notEqual(copy.draft, source.draft);
  assert.notEqual(copy.repeat.extraDays, source.repeat.extraDays);
  copy.repeat.extraDays.length = 0;
  copy.draft.zone = "UTC";
  copy.notice = 0;
  assert.notDeepEqual(plan(copy), baseline);
  assert.deepEqual(plan(source), baseline);
});

test("only date settings and the selected lead survive a copy", () => {
  const hidden = "unrelated-example";
  const input = {
    ...source, guildId: hidden, channel: hidden, attendees: [hidden], title: hidden,
    draft: { ...workshopDraft, destination: hidden },
    repeat: { ...once, count: hidden, extraDays: [hidden], role: hidden },
  };
  const copy = duplicateSchedule(input);
  assert.deepEqual(copy, { draft: workshopDraft, repeat: once, notice: 60, index: 0 });
  const views = occurrenceViews(copyViews, plan(copy), 0);
  assert.equal(views.length, 5);
  assert.equal(views[0].title, "New event");
  for (const name of ["signup", "waitlist"]) {
    assert.deepEqual(views.find(v => v.value === name).fields, []);
  }
  assert.doesNotMatch(JSON.stringify(views), /unrelated-example|#announcements|Paper plane workshop/);
});

test("invalid schedules, skipped starts and ambiguous starts cannot become new drafts", () => {
  const times = ["", "2027-03-28T01:30", "2027-10-31T01:30"];
  for (const start of times) {
    assert.equal(duplicateSchedule({ ...source, draft: { start, zone: "Europe/London" } }), undefined);
  }
  for (const notice of [undefined, -1, 25]) assert.equal(duplicateSchedule({ ...source, notice }), undefined);
  const repeat = { ...source.repeat, count: "" };
  assert.equal(duplicateSchedule({ ...source, repeat }), undefined);
  const ongoing = duplicateSchedule({ ...source, repeat: { ...repeat, ongoing: true } });
  assert.equal(plan(ongoing).total, null);
  assert.equal(ongoing.repeat.count, once.count);
});
