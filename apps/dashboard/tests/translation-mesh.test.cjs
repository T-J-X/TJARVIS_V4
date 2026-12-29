"use strict";

const assert = require("node:assert/strict");
const { test } = require("node:test");
const { sample } = require("./example-fixtures.cjs");

const moduleId = "translations-and-language-mesh";

test("the three sources preserve saved language order without channel, mesh or message identifiers", () => {
  const { first, translationMeshExample } = sample();
  const sources = translationMeshExample(first, moduleId);
  assert.deepEqual(sources.map(s => [s.channel, s.language, s.code]), [
    ["#general", "English", "en"], ["#announcements", "French", "fr"], ["#alerts", "German", "de"],
  ]);
  for (const source of sources) {
    assert.deepEqual(source.original.map(r => r.channel), [
      ...sources.filter(other => other !== source).map(other => other.channel), null,
    ]);
    assert.deepEqual(source.original.map(r => r.state), ["candidate", "candidate", "missing"]);
    assert.deepEqual(source.original[2], { channel: null, code: "es", language: "Spanish", state: "missing" });
    assert.deepEqual([source.echo, source.noIntent], ["translated", "unconfirmed"]);
  }
  assert.doesNotMatch(JSON.stringify(sources), /guild-|mesh_id|channel_id|c-[123]|removed-example|wa-|alias|webhook|module_id/);
});

test("a retry omits just the recorded destination and never moves a missing target", () => {
  const { first, meshSnapshot, translationMeshExample } = sample();
  const saved = structuredClone(meshSnapshot);
  const view = () => translationMeshExample(first, moduleId);
  const sources = view();
  assert.deepEqual(sources.map(s => s.retry.find(r => r.state === "recorded").channel),
    ["#announcements", "#alerts", "#general"]);
  for (const source of sources) {
    assert.equal(source.retry.filter(r => r.state === "candidate").length, 1);
    assert.deepEqual(source.retry.at(-1), source.original.at(-1));
  }
  first.objects.channels.reverse();
  assert.deepEqual(view(), sources);
  sources[0].original[0].channel = "changed";
  assert.equal(view()[0].original[0].channel, "#announcements");
  assert.deepEqual(meshSnapshot, saved);
});

test("a server name, Founder label or current module status cannot manufacture a grant", () => {
  const { first, second, inspectionSnapshot, translationMeshExample } = sample();
  for (const context of [null, second, structuredClone(first), { ...first, guild: second.guild },
    { ...first, setup: second.setup }, { ...first, objects: second.objects }, { ...first, modules: second.modules }]) {
    assert.equal(translationMeshExample(context, moduleId), undefined);
  }
  for (const id of ["events", "", "*", "translations", moduleId.toUpperCase()]) {
    assert.equal(translationMeshExample(first, id), undefined);
  }
  const grant = inspectionSnapshot.compiled_modules.find(row => row.module_id === moduleId);
  grant.locked_by_entitlement = true;
  assert.equal(translationMeshExample(first, moduleId), undefined);
  grant.locked_by_entitlement = false;
  grant.enabled = true;
  first.modules.find(m => m.moduleId === moduleId).status.enabled = true;
  assert.equal(translationMeshExample(first, moduleId), undefined);
});

function rejects(changes) {
  for (const change of changes) {
    const { first, meshSnapshot, translationMeshExample } = sample();
    change(first, meshSnapshot);
    assert.equal(translationMeshExample(first, moduleId), undefined, change.toString());
  }
}

test("untrusted channels, setup and alias scopes withhold the whole example", () => {
  rejects([
    c => { c.objects.channels.pop(); },
    c => { c.objects.channels.push({ id: "removed-example", name: "#replacement" }); },
    c => { c.objects.channels[1].id = "other"; },
    c => { c.objects.channels[0].name = "#different"; },
    c => { c.objects.channels[0] = c.objects.channels[1]; },
    c => { c.objects.webhookAliases[1].channelScope = ["*"]; },
    c => { c.moduleHealth[moduleId].state = "ready"; },
    c => { delete c.modules[0]; },
  ]);
});

test("only the exact synthetic mesh and one binding for every node reach the dashboard", () => {
  rejects([
    (_, m) => { m.guild_id = "other"; },
    (_, m) => { m.module_id = "events"; },
    (_, m) => { m.extra = "ignored?"; },
    (_, m) => { m.nodes.reverse(); },
    (_, m) => { m.nodes[0].language = "fr"; },
    (_, m) => { m.nodes[3].channel_id = "c-1"; },
    (_, m) => { delete m.nodes[2]; },
    (_, m) => { m.sources[0] = m.sources[1]; },
    (_, m) => { m.sources[2].channel_id = "removed-example"; },
    (_, m) => { m.sources.push(m.sources[0]); },
  ]);
});

test("contradictory states, fallback channels and unknown planner results fail closed", () => {
  rejects([
    (_, m) => { m.sources[0].original[0] = "candidate"; },
    (_, m) => { m.sources[0].original[3] = "candidate"; },
    (_, m) => { m.sources[0].retry[1] = "candidate"; },
    (_, m) => { m.sources[0].retry[2] = "recorded"; },
    (_, m) => { m.sources[1].retry[0] = "ready"; },
    (_, m) => { m.sources[1].retry = null; },
    (_, m) => { m.sources[1].original.pop(); },
    (_, m) => { delete m.sources[2].original[1]; },
    (_, m) => { m.sources[2].echo = "ok"; },
    (_, m) => { m.sources[2].no_intent = "ok"; },
    (_, m) => { m.sources[2].message = "unexpected"; },
  ]);
});
