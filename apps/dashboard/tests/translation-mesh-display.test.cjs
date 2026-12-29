"use strict";

const assert = require("node:assert/strict");
const test = require("node:test");
const { sample, meshDisplay } = require("./example-fixtures.cjs");

const moduleId = "translations-and-language-mesh";

function fixture() {
  const { first, second, translationRouteExample, translationMeshExample } = sample();
  return {
    sources: translationMeshExample(first, moduleId),
    options: translationRouteExample(first, moduleId),
    unavailable: translationRouteExample(second, moduleId),
  };
}

test("only new visible mesh destinations get a message, with no single-route evidence", () => {
  const { sources, options } = fixture();
  const original = structuredClone({ sources, options });
  const observations = [];
  for (const source of sources) {
    for (const routes of [source.original, source.retry]) {
      for (const target of routes) {
        const output = meshDisplay(options, source, routes, target);
        if (target.state !== "candidate") {
          assert.equal(output, undefined);
          continue;
        }
        assert.equal(output.source.alias, null);
        assert.doesNotMatch(JSON.stringify(output), /recorded|test|wa-[123]|guild-|primary-events|c-[123]/);
        observations.push([source.code, target.code, output.listed, output.target.alias]);
      }
    }
  }
  assert.deepEqual(observations, [
    ["en", "fr", true, null], ["en", "de", true, "translations-forward"],
    ["en", "de", true, "translations-forward"],
    ["fr", "en", true, "global-fallback"], ["fr", "de", true, "translations-forward"],
    ["fr", "en", true, "global-fallback"],
    ["de", "en", false, null], ["de", "fr", true, null],
    ["de", "fr", true, null],
  ]);
  assert.deepEqual({ sources, options }, original);
});

test("a foreign, stale, missing or already copied selection cannot be reused", () => {
  const { sources, options, unavailable } = fixture();
  const [source, other] = sources;
  const current = source.original;
  assert.equal(meshDisplay(unavailable, source, current, current[0]), undefined);
  assert.equal(meshDisplay(options, source, current, structuredClone(current[0])), undefined);
  assert.equal(meshDisplay(options, source, current, other.original[0]), undefined);
  assert.equal(meshDisplay(options, source, other.original, other.original[0]), undefined);
  assert.equal(meshDisplay(options, source, source.retry, current[0]), undefined);
  assert.equal(meshDisplay(options, source, source.retry, source.retry[0]), undefined);
  assert.equal(meshDisplay(options, source, current, current[2]), undefined);
});

test("invalid, ambiguous and mismatched directions show no substituted preview", () => {
  for (const change of [
    o => { o.directions[0].status = "unknown"; },
    o => { o.directions.shift(); },
    o => { o.directions.push(o.directions[0]); },
    o => { o.channels[2].channel = "#different"; },
    o => { o.channels[0].language = "German"; },
    o => { o.channels.push(o.channels[2]); },
  ]) {
    const { sources: [source], options } = fixture();
    change(options);
    assert.equal(meshDisplay(options, source, source.original, source.original[1]), undefined);
  }
});

test("changing a returned message example cannot mutate its source or another destination", () => {
  const { sources: [source], options } = fixture();
  const chosen = () => meshDisplay(options, source, source.original, source.original[1]);
  const result = chosen();
  result.listed = false;
  result.target.alias = "other";
  result.source.channel = "other";
  assert.deepEqual(chosen(), {
    source: { language: "English", code: "en", channel: "#general", alias: null },
    target: { language: "German", code: "de", channel: "#alerts", alias: "translations-forward" },
    listed: true,
  });
});
