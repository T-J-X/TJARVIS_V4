"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");

const id = "moderation-and-auto-mod";

test("the disabled moderation example belongs only to its synthetic workspace", () => {
  const { first, second, showModerationExample } = sample();
  assert.equal(showModerationExample(first, id), true);
  for (const context of [undefined, second, { ...first, guild: second.guild }, { ...second, guild: first.guild }]) {
    assert.equal(showModerationExample(context, id), false);
  }
  for (const other of ["", "*", "constructor", id + " ", "music", "events"]) {
    assert.equal(showModerationExample(first, other), false);
  }
});

test("copied and substituted setup data cannot expose a moderation example", () => {
  const { first, second, showModerationExample } = sample();
  for (const key of ["guild", "setup", "objects", "modules"]) {
    for (const value of [undefined, second[key], structuredClone(first[key])]) {
      assert.equal(showModerationExample({ ...first, [key]: value }, id), false);
    }
  }
  first.setup.placeholder = false;
  assert.equal(showModerationExample(first, id), false);
  first.setup.placeholder = true;
  first.objects.guildId = second.guild.id;
  assert.equal(showModerationExample(first, id), false);
});

test("a missing, duplicate or roadmap moderation card withholds the example", () => {
  const { first, showModerationExample } = sample();
  const card = first.modules.find(item => item.moduleId === id);
  first.modules.push({ ...card });
  assert.equal(showModerationExample(first, id), false);
  first.modules.pop();
  card.launchStatus = "Roadmap";
  assert.equal(showModerationExample(first, id), false);
  first.modules.splice(first.modules.indexOf(card), 1);
  assert.equal(showModerationExample(first, id), false);
});

test("moderation status changes and missing health stop this illustration", () => {
  const { first, showModerationExample } = sample();
  const card = first.modules.find(item => item.moduleId === id);
  const original = card.status;
  for (const status of [undefined, { ...original, state: "ready" }, { ...original, healthState: "ready" }]) {
    card.status = status;
    assert.equal(showModerationExample(first, id), false);
  }
  card.status = original;
  assert.equal(showModerationExample(first, id), true);
});
