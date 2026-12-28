"use strict";

// node --test tests/audit-check.test.cjs. All requests and responses are synthetic.
const assert = require("node:assert/strict");
const { test } = require("node:test");
const { auditFlights } = require("./audit-switch.cjs");

const base = "http://127.0.0.1/server/second/modules/";
const url = base + "activity-and-audit-logging?_rsc=fixture";
const unavailable = '1:["Configuration unavailable"]';
const request = (path = url) => ({ url: () => path });
const browser = (req) => ({ request: () => req }); // No browser body available.
function fetched(body = unavailable, status = 200, type = "text/x-component; charset=utf-8") {
  return { status: () => status, headers: () => ({ "content-type": type }), text: async () => body };
}

test("only the exact request checked before fulfilment verifies in this guard", async () => {
  const guard = auditFlights();
  const first = request();
  const sameUrl = request();
  assert.equal(guard.verified(browser(first)), false);
  await guard.inspect(first, fetched());
  assert.equal(guard.verified(browser(first)), true);
  assert.equal(guard.verified(browser(sameUrl)), false);
  assert.equal(auditFlights().verified(browser(first)), false);
  await guard.inspect(sameUrl, fetched(unavailable + " Ticket closed"));
  assert.equal(guard.verified(browser(sameUrl)), false);
  assert.equal(guard.verified(browser(first)), true);
});

test("the unavailable marker is required and cannot mask a preview or streamed error", async () => {
  const guard = auditFlights();
  const leaks = [
    "AuditNotificationPreview", "audit-preview-title", "Staff notification preview",
    "Example event", "Example notification", "config.published", "permission.missing",
    "ticket.closed", "Ticket closed", "Permission missing", "Configuration published",
    "NEXT_NOT_FOUND", "NEXT_HTTP_ERROR_FALLBACK;404",
  ];
  for (const body of ["", "Configuration", ...leaks.map((item) => unavailable + "\n2:" + item)]) {
    const req = request();
    await guard.inspect(req, fetched(body));
    assert.equal(guard.verified(browser(req)), false);
  }
});

test("wrong routes, redirects, error status and HTML skip body inspection", async () => {
  const guard = auditFlights();
  for (const [req, response] of [
    [request(base + "events?next=/modules/activity-and-audit-logging"), fetched()],
    [request(), fetched(unavailable, 302)],
    [request(), fetched(unavailable, 404)],
    [request(), fetched(unavailable, 500)],
    [request(), fetched(unavailable, 200, "text/html; charset=utf-8")],
    [request(), fetched(unavailable, 200, "text/x-component-extra")],
    [request(), fetched(unavailable, 200, "")],
  ]) {
    response.text = async () => assert.fail("unexpected body read");
    await guard.inspect(req, response);
    assert.equal(guard.verified(browser(req)), false);
  }
});

test("a failed response read cannot mark a request verified", async () => {
  const guard = auditFlights();
  const req = request();
  const response = fetched();
  response.text = async () => { throw new Error("synthetic read failure"); };
  await assert.rejects(guard.inspect(req, response), /synthetic read failure/);
  assert.equal(guard.verified(browser(req)), false);
});
