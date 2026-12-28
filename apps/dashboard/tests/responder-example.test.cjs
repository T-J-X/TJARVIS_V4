"use strict";

const assert = require("node:assert/strict");
const { after, test } = require("node:test");
const id = "auto-responder-and-triggers";
const extraCheck = {
  module_id: id, capability: "MESSAGE_CONTENT", scope: "guild", state: "intent_required",
  blocking: true, message: "Synthetic check", fix_hint: "Verify intent",
};

// Keep even unexpected requests local. Check calls outside the client's catch.
const originalFetch = globalThis.fetch;
const calls = [];
let reply;
globalThis.fetch = async (path, init) => {
  calls.push([path, init?.method, init?.body]);
  return Response.json(reply);
};
after(() => {
  globalThis.fetch = originalFetch;
  assert.deepEqual(calls, []);
});
const { sample } = require("./example-fixtures.cjs");

async function read(client, guildId, body) {
  reply = body;
  const result = await client.getHealth(guildId);
  reply = undefined;
  assert.deepEqual(calls.splice(0), [["/v1/guilds/" + guildId + "/health", "GET", undefined]]);
  return result;
}

test("the health client and offline sample expose only the channel and blocking intent state", async () => {
  const { first, client, responderExample, responderHealthSample: body } = sample();
  const result = await read(client, first.guild.id, body);
  assert.deepEqual(result, body);
  for (const health of [body, result]) {
    assert.deepEqual(responderExample(first, id, health), { channelName: "#general", state: "intent_required" });
  }
  assert.equal(first.moduleHealth[id], undefined);
  assert.equal(first.modules.find(m => m.moduleId === id).status.state, "disabled");
});

test("foreign, duplicate and malformed health entries fail both validation paths", async () => {
  const { first, second, client, responderExample, responderHealthSample: body } = sample();
  const [entry] = body.module_health;
  const foreign = { ...entry, guild_id: second.guild.id };
  for (const patch of [
    { guild_id: second.guild.id, module_health: [foreign] },
    { module_health: [foreign] }, { module_health: [entry, { ...entry }] },
    { module_health: [{ ...entry, checks: [{ ...extraCheck, module_id: "events" }] }] },
    { module_health: [{ ...entry, state: "unrecognized" }] }, { placeholder: false },
  ]) {
    const raw = { ...body, ...patch };
    const result = await read(client, first.guild.id, raw);
    assert.equal(result.error?.code, "NETWORK_ERROR");
    assert.equal(responderExample(first, id, raw), undefined);
    assert.equal(responderExample(first, id, result), undefined);
  }
});

test("other valid health reports cannot stand in for this single intent example", async () => {
  const { first, client, responderExample, responderHealthSample: body } = sample();
  const [entry] = body.module_health;
  const other = { ...entry, module_id: "events" };
  const stale = "2026-07-04T00:00:00Z";
  for (const patch of [
    { checks: [] }, { checks: ["GUILD_MESSAGES"] }, { checks: ["MESSAGE_CONTENT", "MESSAGE_CONTENT"] },
    { status: "ready" }, { checked_at: stale }, { module_health: [] },
    { module_health: [other] }, { module_health: [entry, other] },
    { module_health: [{ ...entry, state: "ready" }] },
    { module_health: [{ ...entry, severity: "warning" }] },
    { module_health: [{ ...entry, checked_at: stale }] },
    { module_health: [{ ...entry, checks: [extraCheck] }] },
  ]) {
    const raw = { ...body, ...patch };
    const result = await read(client, first.guild.id, raw);
    assert.deepEqual(result, raw);
    assert.equal(responderExample(first, id, result), undefined, JSON.stringify(patch));
  }
});

test("only the original disabled module without existing health can show the example", () => {
  const { first, second, responderExample, responderHealthSample: body } = sample();
  assert.equal(responderExample(first, id, undefined), undefined);
  assert.equal(responderExample(first, "events", body), undefined);
  for (const context of [
    undefined, second, { ...first, guild: { ...first.guild } },
    { ...first, moduleHealth: { ...first.moduleHealth } }, { ...first, objects: second.objects },
  ]) assert.equal(responderExample(context, id, body), undefined);
  const card = first.modules.find(m => m.moduleId === id);
  card.status.state = "active";
  assert.equal(responderExample(first, id, body), undefined);
  card.status.state = "disabled";
  assert.ok(responderExample(first, id, body));
  first.moduleHealth[id] = { ...first.moduleHealth.events, moduleId: id };
  assert.equal(responderExample(first, id, body), undefined);
});
