"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");

const id = "events";
const translation = "translations-and-language-mesh";

test("the Events preview returns only channel labels and matching aliases", () => {
  const { first, eventDestinations, translationDestinations } = sample();
  const result = eventDestinations(first, id);
  assert.deepEqual(Object.keys(result).sort(), ["aliases", "channels"]);
  assert.deepEqual([...result.aliases].sort(), ["global-fallback", "primary-events"]);
  assert.deepEqual([...result.channels].sort((a, b) => a.name.localeCompare(b.name)), [
    { name: "#alerts", aliases: [] },
    { name: "#announcements", aliases: ["primary-events"] },
    { name: "#general", aliases: ["global-fallback"] },
  ]);
  assert.equal(eventDestinations(first, translation), undefined);
  assert.equal(translationDestinations(first, id), undefined);
  assert.deepEqual(translationDestinations(first, translation).channels.find(c => c.name === "#alerts").aliases,
    ["translations-forward"]);
});

test("unknown workspaces, substituted collections and forged module names have no Events view", () => {
  const { first, second, eventDestinations } = sample();
  for (const key of ["", "*", "constructor", "music", id + " ", "Events"]) {
    assert.equal(eventDestinations(first, key), undefined);
  }
  for (const value of [undefined, second]) assert.equal(eventDestinations(value, id), undefined);
  for (const key of ["guild", "modules", "moduleHealth", "setup", "objects"]) {
    for (const value of [undefined, second[key], structuredClone(first[key])]) {
      assert.equal(eventDestinations({ ...first, [key]: value }, id), undefined);
    }
  }
  first.setup.placeholder = false;
  assert.equal(eventDestinations(first, id), undefined);
  first.setup.placeholder = true;
  first.objects.guildId = second.guild.id;
  assert.equal(eventDestinations(first, id), undefined);
});

test("the Events example requires a single active card and matching fixture health", () => {
  const { first, eventDestinations, translationDestinations } = sample();
  const card = first.modules.find(item => item.moduleId === id);
  const status = card.status;
  for (const value of [undefined, { ...status, state: "disabled" }, { ...status, hasWarnings: true },
      { ...status, state: "needs_setup" }, { ...status, healthState: "needs_setup" }]) {
    card.status = value;
    assert.equal(eventDestinations(first, id), undefined);
  }
  card.status = status;
  const healthy = first.moduleHealth[id];
  for (const value of [undefined, first.moduleHealth[translation], { ...healthy, state: "sync_required" }]) {
    first.moduleHealth[id] = value;
    assert.equal(eventDestinations(first, id), undefined);
  }
  first.moduleHealth[id] = healthy;
  card.launchStatus = "Roadmap";
  assert.equal(eventDestinations(first, id), undefined);
  card.launchStatus = "Launch";
  assert.ok(eventDestinations(first, id));
  first.modules.push({ ...card });
  assert.equal(eventDestinations(first, id), undefined);
  assert.ok(translationDestinations(first, translation));
});

test("event discovery cannot override a channel or module restriction", () => {
  const { first, eventDestinations } = sample();
  const alias = first.objects.webhookAliases.find(item => item.name === "primary-events");
  const view = () => eventDestinations(first, id);
  const matches = name => view().channels.find(channel => channel.name === name).aliases;
  alias.channelScope = ["c-3"];
  assert.ok(view().aliases.includes(alias.name));
  assert.deepEqual(matches("#announcements"), []);
  assert.deepEqual(matches("#alerts"), []);
  alias.targetChannelId = "c-3";
  assert.deepEqual(matches("#alerts"), [alias.name]);
  alias.moduleScope = [translation];
  assert.deepEqual(view().aliases, ["global-fallback"]);
  assert.deepEqual(matches("#alerts"), []);
  alias.moduleScope = [id];
  alias.enabled = false;
  assert.deepEqual(view().aliases, ["global-fallback"]);
  assert.deepEqual(matches("#alerts"), []);
});

test("global eligibility still requires an exact target, including after a change", () => {
  const { first, eventDestinations } = sample();
  const alias = first.objects.webhookAliases.find(item => item.name === "global-fallback");
  const channels = () => eventDestinations(first, id).channels.filter(c => c.aliases.includes(alias.name));
  assert.deepEqual(channels(), [{ name: "#general", aliases: [alias.name] }]);
  alias.targetChannelId = "c-3";
  assert.deepEqual(channels(), [{ name: "#alerts", aliases: [alias.name] }]);
  alias.targetChannelId = "absent";
  assert.equal(eventDestinations(first, id), undefined);
});

test("ambiguous labels, incomplete scopes and unexpected fields stop Events discovery", () => {
  const { first, eventDestinations } = sample();
  const { channels, webhookAliases } = first.objects;
  const alias = webhookAliases[0];
  for (const change of [
    { name: channels[0].id }, { name: webhookAliases[1].name }, { id: webhookAliases[1].id },
    { moduleScope: undefined }, { moduleScope: [id, "*"] }, { channelScope: ["c-2", ""] },
    { channelScope: new Array(1) }, { channelScope: null }, { extraField: "unexpected" },
  ]) {
    webhookAliases[0] = { ...alias, ...change };
    assert.equal(eventDestinations(first, id), undefined);
  }
  webhookAliases[0] = alias;
  assert.ok(eventDestinations(first, id));
  channels.push({ ...channels[0] });
  assert.equal(eventDestinations(first, id), undefined);
});
