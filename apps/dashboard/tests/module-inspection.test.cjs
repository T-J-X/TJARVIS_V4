"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample: fixtures } = require("./example-fixtures.cjs");

const mesh = "translations-and-language-mesh";
const trust = "trust-and-watchlist-system";

function sample() {
  const { first, second, inspectModuleExample, inspectionSnapshot } = fixtures();
  return {
    first, second, inspectionSnapshot, diagnostics: inspectionSnapshot.compiled_modules,
    moduleAccessExample: (context, id) => inspectModuleExample(context, id).access,
    moduleConfigurationExample: (context, id) => inspectModuleExample(context, id).configuration,
  };
}

test("sample access is independent of activation, permissions, class and founder display", () => {
  const { first, second, moduleAccessExample, moduleConfigurationExample } = sample();
  const outcomes = first.modules.flatMap(module => {
    const access = moduleAccessExample(first, module.moduleId);
    return access ? [[module.moduleId, access, module.status.enabled]] : [];
  });
  assert.deepEqual(outcomes, [["events", "Included", true], [mesh, "Included", false], [trust, "Locked", false]]);
  const translation = moduleConfigurationExample(first, mesh);
  assert.equal(translation.health.state, "needs_setup");
  assert.equal(translation.health.checks[0].requestedLevel, "Publish");
  assert.equal(translation.health.checks[0].effectiveLevel, "View");
  assert.equal(moduleConfigurationExample(first, trust), undefined);
  assert.ok(first.guild.founderAccess.isActive);
  first.guild.founderAccess.isActive = false;
  first.guild.accessTier = "trial";
  first.modules.find(row => row.moduleId === trust).pricingClass = "Free";
  assert.equal(moduleAccessExample(first, mesh), "Included");
  assert.equal(moduleAccessExample(first, trust), "Locked");
  for (const row of second.modules) {
    assert.equal(moduleAccessExample(second, row.moduleId), undefined);
    assert.equal(moduleConfigurationExample(second, row.moduleId), undefined);
  }
});

test("a forged server, foreign collection or non-placeholder configuration cannot display a grant", () => {
  const { first, second, inspectionSnapshot, moduleAccessExample, moduleConfigurationExample } = sample();
  const claimed = { ...second, guild: { ...second.guild, founderAccess: first.guild.founderAccess }, owner: true };
  const invalid = [undefined, null, claimed, { ...first, guild: second.guild }, structuredClone(first)];
  for (const field of ["guild", "setup", "objects", "modules", "moduleHealth", "moduleFeatures"]) {
    invalid.push({ ...first, [field]: structuredClone(first[field]) });
  }
  for (const context of invalid) {
    assert.equal(moduleAccessExample(context, mesh), undefined);
    assert.equal(moduleConfigurationExample(context, "events"), undefined);
  }
  inspectionSnapshot.guild_id = second.guild.id;
  assert.equal(moduleAccessExample(first, mesh), undefined);
  assert.equal(moduleAccessExample(second, mesh), undefined);
  inspectionSnapshot.guild_id = first.guild.id;
  first.setup.placeholder = false;
  assert.equal(moduleAccessExample(first, mesh), undefined);
  first.setup.placeholder = true;
  first.objects.guildId = second.guild.id;
  assert.equal(moduleAccessExample(first, trust), undefined);
});

test("absent, repeated, malformed or contradictory worker rows leave access unavailable", () => {
  for (const mutate of [
    (rows, row) => rows.splice(rows.indexOf(row), 1),
    (rows, row) => rows.push({ ...row }),
    (rows, row) => rows.unshift({ ...row, locked_by_entitlement: true }),
    (_, row) => { row.locked_by_entitlement = "false"; },
    (_, row) => { row.enabled = 0; },
    (_, row) => { row.enabled = true; },
    (_, row) => { row.guild_id = "unrelated"; },
    (_, row) => { delete row.locked_by_entitlement; },
  ]) {
    const { first, diagnostics, moduleAccessExample, moduleConfigurationExample } = sample();
    const target = diagnostics.find(row => row.module_id === mesh);
    mutate(diagnostics, target);
    assert.equal(moduleAccessExample(first, mesh), undefined);
    assert.equal(moduleConfigurationExample(first, mesh), undefined);
    assert.equal(moduleAccessExample(first, "events"), "Included");
  }
  const { first, diagnostics, moduleAccessExample } = sample();
  diagnostics.find(row => row.module_id === "events").locked_by_entitlement = true;
  assert.equal(moduleAccessExample(first, "events"), undefined);
});

test("roadmap entries, unknown modules, duplicate listings and mismatched checks stay out of setup", () => {
  const { first, moduleAccessExample, moduleConfigurationExample } = sample();
  for (const id of ["music", "*", "Events", "events ", "__proto__", "constructor", null]) {
    assert.equal(moduleAccessExample(first, id), undefined);
    assert.equal(moduleConfigurationExample(first, id), undefined);
  }
  first.moduleHealth[mesh].state = "ready";
  assert.equal(moduleConfigurationExample(first, mesh), undefined);
  first.moduleHealth[mesh] = first.moduleHealth.events;
  assert.equal(moduleConfigurationExample(first, mesh), undefined);
  const event = first.modules.find(row => row.moduleId === "events");
  event.launchStatus = "Roadmap";
  assert.equal(moduleAccessExample(first, "events"), undefined);
  event.launchStatus = "Launch";
  first.modules.push({ ...event });
  assert.equal(moduleConfigurationExample(first, "events"), undefined);
});

test("the role picker gets unique names only and withholds ambiguous or malformed choices", () => {
  const { first, moduleConfigurationExample } = sample();
  const roles = first.objects.roles;
  const labels = () => moduleConfigurationExample(first, mesh).roleNames;
  assert.deepEqual(labels(), ["Admin", "Moderator", "Viewer"]);
  for (const row of [
    { ...roles[0], name: "Same ID" }, { id: "fresh", name: roles[0].name },
    { id: "fresh", name: roles[0].id }, { id: "fresh", name: " " },
    { id: "fresh", name: "*" }, { id: "fresh", name: "Other", guild_id: "other" }, null,
  ]) {
    roles.push(row);
    assert.equal(labels(), undefined);
    roles.pop();
  }
  roles.length = 0;
  assert.equal(labels(), undefined);
});
