"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");

test("server access counts only distinct launch decisions and matches the inspector", () => {
  const { first, second, serverAccessExample, inspectModuleExample, permissionDisplayLevel } = sample();
  const before = structuredClone(first);
  const result = serverAccessExample(first);
  assert.deepEqual(first, before);
  assert.deepEqual(result.rows.map(row => [row.moduleId, row.pricingClass, row.access, row.enabled]), [
    ["events", "Pro", "Included", true],
    ["translations-and-language-mesh", "Mixed", "Included", false],
    ["trust-and-watchlist-system", "Pro", "Locked", false],
  ]);
  for (const row of result.rows) {
    assert.deepEqual(Object.keys(row).sort(), ["access", "category", "enabled", "launchStatus", "moduleId", "name", "pricingClass"]);
    assert.equal(row.access, inspectModuleExample(first, row.moduleId).access);
    assert.equal(row.launchStatus, "Launch");
  }
  assert.deepEqual([result.included, result.locked, result.unavailable], [2, 1, 31]);
  assert.equal(result.permissions.publishReady, false);
  assert.equal(result.permissions.checks[0].requestedLevel, "Publish");
  assert.equal(result.permissions.checks[0].effectiveLevel, "View");
  const check = result.permissions.checks[0];
  assert.equal(permissionDisplayLevel(check), "View");
  assert.equal(permissionDisplayLevel({ ...check, hardDenied: true }), "Blocked");
  assert.equal(permissionDisplayLevel({ ...check, effectiveLevel: undefined }), "Unavailable");
  assert.deepEqual(serverAccessExample(second), {
    rows: [], included: 0, locked: 0, unavailable: 34, permissions: undefined,
  });
});

test("a server label, tier, edited class or query-like claim never supplies an entitlement", () => {
  const { first, second, serverAccessExample, inspectionSnapshot } = sample();
  second.guild.accessTier = first.guild.accessTier;
  second.guild.founderAccess = first.guild.founderAccess;
  const claims = { admin: true, entitled: true, owner: true, permissions: first.setup.permissionSnapshot };
  assert.deepEqual(serverAccessExample({ ...second, ...claims }).rows, []);
  first.guild.accessTier = "trial";
  first.guild.founderAccess.isActive = false;
  first.modules.find(row => row.moduleId === "trust-and-watchlist-system").pricingClass = "Free";
  assert.equal(serverAccessExample({ ...first, ...claims }).locked, 1);
  inspectionSnapshot.compiled_modules = [];
  const empty = serverAccessExample({ ...first, ...claims });
  assert.equal(empty.unavailable, 34);
  assert.deepEqual(empty.rows, []);
});

test("foreign setup and incomplete or ambiguous catalogues cannot supply a server summary", () => {
  const { first, second, serverAccessExample } = sample();
  for (const context of [
    undefined, null, structuredClone(first), { ...first, guild: second.guild },
    { ...second, setup: first.setup }, { ...second, modules: first.modules },
    { ...first, setup: { ...first.setup } },
  ]) assert.equal(serverAccessExample(context), undefined);
  for (const change of [
    rows => { delete rows[0]; }, rows => rows.pop(), rows => rows.push(rows[1]),
    rows => { rows[1] = rows[2]; },
    rows => { rows[0].moduleId = "../events"; },
    rows => { rows.find(x => x.moduleId === "music").launchStatus = "Launch"; },
  ]) {
    const { first, serverAccessExample } = sample();
    change(first.modules);
    assert.equal(serverAccessExample(first), undefined);
  }
});

test("a stale activation or repeated decision is withheld without granting the remainder", () => {
  const { first, serverAccessExample, inspectionSnapshot } = sample();
  const rows = inspectionSnapshot.compiled_modules;
  rows.push({ ...rows[0] });
  assert.equal(serverAccessExample(first).unavailable, 32);
  rows[1].enabled = true;
  assert.deepEqual(serverAccessExample(first).rows.map(r => r.access), ["Locked"]);
  first.setup.guildId = "foreign";
  assert.equal(serverAccessExample(first), undefined);
});

const { accessFlights } = require("./access-flights.cjs");
const secondAccess = "http://127.0.0.1:3000/server/two/access";

function flightSample({
  address = secondAccess,
  headers = { rsc: "1" },
  status = 200,
  type = "text/x-component",
  body = "Permissions unavailable",
} = {}) {
  const request = {
    url: () => address + "?_rsc=test",
    headers: () => headers,
    method: () => "GET",
    response: async () => response,
  };
  const response = {
    request: () => request,
    status: () => status,
    headers: () => ({ "content-type": type }),
    text: async () => body,
  };
  return { request, response };
}

async function openSecond(flights, ...frames) {
  let armed = false;
  let clicks = 0;
  const page = {
    waitForRequest: async matches => {
      armed = true;
      const choice = frames.find(frame => matches(frame.request));
      assert.ok(choice);
      return choice.request;
    },
  };
  const link = { click: async () => { assert.ok(armed); clicks++; } };
  await flights.follow(page, link, secondAccess);
  assert.equal(clicks, 1);
}

test("a partial prefetch cannot replace the second server navigation", async () => {
  const flights = accessFlights(/first-only/);
  const frames = [
    flightSample({ headers: { rsc: "1", "next-router-prefetch": "1" }, body: "partial" }),
    flightSample({ address: secondAccess.replace("/two/", "/one/"), body: "first-only" }),
    flightSample({ address: secondAccess.replace(":3000/", ":3001/"), body: "other origin" }),
    flightSample({ headers: {}, type: "text/html" }),
    flightSample(),
  ];
  for (const { request, response } of frames) await flights.inspect(request, response);
  await openSecond(flights, ...frames);
  flights.assertPrefetchClean(secondAccess);
});

test("a later good response never hides an unsafe or uninspected first navigation", async () => {
  const flights = accessFlights(/first-only/);
  const valid = flightSample();
  await flights.inspect(valid.request, valid.response);
  for (const options of [
    { body: "partial" },
    { body: "Permissions unavailable first-only" },
    { body: "Permissions unavailable NEXT_NOT_FOUND" },
    { status: 404 },
    { type: "text/html" },
  ]) {
    const bad = flightSample(options);
    await flights.inspect(bad.request, bad.response);
    await assert.rejects(openSecond(flights, bad, valid), assert.AssertionError);
  }
  await assert.rejects(openSecond(flights, flightSample(), valid), assert.AssertionError);
  await openSecond(flights, valid);
});

test("a clean navigation cannot erase an unsafe second server prefetch", async () => {
  for (const options of [
    { body: "first-only" },
    { body: "NEXT_HTTP_ERROR_FALLBACK" },
    { status: 500 },
    { type: "text/html" },
  ]) {
    const flights = accessFlights(/first-only/);
    const prefetch = flightSample({ ...options, headers: { rsc: "1", "next-router-prefetch": "1" } });
    const good = flightSample();
    for (const { request, response } of [prefetch, good]) await flights.inspect(request, response);
    await openSecond(flights, prefetch, good);
    assert.throws(() => flights.assertPrefetchClean(secondAccess), /Unsafe Access prefetch/);
  }
});
