"use strict";

const assert = require("node:assert/strict");
const { componentType, previewFlights } = require("./preview-flight.cjs");

function prefetch(request) {
  const headers = request.headers();
  return headers["next-router-prefetch"] === "1" ||
    headers["next-router-segment-prefetch"] !== undefined ||
    headers.purpose === "prefetch";
}

function accessFlights(forbidden) {
  const navigation = previewFlights("/access", forbidden, "Permissions unavailable");
  const unsafe = new Set();
  return {
    async inspect(request, response) {
      const url = new URL(request.url());
      if (!url.pathname.endsWith("/access")) return;
      if (!prefetch(request)) return navigation.inspect(request, response);

      // Prefetched components may be partial. The server boundary still
      // applies even if the page marker is absent or no click follows.
      const key = url.origin + url.pathname;
      if (response.status() !== 200 || !componentType.test(response.headers()["content-type"])) {
        unsafe.add(key);
        return;
      }
      const body = await response.text();
      if (forbidden.test(body) || /NEXT_NOT_FOUND|NEXT_HTTP_ERROR_FALLBACK/.test(body)) {
        unsafe.add(key);
      }
    },
    assertPrefetchClean(address) {
      assert.ok(!unsafe.has(address), "Unsafe Access prefetch for the second server");
    },
    async follow(page, link, address) {
      // Bind to the first navigation request. Never wait for a successful
      // status or a preferred body. The first failure must fail the check.
      const [request] = await Promise.all([
        page.waitForRequest(req => {
          const url = new URL(req.url());
          return url.origin + url.pathname === address &&
            req.method() === "GET" && req.headers().rsc === "1" && !prefetch(req);
        }),
        link.click(),
      ]);
      const response = await request.response();
      assert.ok(response && response.request() === request, "Access navigation response missing");
      assert.equal(response.status(), 200);
      assert.match(response.headers()["content-type"] ?? "", componentType);
      assert.ok(navigation.verified(response), "Access navigation failed the server isolation check");
    },
  };
}

module.exports = { accessFlights };
