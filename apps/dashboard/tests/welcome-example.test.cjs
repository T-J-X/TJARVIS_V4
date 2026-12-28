"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");
const { welcomeFlights } = require("./welcome-preview.cjs");

const id = "onboarding-welcome-and-goodbye";

test("only the two display labels reach the synthetic welcome example", () => {
  const { first, second, welcomeExample, verificationExample } = sample();
  assert.deepEqual(welcomeExample(first, id), { channelName: "#general", roleName: "Viewer" });
  assert.equal(welcomeExample(second, id), undefined);
  assert.equal(verificationExample(first, id), undefined);
  for (const other of ["", "*", "verification-and-anti-raid", "music", id + " "]) {
    assert.equal(welcomeExample(first, other), undefined);
  }
  for (const key of ["guild", "objects", "setup", "modules"]) {
    for (const value of [undefined, second[key], structuredClone(first[key])]) {
      assert.equal(welcomeExample({ ...first, [key]: value }, id), undefined);
    }
  }
});

test("the welcome example requires one disabled launch card in placeholder setup", () => {
  const { first, welcomeExample } = sample();
  const card = first.modules.find(item => item.moduleId === id);
  first.modules.push({ ...card });
  assert.equal(welcomeExample(first, id), undefined);
  first.modules.pop();
  const status = card.status;
  for (const value of [undefined, { ...status, state: "ready" }, { ...status, healthState: "ready" }]) {
    card.status = value;
    assert.equal(welcomeExample(first, id), undefined);
  }
  card.status = status;
  card.launchStatus = "Roadmap";
  assert.equal(welcomeExample(first, id), undefined);
  card.launchStatus = "Launch";
  assert.ok(welcomeExample(first, id));
  first.setup.placeholder = false;
  assert.equal(welcomeExample(first, id), undefined);
});

test("missing, repeated or substituted targets hide both messages together", () => {
  for (const [list, key] of [["channels", "c-1"], ["roles", "r-3"]]) {
    const { first, welcomeExample } = sample();
    const rows = first.objects[list];
    const row = rows.find(item => item.id === key);
    rows.push(null);
    assert.equal(welcomeExample(first, id), undefined);
    rows.pop();
    rows.push({ ...row });
    assert.equal(welcomeExample(first, id), undefined);
    rows.pop();
    const label = row.name;
    for (const name of ["", "   ", key, "Other workspace"]) {
      row.name = name;
      assert.equal(welcomeExample(first, id), undefined);
    }
    row.name = label;
    assert.ok(welcomeExample(first, id));
    rows.splice(rows.indexOf(row), 1);
    assert.equal(welcomeExample(first, id), undefined);
  }
});

test("secondary navigation rejects a welcome sample in a component response", async () => {
  const guard = welcomeFlights();
  const url = "http://127.0.0.1/server/second/modules/" + id;
  for (const marker of ["", "welcome-goodbye", "WelcomePreview", "Include a first step",
      '"channelName":"#general"', '"roleName":"Viewer"', "Goodbye for now!", "No role assigned."]) {
    const request = { url: () => url };
    await guard.inspect(request, {
      status: () => 200,
      headers: () => ({ "content-type": "text/x-component" }),
      text: async () => "Configuration unavailable\n" + marker,
    });
    assert.equal(guard.verified({ request: () => request }), marker === "");
  }
});
