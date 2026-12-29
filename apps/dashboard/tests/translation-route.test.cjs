"use strict";

const assert = require("node:assert/strict");
const test = require("node:test");
const { sample } = require("./example-fixtures.cjs");

const moduleId = "translations-and-language-mesh";

test("six directions share the mesh's three visible channels without serializing their IDs", () => {
  const { first, routeSnapshot, translationRouteExample } = sample();
  const before = structuredClone(routeSnapshot);
  const view = translationRouteExample(first, moduleId);
  assert.deepEqual(view.channels, [
    { channel: "#general", language: "English", code: "en", alias: "global-fallback" },
    { channel: "#announcements", language: "French", code: "fr", alias: null },
    { channel: "#alerts", language: "German", code: "de", alias: "translations-forward" },
  ]);
  assert.deepEqual(view.directions, before.directions);
  assert.doesNotMatch(JSON.stringify(view), /guild-|wa-\d|c-\d|primary-events|removed-example|targetChannelId|channelScope/);
  view.channels[0].alias = "other";
  view.directions[0].status = "listed";
  assert.deepEqual(routeSnapshot, before);
  assert.deepEqual(translationRouteExample(first, moduleId).directions, before.directions);
});

test("the route inherits the server, module, grant and disabled example bounds", () => {
  const { first, second, inspectionSnapshot, translationRouteExample: view } = sample();
  for (const ctx of [null, second, structuredClone(first), ...["guild", "setup", "modules", "objects", "moduleHealth"]
    .map(k => ({ ...first, [k]: second[k] }))]) assert.equal(view(ctx, moduleId), undefined);
  for (const id of ["events", "*", "translations", "", moduleId.toUpperCase()]) assert.equal(view(first, id), undefined);
  const grant = inspectionSnapshot.compiled_modules.find(m => m.module_id === moduleId);
  grant.locked_by_entitlement = true;
  assert.equal(view(first, moduleId), undefined);
  grant.locked_by_entitlement = false;
  grant.enabled = true;
  first.modules.find(m => m.moduleId === moduleId).status.enabled = true;
  assert.equal(view(first, moduleId), undefined);
});

test("only a unique enabled alias with the pinned name, identifier, target and permissions appears", () => {
  for (const change of [
    { enabled: false }, { id: "other" }, { name: "changed" },
    { targetChannelId: "c-2" }, { channelScope: ["c-1"] }, { moduleScope: ["events"] },
  ]) {
    const { first, translationRouteExample } = sample();
    Object.assign(first.objects.webhookAliases[1], change);
    assert.deepEqual(translationRouteExample(first, moduleId).channels.map(ch => ch.alias),
      ["global-fallback", null, null]);
  }
  const { first, translationRouteExample } = sample();
  first.objects.webhookAliases[2].targetChannelId = "c-3";
  assert.deepEqual(translationRouteExample(first, moduleId).channels.map(ch => ch.alias), [null, null, null]);
});

test("a missing mesh node, changed permissions or ambiguous alias cannot be replaced by a label", () => {
  for (const mutate of [
    (c, m) => { m.nodes[0].language = "de"; },
    (c, m) => { m.sources.pop(); },
    c => { c.objects.channels[0].name = "#other"; },
    c => { c.objects.webhookAliases[2].name = "translations-forward"; },
    c => { c.objects.webhookAliases[1].channelScope = ["*"]; },
    c => { c.moduleHealth[moduleId].state = "ready"; },
  ]) {
    const { first, translationRouteExample, meshSnapshot } = sample();
    mutate(first, meshSnapshot);
    assert.equal(translationRouteExample(first, moduleId), undefined);
  }
});

test("foreign, malformed and duplicate examples cannot promote any other direction to tested", () => {
  for (const mutate of [
    data => { data.guild_id = "other"; }, data => { data.module_id = "events"; },
    data => { data.extra = true; }, data => { data.directions.pop(); },
    data => { data.directions[1] = data.directions[2]; },
    data => { data.directions[5].source = "es"; }, data => { data.directions[5].target = "de"; },
    data => { data.directions[1].status = "recorded"; }, data => { data.directions[4].status = "listed"; },
    data => { data.directions[0].status = "listed"; }, data => { data.directions[2].secret = "unexpected"; },
    data => { delete data.directions[3]; },
  ]) {
    const { first, translationRouteExample, routeSnapshot } = sample();
    mutate(routeSnapshot);
    assert.equal(translationRouteExample(first, moduleId), undefined);
  }
});
