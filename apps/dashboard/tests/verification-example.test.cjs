"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");
const { verificationFlights } = require("./verification-preview.cjs");

const id = "verification-and-anti-raid";
const ticket = "tickets-and-transcripts";

test("only two synthetic target labels reach the gate preview", () => {
  const { first, second, ticketExample, verificationExample } = sample();
  assert.deepEqual(verificationExample(first, id), { channelName: "#general", roleName: "Viewer" });
  assert.equal(verificationExample(second, id), undefined);
  assert.equal(verificationExample(first, ticket), undefined);
  assert.equal(ticketExample(first, id), undefined);
  assert.equal(verificationExample({ ...first, guild: second.guild }, id), undefined);
  assert.equal(verificationExample({ ...first, setup: undefined }, id), undefined);
  const objects = structuredClone(first.objects);
  objects.roles.find(r => r.id === "r-3").name = "Other workspace";
  assert.equal(verificationExample({ ...first, objects }, id), undefined);
});

test("a missing, blank or repeated gate role leaves the Tickets draft unchanged", () => {
  const { first, ticketExample, verificationExample } = sample();
  const roles = first.objects.roles;
  const role = roles.find(r => r.id === "r-3");
  roles.push({ ...role });
  assert.equal(verificationExample(first, id), undefined);
  roles.pop();
  role.name = "  ";
  assert.equal(verificationExample(first, id), undefined);
  role.name = "Viewer";
  role.id = "unknown";
  assert.equal(verificationExample(first, id), undefined);
  assert.equal(ticketExample(first, ticket).channelName, "#general");
});

test("missing channel and changed module status fail closed independently", () => {
  const { first, ticketExample, verificationExample } = sample();
  const card = first.modules.find(c => c.moduleId === id);
  card.status.state = "active";
  assert.equal(verificationExample(first, id), undefined);
  assert.ok(ticketExample(first, ticket));
  card.status.state = "disabled";
  first.modules.push({ ...card });
  assert.equal(verificationExample(first, id), undefined);
  first.modules.pop();
  assert.ok(verificationExample(first, id));
  first.objects.channels.splice(0);
  assert.equal(verificationExample(first, id), undefined);
  assert.equal(ticketExample(first, ticket), undefined);
});

test("a secondary component stream cannot carry gate labels or display props", async () => {
  const guard = verificationFlights();
  const url = "http://127.0.0.1/server/second/modules/" + id;
  for (const field of ["", "VerificationPreview", "Anti-Raid only", "Example moderator alert",
      '"roleName":"Viewer"', '"channelName":"#general"', "NEXT_NOT_FOUND"]) {
    const req = { url: () => url };
    await guard.inspect(req, {
      status: () => 200,
      headers: () => ({ "content-type": "text/x-component" }),
      text: async () => "Configuration unavailable\n" + field,
    });
    assert.equal(guard.verified({ request: () => req }), field === "");
  }
});
