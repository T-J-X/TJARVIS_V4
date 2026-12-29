"use strict";

// Compile the route's real resolvers. Give each check an independent copy
// of the server fixture, including every module that holds a reference to it.
const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const { mkdtempSync, rmSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { join } = require("node:path");
const { after } = require("node:test");

const out = mkdtempSync(join(tmpdir(), "tjarvis-examples-"));
after(() => rmSync(out, { recursive: true, force: true }));
execFileSync(process.execPath, [
  require.resolve("typescript/bin/tsc"), "--module", "commonjs", "--target", "ES2022",
  "--strict", "--skipLibCheck", "--resolveJsonModule", "--esModuleInterop", "--outDir", out,
  "app/lib/module-inspection.ts", "app/lib/channel-rename-example.ts",
  "app/lib/ticket-example.ts", "app/lib/verification-example.ts", "app/lib/responder-example.ts",
  "app/lib/translation-destinations.ts", "app/lib/translation-mesh-example.ts", "app/lib/translation-route-example.ts",
  "app/lib/translation-mesh-display.ts",
  "app/lib/moderation-example.ts", "app/lib/welcome-example.ts",
  "app/lib/events-example.ts", "app/lib/event-studio-example.ts", "app/lib/event-series.ts", "app/lib/event-copy.ts",
], { cwd: join(__dirname, ".."), stdio: "inherit" });

function sample() {
  for (const name of [
    "dashboard-data", "example-targets", "ticket-example", "verification-example", "responder-example",
    "translation-destinations", "translation-mesh-example", "translation-route-example", "moderation-example", "welcome-example",
    "destination-example", "events-example", "event-studio-example", "module-inspection", "channel-rename-example",
  ]) {
    delete require.cache[join(out, name + ".js")];
  }
  const { getGuildContext, permissionDisplayLevel } = require(join(out, "dashboard-data.js"));
  const samplePath = join(out, "module-access.sample.json");
  delete require.cache[samplePath];
  const inspectionSnapshot = require(samplePath);
  const channelPath = join(out, "channel-rename.sample.json");
  delete require.cache[channelPath];
  const channelSnapshot = require(channelPath);
  const meshPath = join(out, "translation-mesh.sample.json");
  delete require.cache[meshPath];
  const meshSnapshot = require(meshPath);
  const routePath = join(out, "translation-route.sample.json");
  delete require.cache[routePath];
  const routeSnapshot = require(routePath);
  const { translationRouteExample } = require(join(out, "translation-route-example.js"));
  const { translationMeshExample } = require(join(out, "translation-mesh-example.js"));
  const { channelRenameExample } = require(join(out, "channel-rename-example.js"));
  const { inspectModuleExample, serverAccessExample } = require(join(out, "module-inspection.js"));
  const { ticketExample } = require(join(out, "ticket-example.js"));
  const { verificationExample } = require(join(out, "verification-example.js"));
  const { responderExample, responderHealthSample } = require(join(out, "responder-example.js"));
  const { translationDestinations } = require(join(out, "translation-destinations.js"));
  const { showModerationExample } = require(join(out, "moderation-example.js"));
  const { welcomeExample } = require(join(out, "welcome-example.js"));
  const { eventDestinations } = require(join(out, "events-example.js"));
  const { eventStudioExample } = require(join(out, "event-studio-example.js"));
  const client = require(join(out, "api/client.js"));
  const first = getGuildContext("guild-1111");
  const second = getGuildContext("guild-2222");
  assert.ok(first && second && ticketExample(first, "tickets-and-transcripts"));
  assert.ok(verificationExample(first, "verification-and-anti-raid"));
  return {
    first, second, permissionDisplayLevel, inspectionSnapshot, inspectModuleExample, serverAccessExample, channelSnapshot, channelRenameExample,
    ticketExample, verificationExample, responderExample, responderHealthSample,
    translationDestinations, translationMeshExample, meshSnapshot, translationRouteExample, routeSnapshot,
    showModerationExample, welcomeExample, eventDestinations, eventStudioExample, client,
  };
}

module.exports = {
  sample,
  schedule: require(join(out, "event-schedule.js")),
  eventCopy: require(join(out, "event-copy.js")),
  series: require(join(out, "event-series.js")),
  meshDisplay: require(join(out, "translation-mesh-display.js")).meshDisplay,
};
