"use strict";

// Run from apps/dashboard with node --test tests/ticket-example.test.cjs.
const assert = require("node:assert/strict");
const { test } = require("node:test");
const { ticketFlights } = require("./ticket-switch.cjs");
const { sample } = require("./example-fixtures.cjs");
const id = "tickets-and-transcripts";

test("only the expected display fields cross the preview boundary", () => {
  const { first, ticketExample } = sample();
  assert.equal(first.setup.authorityGate.canContinue, false);
  assert.equal(first.setup.discordSync.channelsSynced, false);
  const example = ticketExample(first, id);
  assert.deepEqual(Object.keys(example).sort(), ["channelName", "format", "topics"]);
  assert.equal(example.channelName, "#general");
  assert.equal(example.format, "Markdown");
  assert.deepEqual(example.topics.map(t => t.value), ["general", "access"]);
  for (const topic of example.topics) {
    assert.deepEqual(Object.keys(topic).sort(), ["button", "details", "guidance", "label", "title", "value"]);
  }
});

test("foreign, missing, copied and mislabelled collections cannot supply a sample", () => {
  const { first, second, ticketExample } = sample();
  assert.equal(ticketExample(second, id), undefined);
  for (const key of ["", "events", "music", "constructor", id + " "]) {
    assert.equal(ticketExample(first, key), undefined);
  }
  const copied = structuredClone(first.objects);
  copied.channels[0].name = "#foreign-fixture";
  for (const patch of [
    { guild: second.guild }, { objects: undefined }, { setup: undefined },
    { objects: copied }, { modules: second.modules }, { setup: { ...first.setup } },
  ]) assert.equal(ticketExample({ ...first, ...patch }, id), undefined);
  first.objects.guildId = second.guild.id;
  assert.equal(ticketExample(first, id), undefined);
});

test("the sample requires matching placeholder setup", () => {
  const { first, second, ticketExample } = sample();
  first.setup.placeholder = false;
  assert.equal(ticketExample(first, id), undefined);
  first.setup.placeholder = true;
  first.setup.guildId = second.guild.id;
  assert.equal(ticketExample(first, id), undefined);
});

test("only one disabled launch card can show the draft", () => {
  const { first, ticketExample } = sample();
  const card = first.modules.find(m => m.moduleId === id);
  const original = card.status;
  for (const status of [undefined, { ...original, state: "active" }]) {
    card.status = status;
    assert.equal(ticketExample(first, id), undefined);
  }
  card.status = original;
  card.launchStatus = "Roadmap";
  assert.equal(ticketExample(first, id), undefined);
  card.launchStatus = "Launch";
  first.modules.push({ ...card });
  assert.equal(ticketExample(first, id), undefined);
  first.modules.splice(0);
  assert.equal(ticketExample(first, id), undefined);
});

test("missing, ambiguous and blank channels withhold every preview field", () => {
  const { first, ticketExample } = sample();
  const channels = first.objects.channels;
  const item = channels.find(c => c.id === "c-1");
  channels.push({ ...item });
  assert.equal(ticketExample(first, id), undefined);
  channels.pop();
  item.name = "   ";
  assert.equal(ticketExample(first, id), undefined);
  item.name = "#general";
  item.id = "c-2";
  assert.equal(ticketExample(first, id), undefined);
});

test("the in-app switch guard verifies the intercepted request and rejects leaked draft fields", async () => {
  const guard = ticketFlights();
  const url = "http://127.0.0.1/server/second/modules/" + id + "?_rsc=fixture";
  const request = () => ({ url: () => url });
  const response = req => ({ request: () => req });
  const stream = text => ({
    status: () => 200,
    headers: () => ({ "content-type": "text/x-component" }),
    text: async () => "Configuration unavailable\n" + text,
  });
  const clean = request();
  await guard.inspect(clean, stream(""));
  assert.ok(guard.verified(response(clean)));
  assert.ok(!guard.verified(response(request())));
  assert.ok(!ticketFlights().verified(response(clean)));
  for (const leak of [
    "TicketPanelPreview", "Example topic", "#general", "channelName", "Server access",
    "Goal and steps tried", "Transcript summary", "NEXT_NOT_FOUND", "NEXT_HTTP_ERROR_FALLBACK",
  ]) {
    const req = request();
    await guard.inspect(req, stream(leak));
    assert.ok(!guard.verified(response(req)));
  }
});
