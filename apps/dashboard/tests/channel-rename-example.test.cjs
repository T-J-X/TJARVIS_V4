"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");
const id = "dynamic-channel-names";

test("preview keeps elapsed time, a different name and rate clearance separate", () => {
  const { first, channelRenameExample } = sample();
  const before = structuredClone(first);
  const result = channelRenameExample(first, id);
  assert.deepEqual(first, before);
  assert.deepEqual(Object.keys(result).sort(), ["current", "views"]);
  assert.equal(result.current, "#general");
  for (const view of result.views) {
    assert.deepEqual(Object.keys(view).sort(), ["clearance", "interval", "label", "note", "proposed", "remaining"]);
  }
  assert.deepEqual(result.views.map(v => [v.label, v.proposed, v.interval, v.remaining, v.clearance]), [
    ["Waiting", "#general-18-30", "15 min", "5 min", "Clear"],
    ["Same name", "#general", "10 min", "0 min", "Clear"],
    ["Rate check", "#general-18-30", "10 min", "0 min", "Unavailable"],
    ["Interval met", "#general-18-30", "15 min", "0 min", "Clear"],
  ]);
  const payload = JSON.stringify(result);
  assert.ok(!payload.includes(first.guild.id) && !payload.includes(id));
  assert.doesNotMatch(payload, /\bc-1\b|template_hash|idempotency|window|bucket|guild_id|channel_id/);
});

test("a disabled preview cannot follow another server, copied scope, duplicate card or launch change", () => {
  const { first, second, channelRenameExample } = sample();
  for (const context of [
    undefined, null, second, structuredClone(first), { ...first, guild: second.guild },
    { ...first, guild: { ...first.guild } }, { ...first, objects: structuredClone(first.objects) },
    { ...first, modules: structuredClone(first.modules) }, { ...first, setup: undefined },
    { ...second, admin: true, owner: true, entitled: true, objects: first.objects },
  ]) assert.equal(channelRenameExample(context, id), undefined);
  for (const module of ["music", "events", id + " ", "*", "__proto__", "constructor", null]) {
    assert.equal(channelRenameExample(first, module), undefined);
  }
  const card = first.modules.find(row => row.moduleId === id);
  const original = first.modules[0];
  delete first.modules[0];
  assert.equal(channelRenameExample(first, id), undefined);
  first.modules[0] = original;
  card.status.enabled = true;
  assert.equal(channelRenameExample(first, id), undefined);
  card.status.enabled = false;
  card.status.state = "ready";
  assert.equal(channelRenameExample(first, id), undefined);
  card.status.state = "disabled";
  card.launchStatus = "Roadmap";
  assert.equal(channelRenameExample(first, id), undefined);
  card.launchStatus = "Launch";
  first.modules.push({ ...card });
  assert.equal(channelRenameExample(first, id), undefined);
});

test("a stale or ambiguous channel cannot be replaced by a matching name", () => {
  for (const change of [
    (rows, row) => rows.push({ ...row }),
    (rows, row) => rows.push({ ...row, id: "another" }),
    (rows, row) => { row.id = "changed"; },
    (rows, row) => { row.name = "#renamed"; },
    (rows, row) => { row.guild_id = "other"; },
    rows => { rows.length = 0; },
    rows => rows.push(null),
  ]) {
    const { first, channelRenameExample } = sample();
    const channels = first.objects.channels;
    change(channels, channels.find(row => row.name === "#general"));
    assert.equal(channelRenameExample(first, id), undefined);
  }
});

test("reject foreign, reordered, missing or inconsistent synthetic observations", () => {
  for (const change of [
    data => { data.guild_id = "foreign"; },
    data => { data.module_id = "music"; },
    data => { data.current_name = "#other"; },
    data => { data.channel_id = "other"; },
    data => { delete data.channel_id; },
    data => { data.extra = "other"; },
    data => { data.examples = null; },
    data => { data.examples[0] = null; },
    data => { delete data.examples[0]; },
    data => data.examples.pop(),
    data => data.examples.reverse(),
    data => { data.examples[1] = { ...data.examples[3] }; },
    data => { data.examples[0].minimum_seconds = 599; },
    data => { data.examples[0].remaining_seconds = -1; },
    data => { data.examples[0].remaining_seconds = 0; },
    data => { data.examples[2].rate_limits_clear = true; },
    data => { data.examples[3].name_changed = "true"; },
    data => { data.examples[1].proposed_name = "#private"; },
    data => { data.examples[3].template_hash = "other"; },
  ]) {
    const { first, channelSnapshot, channelRenameExample } = sample();
    change(channelSnapshot);
    assert.equal(channelRenameExample(first, id), undefined);
  }
});
