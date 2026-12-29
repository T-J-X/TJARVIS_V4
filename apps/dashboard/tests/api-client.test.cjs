"use strict";

// Run with node --test tests/api-client.test.cjs after installing the dashboard.
// The API is exercised in process by its existing OpenAPI smoke test. Only
// synthetic responses cross into the client. No HTTP server or session is used.
const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const { mkdtempSync, rmSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { join, resolve } = require("node:path");
const { test, after } = require("node:test");
const { sample: previewCatalogues } = require("./example-fixtures.cjs");

const dashboard = resolve(__dirname, "..");
const originalFetch = globalThis.fetch;
let transport;
globalThis.fetch = async (...args) => {
  if (!transport) throw new Error("No synthetic response configured");
  return transport(...args);
};
after(() => { globalThis.fetch = originalFetch; });

function compileClient() {
  const output = mkdtempSync(join(tmpdir(), "tjarvis-client-"));
  try {
    execFileSync(process.execPath, [
      require.resolve("typescript/bin/tsc"), "--module", "commonjs", "--target", "ES2022",
      "--strict", "--skipLibCheck", "--outDir", output, "app/lib/api/client.ts",
    ], { cwd: dashboard, stdio: "inherit" });
    return {
      client: require(join(output, "client.js")),
      errors: require(join(output, "errors.js")),
    };
  } finally {
    rmSync(output, { recursive: true, force: true });
  }
}

const { client, errors } = compileClient();
const prefix = "AXUM_CLIENT_FIXTURE=";
const fixtures = execFileSync("cargo", [
  "test", "--locked", "--offline", "-p", "tjarvis-api", "--test", "route_smoke", "--",
  "--exact", "smoke_openapi_routes_are_listed_and_covered", "--nocapture", "--test-threads=1",
], {
  cwd: resolve(dashboard, "../.."), encoding: "utf8",
  env: { ...process.env, TJARVIS_PRINT_CLIENT_FIXTURES: "1" },
}).split(/\r?\n/).filter(line => line.startsWith(prefix)).map(line => JSON.parse(line.slice(prefix.length)));

const guild = "guild-123";
const root = "/v1/guilds/" + guild;
const modulePath = root + "/modules/events";
const rules = root + "/access-rules";
const rule = "rule-001";
const marker = "fixture-private-detail";
const setup = root + "/setup";
const summary = root + "/access-summary";
const health = root + "/health";
const catalog = "/v1/modules/catalog";
const modules = root + "/modules";
// Keep the Axum fixture paths fixed while varying the IDs passed to each wrapper.
const operationsFor = (guild, moduleId = "events", ruleId = rule) => [
  ["GET", "/v1/me", () => client.getMe()],
  ["GET", "/v1/me/guilds", () => client.getMeGuilds()],
  ["GET", root, () => client.getGuild(guild)],
  ["GET", root + "/sync-state", () => client.getGuildSyncState(guild)],
  ["GET", root + "/setup", () => client.getGuildSetupState(guild)],
  ["GET", root + "/access-summary", () => client.getAccessSummary(guild)],
  ["GET", root + "/modules", () => client.getGuildModules(guild)],
  ["GET", "/v1/modules/catalog", () => client.getModuleCatalog()],
  ["GET", rules, () => client.getAccessRules(guild)],
  ["GET", root + "/audit-logs", () => client.getAuditLogs(guild)],
  ["GET", root + "/health", () => client.getHealth(guild)],
  ["POST", root + "/sync", () => client.syncGuild(guild)],
  ["PUT", modulePath, body => client.upsertModuleConfig(guild, moduleId, body)],
  ["POST", modulePath + "/publish", () => client.publishModule(guild, moduleId)],
  ["POST", modulePath + "/test", () => client.testModule(guild, moduleId)],
  ["POST", rules, body => client.createAccessRule(guild, body)],
  ["PATCH", rules + "/" + rule, body => client.updateAccessRule(guild, ruleId, body)],
  ["DELETE", rules + "/" + rule, () => client.deleteAccessRule(guild, ruleId)],
].map(([method, path, wrapper]) => {
  const fixture = fixtures.find(row => row.method === method && row.path === path);
  assert.ok(fixture, method + " " + path);
  return { ...fixture, invoke: () => wrapper(structuredClone(fixture.body)) };
});

const operations = operationsFor(guild);

function guildOperations(id) {
  const scoped = operationsFor(id).filter(op => op.path.startsWith(root));
  assert.equal(scoped.length, 15);
  return scoped;
}

function read(path) {
  return operations.find(row => row.method === "GET" && row.path === path);
}

function json(body, status = 200) {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json; charset=utf-8" },
  });
}

async function send(op, reply, invoke = op.invoke) {
  const calls = [];
  transport = (url, init = {}) => {
    calls.push({ url, init });
    if (reply instanceof Error) throw reply;
    return reply;
  };
  try {
    const result = await invoke();
    // Assert outside fetch so the client's exception handling cannot hide a mismatch.
    assert.equal(calls.length, 1, op.path);
    const [{ url, init }] = calls;
    assert.equal(url, op.path);
    assert.equal(init.redirect, "error");
    assert.equal(init.cache, "no-store");
    assert.equal(init.method ?? "GET", op.method);
    const requestBody = init.body == null ? null : JSON.parse(init.body);
    // Named publish/test calls send {}. Direct requests retain the empty Axum body.
    const namedPost = invoke === op.invoke && op.method === "POST" &&
      /\/modules\/[^/]+\/(?:publish|test)$/.test(op.path);
    const expectedBody = namedPost ? {} : op.body;
    assert.deepEqual(requestBody, expectedBody);
    if (expectedBody === null) assert.equal(init.body, undefined);
    if (init.body != null) {
      assert.match(new Headers(init.headers).get("content-type"), /^application\/json(?:;|$)/i);
    }
    return result;
  } finally {
    transport = undefined;
  }
}

function rejected(result, label) {
  assert.equal(errors.isApiErrorEnvelope(result), true, label);
  assert.deepEqual(Object.keys(result), ["error"], label);
  for (const key of ["code", "message", "details"]) {
    assert.equal(typeof result.error[key], "string", label);
  }
  assert.ok(!JSON.stringify(result).includes(marker), label);
}

test("all 11 reads and seven actions preserve Axum JSON and route identity", async () => {
  assert.equal(fixtures.length, 18);
  assert.equal(new Set(operations.map(op => op.method + " " + op.path)).size, 18);
  for (const op of operations) {
    const action = op.method !== "GET";
    assert.equal(op.status, action ? 501 : 200);
    const value = await send(op, json(op.response, op.status));
    assert.equal(errors.isApiErrorEnvelope(value), action, op.path);
    assert.deepEqual(value, op.response, op.path);
    const direct = await send(op, json(op.response, op.status), () => client.apiRequestJson(op.path, {
      method: op.method, body: op.body ?? undefined,
    }));
    assert.deepEqual(direct, op.response, op.path);
  }
});

test("both preview catalogues match the public Axum classes and categories for all 35 IDs", async () => {
  const op = read(catalog);
  const { modules } = await send(op, json(op.response, op.status));
  const { first, second } = previewCatalogues();
  const expected = modules.map(({ module_id, category, launch_status, pricing_class }) =>
    [module_id, category, launch_status, pricing_class]).sort();
  assert.equal(new Set(modules.map(item => item.module_id)).size, 35);
  for (const context of [first, second]) {
    const rows = context.modules.map(({ moduleId, category, launchStatus, pricingClass }) =>
      [moduleId, category.toLowerCase(), launchStatus.toLowerCase(), pricingClass.toLowerCase().replace(" ", "_")]);
    assert.deepEqual(rows.sort(), expected);
  }
});

test("each guild read binds the wrapper and direct client to the requested guild", async () => {
  const scoped = operations.filter(op => op.method === "GET" && op.path.startsWith(root));
  assert.equal(scoped.length, 8);
  for (const op of scoped) {
    for (const guild_id of [marker, null, undefined]) {
      const payload = { ...op.response, guild_id };
      rejected(await send(op, json(payload)), op.path);
      rejected(await send(op, json(payload), () => client.apiRequestJson(op.path)), op.path);
    }
  }
});

test("a foreign health entry or mismatched child check invalidates the entire read", async () => {
  const op = read(root + "/health");
  for (const wrongGuild of [true, false]) {
    const body = structuredClone(op.response);
    const entry = structuredClone(body.module_health[0]);
    entry.module_id = "utilities";
    entry.checks[0].module_id = wrongGuild ? entry.module_id : marker;
    if (wrongGuild) entry.guild_id = marker;
    body.module_health.push(entry);
    rejected(await send(op, json(body)), op.path);
  }
});

test("each read rejects absent placeholder metadata and route-specific fields", async () => {
  for (const op of operations.filter(row => row.method === "GET")) {
    const bad = { ...op.response, placeholder: "true" };
    rejected(await send(op, json(bad)), op.path);
    const incomplete = { placeholder: true, placeholder_reason: op.response.placeholder_reason };
    if (op.response.guild_id) incomplete.guild_id = op.response.guild_id;
    rejected(await send(op, json(incomplete)), op.path);
  }
});

test("a 2xx status alone cannot establish a valid guild response", async () => {
  const op = read(root);
  for (const response of [
    json(null), json(false), json([]), json(marker), json({}),
    json({ ...op.response, error: { code: "BAD", message: marker, details: marker } }),
    json(read(root + "/sync-state").response),
    new Response(null, { status: 204 }),
    new Response(marker, { status: 200, headers: { "content-type": "text/plain" } }),
    new Response("{", { status: 200, headers: { "content-type": "application/json" } }),
  ]) {
    rejected(await send(op, response), op.path);
  }
});

test("unsupported action successes cannot enable edits even for matching targets", async () => {
  for (const op of operations.filter(row => row.method !== "GET")) {
    for (const target of [guild, marker]) {
      const base = { placeholder: true, placeholder_reason: "fixture", guild_id: target };
      if (op.path.startsWith(rules)) {
        rejected(await send(op, json({ ...read(rules).response, guild_id: target })), op.path);
      } else if (op.path.endsWith("/sync")) {
        rejected(await send(op, json({ ...base, started: true })), op.path);
      } else {
        const action = op.method === "PUT" ? "upsert" : op.path.split("/").at(-1);
        for (const module_id of ["events", marker]) {
          rejected(await send(op, json({ ...base, module_id, action, accepted: true })), op.path);
        }
      }
    }
  }
});

test("raw text, malformed errors and transport failures never escape the error boundary", async () => {
  const op = read(root + "/access-summary");
  for (const reply of [
    new Response(marker, { status: 403, headers: { "content-type": "text/plain" } }),
    new Response("<html>" + marker + "</html>", { status: 502 }),
    json({ error: { code: "BAD", message: marker, details: { raw: marker } } }, 403),
    json({ error: { code: "BAD", message: marker } }, 403),
    json({ raw: marker }, 500),
    json({ error: { code: "BAD", message: marker, details: marker } }, 403),
    new Error(marker),
  ]) {
    rejected(await send(op, reply), op.path);
  }
});

function sample(path) {
  return structuredClone(read(path).response);
}

async function reject(path, body, label) {
  rejected(await send(read(path), json(body)), label);
}

// Flip one assertion at a time against apps/api/tests/anonymous_access.rs.
// These invariants apply to the anonymous scaffold only.
test("anonymous setup cannot contradict the blocked authority step", async () => {
  const changes = {
    "authority state": b => { b.authority_gate.state = "ready"; },
    "authority reason": b => { b.authority_gate.blocking_reason = null; },
    "step state": b => { b.steps.find(s => s.id === "authority_gate").state = "ready"; },
    "step blocking": b => { b.steps.find(s => s.id === "authority_gate").blocking = false; },
    "publish state": b => { b.publish_readiness.state = "ready"; },
    "publish": b => { b.publish_readiness.can_publish = true; },
    "test": b => { b.publish_readiness.can_test = true; },
    "blockers": b => {
      b.publish_readiness.blockers = b.publish_readiness.blockers.filter(id => id !== "authority_gate");
    },
    "publish step": b => { b.steps.find(s => s.id === "publish_readiness").state = "ready"; },
    "permission step": b => { b.steps.find(s => s.id === "permission_health").blocking = false; },
    "completion status": b => { b.completion.state = "complete"; },
    "bot status": b => { b.bot_install.state = "authorized"; },
    "invite": b => { b.bot_install.invite_placeholder.url = marker; },
    "completed": b => { b.completion.completed = true; },
    "next step": b => { b.completion.next_step_id = "bot_install"; },
  };
  for (const flag of ["owner", "administrator", "manage_guild_only", "can_continue"]) {
    const body = sample(setup);
    body.authority_gate[flag] = true;
    await reject(setup, body, flag);
  }
  for (const [label, change] of Object.entries(changes)) {
    const body = sample(setup);
    change(body);
    await reject(setup, body, label);
  }
});

test("anonymous access stays inactive for the dashboard and every module decision", async () => {
  await reject(summary, { ...sample(summary), active: true }, "active");
  await reject(summary, { ...sample(summary), access_tier: marker }, "tier");
  await reject(summary, { ...sample(summary), module_permission_checks: [] }, "no checks");
  const decisions = body => [body.dashboard_access, ...body.module_permission_checks];
  const count = decisions(sample(summary)).length;
  assert.ok(count >= 2);
  for (let i = 0; i < count; i++) {
    for (const [key, value] of [["granted", true], ["effective_level", "View"], ["effective_level", undefined]]) {
      const body = sample(summary);
      decisions(body)[i][key] = value;
      await reject(summary, body, `decision ${i} ${key}=${value}`);
    }
    const body = sample(summary);
    decisions(body)[i].reasons[0].hard_denial = "false";
    await reject(summary, body, "malformed reason " + i);
  }
});

test("a malformed later check or module invalidates the entire health read", async () => {
  const valid = sample(health);
  const event = valid.module_health[0];
  const translation = sample(setup).permission_snapshot.checks[0];
  valid.module_health.push({
    ...event, module_id: translation.module_id, checks: [translation],
    summary: translation.message, details: translation.fix_hint,
  });
  event.checks.push({ ...event.checks[0], capability: "fixture.second" });
  assert.deepEqual(await send(read(health), json(valid)), valid);
  for (const [field, value] of [
    ["state", marker], ["severity", "ready"], ["checked_at", null], ["checks", {}],
  ]) {
    const body = structuredClone(valid);
    body.module_health[1][field] = value;
    await reject(health, body, "entry." + field);
  }
  for (const [field, value] of [
    ["state", "warning"], ["blocking", "false"], ["scope", null], ["fix_hint", undefined],
  ]) {
    const body = structuredClone(valid);
    body.module_health[0].checks[1][field] = value;
    await reject(health, body, "check." + field);
  }
});

test("shared collection and permission fields cannot substitute for a different route", async () => {
  // Both module responses contain a modules array. Empty arrays pass every item predicate.
  const scoped = sample(modules);
  assert.deepEqual(scoped.modules, []);
  await reject(catalog, scoped, "empty guild module list on global catalogue");
  await reject(modules, { ...sample(catalog), guild_id: guild }, "catalogue items as guild summaries");
  await reject(rules, sample(summary), "decisions as rules");
  await reject(summary, sample(rules), "rules as decisions");
  const wrongChecks = sample(health);
  wrongChecks.checks = wrongChecks.module_health[0].checks;
  await reject(health, wrongChecks, "nested checks as top-level string checks");
});

function guildSample(path, id) {
  const body = sample(path);
  body.guild_id = id;
  for (const entry of body.module_health ?? []) entry.guild_id = id;
  return body;
}

test("a second synthetic guild keeps its blocked preview and valid health entries", async () => {
  const other = "guild-b";
  for (const [path, invoke] of [
    [setup, () => client.getGuildSetupState(other)],
    [summary, () => client.getAccessSummary(other)],
    [health, () => client.getHealth(other)],
  ]) {
    const body = guildSample(path, other);
    const target = path.replace(guild, other);
    const op = { ...read(path), path: target };
    assert.deepEqual(await send(op, json(body), invoke), body);
    assert.deepEqual(await send(op, json(body), () => client.apiRequestJson(target)), body);
  }
});

test("anonymous personal and audit data, ambiguous rows and unlocked Music are rejected", async () => {
  const sync = root + "/sync-state";
  await reject(sync, { ...sample(sync), state: "ready" }, "sync state");
  const concealed = sample(catalog);
  concealed.modules.at(-1).required_permissions = [marker, null];
  await reject(catalog, concealed, "malformed permission list");
  const audit = root + "/audit-logs";
  await reject(audit, { ...sample(audit), records: [
    { record_id: "entry", at: "fixture", actor: marker, action: "fixture", target: "fixture" },
  ] }, "audit record");
  await reject(root, { ...sample(root), name: marker }, "guild details");
  await reject("/v1/me", { ...sample("/v1/me"), user_id: marker }, "anonymous user");
  await reject("/v1/me/guilds", { ...sample("/v1/me/guilds"), guilds: [
    { guild_id: guild, guild_name: marker, selected: true },
  ] }, "unverified membership");
  for (const [path, key] of [[health, "module_health"], [catalog, "modules"], [rules, "rules"]]) {
    const body = sample(path);
    body[key].push(structuredClone(body[key][0]));
    await reject(path, body, "duplicate " + key);
  }
  const list = sample(catalog);
  const music = list.modules.find(item => item.module_id === "music");
  if (music) music.launch_status = "launch";
  else list.modules.push({ ...list.modules[0], module_id: "music", launch_status: "launch" });
  await reject(catalog, list, "music");
  const grants = sample(rules);
  grants.rules.find(row => row.module_id === "music").hard_denial = false;
  await reject(rules, grants, "roadmap rule");
  const mixed = sample(rules);
  mixed.rules[0].module_id = marker;
  await reject(rules, mixed, "inconsistent module scope");
});

test("a structured error must belong to this specific action", async () => {
  const [first, second] = operations.filter(op => op.method !== "GET");
  for (const op of [read(root), second]) {
    const value = await send(op, json(first.response, 501));
    rejected(value, op.path);
    assert.notEqual(value.error.code, "NOT_IMPLEMENTED");
  }
  for (const body of [
    { ...first.response, extra: marker },
    { error: { ...first.response.error, extra: marker } },
  ]) {
    const value = await send(first, json(body, 501));
    rejected(value, "unexpected fields");
    assert.equal(value.error.code, "NETWORK_ERROR");
  }
  for (const field of ["code", "message", "details"]) {
    const body = structuredClone(first.response);
    body.error[field] = marker;
    rejected(await send(first, json(body, 501)), field);
  }
});

test("noncanonical paths, unsupported methods and invalid IDs stop before transport", async () => {
  let calls = 0;
  transport = () => { calls++; throw new Error(marker); };
  try {
    for (const id of ["", ".", "..", "\n", " bad", "bad ", "bad\u0000id", "\ud800", null]) {
      rejected(await client.getGuild(id), "guild");
      rejected(await client.publishModule(guild, id), "module");
      rejected(await client.deleteAccessRule(guild, id), "rule");
    }
    for (const op of guildOperations("*")) {
      const label = op.method + " " + op.path;
      rejected(await op.invoke(), label);
      for (const segment of ["*", "%2A", "%2a", "tenant%2Awest"]) {
        const path = op.path.replace(guild, segment);
        rejected(await client.apiRequestJson(path, { method: op.method, body: op.body ?? undefined }), path);
      }
      assert.equal(calls, 0, label);
    }
    for (const path of [
      "/v1", "/v1/me/", "/v1/guilds/%2E%2E", "/v1/guilds/%", "/v1/guilds//health",
      root + "/unknown", root + "/constructor", root + "?guild_id=b", root + "/../health",
      "//invalid.example/v1/me", "/v1/guilds/%61", "/v1/guilds/b#c", rules + "/bad/extra",
    ]) rejected(await client.apiRequestJson(path), path);
    for (const [path, init] of [
      [root, { method: "POST" }], [modulePath, { method: "GET" }], [rules, { method: "DELETE" }],
      [root, { body: {} }], [root, { headers: { "bad header": marker } }],
      [modulePath, { method: "PUT", body: 1n }],
    ]) rejected(await client.apiRequestJson(path, init), path);
    assert.equal(calls, 0);
  } finally {
    transport = undefined;
  }
});

test("opaque IDs round-trip exactly and obsolete or redirected replies cannot substitute", async () => {
  for (const id of ["guild-wést", "guild/a", "guild%2Fa", "guild?x#y"]) {
    const op = { ...read(root), path: "/v1/guilds/" + encodeURIComponent(id), invoke: () => client.getGuild(id) };
    const valid = { ...op.response, guild_id: id };
    assert.deepEqual(await send(op, json(valid)), valid);
    rejected(await send(op, json(op.response)), id);
  }
  // An interior star stays literal. A percent sign in a guild ID is encoded once.
  for (const [id, segment, other] of [
    ["tenant*west", "tenant*west", "%2A"],
    ["%2A", "%252A", "tenant*west"],
  ]) {
    for (const fixture of guildOperations(id)) {
      const op = { ...fixture, path: fixture.path.replace(guild, segment) };
      const body = op.method === "GET" ? guildSample(fixture.path, id) : op.response;
      const direct = () => client.apiRequestJson(op.path, { method: op.method, body: op.body ?? undefined });
      for (const invoke of [op.invoke, direct]) {
        assert.deepEqual(await send(op, json(body, op.status), invoke), body, op.path);
        if (op.method === "GET") {
          for (const foreign of [other, "*"]) {
            rejected(await send(op, json(guildSample(fixture.path, foreign)), invoke), op.path);
          }
        }
      }
    }
  }
  const op = read(root);
  const redirect = json(op.response);
  Object.defineProperty(redirect, "redirected", { value: true });
  for (const reply of [
    redirect, json(op.response, 201),
    new Response(JSON.stringify(op.response), { headers: { "Content-Type": "application/jsonp" } }),
    json({ ...op.response, placeholder: false }), json({ ...op.response, raw: marker }),
  ]) rejected(await send(op, reply), op.path);
});

function unverified(result, label) {
  rejected(result, label);
  assert.deepEqual(result.error, {
    code: "NETWORK_ERROR",
    message: "The API response could not be verified. Refresh the page and check the server state before retrying.",
    details: "",
  }, label);
}

async function checkBothReads(path, body, label, valid) {
  const op = read(path);
  body.placeholder_reason = marker;
  for (const invoke of [op.invoke, () => client.apiRequestJson(path)]) {
    const result = await send(op, json(body), invoke);
    if (valid) assert.deepEqual(result, body, label);
    else unverified(result, label);
  }
}

// Change one module reference at a time, preserving agreement with any children.
// Preserve a valid first row so a later wildcard has to invalidate the response.
function* moduleSamples(module_id) {
  const list = sample(catalog);
  list.modules.findLast(row => row.module_id !== "music").module_id = module_id;
  yield [catalog, list, "catalogue"];

  const decisions = sample(summary);
  decisions.module_permission_checks.at(-1).scope = "module:" + module_id;
  yield [summary, decisions, "permission scope"];

  const grants = sample(rules);
  const grant = grants.rules.findLast(row => row.module_id !== "music");
  grant.module_id = module_id;
  grant.scope = "module:" + module_id;
  yield [rules, grants, "matching rule scope"];

  const permissions = sample(setup);
  const checks = permissions.permission_snapshot.checks;
  checks.push({ ...checks[0], module_id });
  yield [setup, permissions, "setup check"];
  for (const key of ["required_ids", "starter_ids", "selected_ids"]) {
    const body = sample(setup);
    body.starter_modules[key].push(module_id);
    yield [setup, body, "starter_modules." + key];
  }

  for (const nested of [true, false]) {
    const body = sample(health);
    const entry = structuredClone(body.module_health[0]);
    entry.module_id = module_id;
    entry.checks = nested ? entry.checks.map(check => ({ ...check, module_id })) : [];
    body.module_health.push(entry);
    yield [health, body, nested ? "matching health checks" : "health without checks"];
  }
}

test("matching wildcard module references invalidate the whole anonymous response", async () => {
  for (const [path, body, label] of moduleSamples("*")) {
    await checkBothReads(path, body, label, false);
  }
});

test("embedded stars and literal percent text survive every module response field", async () => {
  for (const id of ["event*west", "%2A"]) {
    for (const [path, body, label] of moduleSamples(id)) {
      await checkBothReads(path, body, label, true);
    }
  }
});

test("every returned grant requires a concrete unpadded recipient without controls", async () => {
  const count = sample(rules).rules.length;
  assert.ok(count > 0);
  for (let i = 0; i < count; i++) {
    for (const value of [
      "*", "", "  ", " " + marker, marker + " ", "\u00a0" + marker,
      marker + "\0x", marker + "\nx", marker + "\u0085x", null,
    ]) {
      const body = sample(rules);
      body.rules[i].granted_to = value;
      await checkBothReads(rules, body, "recipient in rule " + i, false);
    }
  }
});

test("distinct rule recipients preserve opaque punctuation, case and internal spaces", async () => {
  for (const value of ["fixture:subject*west", "%2A", ".", "..", "Fixture:Two Words"]) {
    const body = sample(rules);
    body.rules[0].granted_to = value;
    body.rules[1].rule_id = "*";
    await checkBothReads(rules, body, "literal recipient and rule key", true);
  }
});

test("wildcard module actions stop before transport for named and direct requests", async () => {
  const actions = operationsFor(guild, "*").filter(op => op.path.startsWith(modulePath));
  assert.equal(actions.length, 3);
  let calls = 0;
  transport = () => { calls++; throw new Error(marker); };
  try {
    for (const op of actions) {
      unverified(await op.invoke(), op.path);
      assert.equal(calls, 0, op.path);
      for (const segment of ["*", "%2A", "%2a", "event%2Awest", "event%2awest"]) {
        const path = op.path.replace(modulePath, modules + "/" + segment);
        unverified(await client.apiRequestJson(path, { method: op.method, body: op.body ?? undefined }), path);
        assert.equal(calls, 0, path);
      }
    }
  } finally {
    transport = undefined;
  }
});

test("literal module and rule keys keep canonical paths, request bodies and route-specific 501 errors", async () => {
  for (const [id, segment] of [["event*west", "event*west"], ["%2A", "%252A"], ["*", "*"]]) {
    const actions = operationsFor(guild, id, id).filter(op =>
      op.path === rules + "/" + rule || (id !== "*" && op.path.startsWith(modulePath)));
    assert.equal(actions.length, id === "*" ? 2 : 5);
    for (const fixture of actions) {
      const path = fixture.path.startsWith(modulePath)
        ? fixture.path.replace(modulePath, modules + "/" + segment)
        : rules + "/" + segment;
      const op = { ...fixture, path };
      const direct = () => client.apiRequestJson(path, { method: op.method, body: op.body ?? undefined });
      for (const invoke of [op.invoke, direct]) {
        assert.deepEqual(await send(op, json(op.response, 501), invoke), op.response, path);
      }
    }
  }
});
