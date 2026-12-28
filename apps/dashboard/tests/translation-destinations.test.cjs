"use strict";

// Synthetic labels only. The preview grants no permission to send a webhook.
const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");
const id = "translations-and-language-mesh";

test("Translations exposes only channel names and eligible alias labels", () => {
  const { first, translationDestinations } = sample();
  const view = translationDestinations(first, id);
  assert.deepEqual(Object.keys(view).sort(), ["aliases", "channels"]);
  assert.ok(Array.isArray(view.channels) && Array.isArray(view.aliases));
  assert.deepEqual([...view.aliases].sort(), ["global-fallback", "translations-forward"]);
  assert.deepEqual([...view.channels].sort((a, b) => a.name.localeCompare(b.name)), [
    { name: "#alerts", aliases: ["translations-forward"] },
    { name: "#announcements", aliases: [] },
    { name: "#general", aliases: ["global-fallback"] },
  ]);
});

test("module discovery and destination scope are checked independently", () => {
  const { first, translationDestinations } = sample();
  const alias = first.objects.webhookAliases.find(a => a.name === "translations-forward");
  const view = () => translationDestinations(first, id);

  // The allowlist alone cannot move the alias from alerts to announcements.
  alias.channelScope = ["c-2"];
  assert.ok(view().aliases.includes(alias.name));
  assert.deepEqual(view().channels.flatMap(c => c.aliases), ["global-fallback"]);
  alias.targetChannelId = "c-2";
  assert.deepEqual(view().channels.find(c => c.name === "#announcements").aliases, [alias.name]);

  for (const [enabled, moduleScope] of [[true, ["events"]], [false, [id]]]) {
    Object.assign(alias, { enabled, moduleScope });
    const filtered = view();
    assert.deepEqual(filtered.aliases, ["global-fallback"]);
    assert.deepEqual(filtered.channels.flatMap(c => c.aliases), ["global-fallback"]);
  }
});

test("foreign workspaces, copied collections and unsupported modules have no preview", () => {
  const { first, second, translationDestinations } = sample();
  for (const key of ["", "*", "constructor", "events", id + " "]) {
    assert.equal(translationDestinations(first, key), undefined);
  }
  for (const context of [
    undefined, second, { ...first, guild: second.guild }, { ...first, objects: second.objects },
    { ...first, modules: second.modules }, { ...first, setup: second.setup },
    { ...first, guild: { ...first.guild } }, { ...first, setup: { ...first.setup } },
    { ...first, objects: structuredClone(first.objects) }, { ...first, moduleHealth: second.moduleHealth },
    { ...first, modules: [...first.modules] }, { ...first, moduleHealth: { ...first.moduleHealth } },
  ]) assert.equal(translationDestinations(context, id), undefined);
  first.setup.placeholder = false;
  assert.equal(translationDestinations(first, id), undefined);
  first.setup.placeholder = true;
  first.objects.guildId = second.guild.id;
  assert.equal(translationDestinations(first, id), undefined);
});

test("only one launch card needing setup can supply Translations choices", () => {
  const { first, translationDestinations } = sample();
  const card = first.modules.find(m => m.moduleId === id);
  const status = card.status;
  for (const value of [undefined, { ...status, state: "disabled" }, { ...status, healthState: "ready" }]) {
    card.status = value;
    assert.equal(translationDestinations(first, id), undefined);
  }
  card.status = status;
  card.launchStatus = "Roadmap";
  assert.equal(translationDestinations(first, id), undefined);
  card.launchStatus = "Launch";
  first.moduleHealth[id].state = "ready";
  assert.equal(translationDestinations(first, id), undefined);
  first.moduleHealth[id].state = "needs_setup";
  assert.ok(translationDestinations(first, id));
  first.modules.push({ ...card });
  assert.equal(translationDestinations(first, id), undefined);
});

test("channel labels cannot mask ambiguous or invalid identities", () => {
  const { first, translationDestinations } = sample();
  const channels = first.objects.channels;
  channels.push({ ...channels[0], name: "#another-label" });
  assert.equal(translationDestinations(first, id), undefined);
  channels.pop();
  for (const name of [channels[0].id, channels[1].id, channels[1].name, first.objects.webhookAliases[0].id]) {
    channels[0].name = name;
    assert.equal(translationDestinations(first, id), undefined);
  }
});

test("a missing target, malformed scope or repeated alias ID withholds the preview", () => {
  const { first, translationDestinations } = sample();
  const aliases = first.objects.webhookAliases;
  const index = aliases.findIndex(a => a.name === "translations-forward");
  const original = aliases[index];
  for (const patch of [
    { id: "" }, { name: original.id }, { targetChannelId: "missing" }, { enabled: "true" },
    { moduleScope: undefined }, { channelScope: "c-3" }, { channelScope: ["*"] },
    { internalMetadata: "synthetic-only" }, { name: first.objects.channels[0].id },
    { name: aliases.find(a => a !== original).name },
  ]) {
    aliases[index] = { ...original, ...patch };
    assert.equal(translationDestinations(first, id), undefined);
  }
  aliases[index] = original;
  for (const enabled of [true, false]) {
    aliases.push({ ...original, name: "second-label", enabled });
    assert.equal(translationDestinations(first, id), undefined);
    aliases.pop();
  }
  assert.ok(translationDestinations(first, id));
});
