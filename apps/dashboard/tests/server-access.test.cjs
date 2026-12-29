"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");

test("server access counts only distinct launch decisions and matches the inspector", () => {
  const { first, second, serverAccessExample, inspectModuleExample, permissionDisplayLevel } = sample();
  const before = structuredClone(first);
  const result = serverAccessExample(first);
  assert.deepEqual(first, before);
  assert.deepEqual(result.rows.map(row => [row.moduleId, row.access, row.enabled]), [
    ["events", "Included", true],
    ["translations-and-language-mesh", "Included", false],
    ["trust-and-watchlist-system", "Locked", false],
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
