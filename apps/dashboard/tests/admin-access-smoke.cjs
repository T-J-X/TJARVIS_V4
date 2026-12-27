"use strict";

// Run against the synthetic production build on an isolated loopback port.
const assert = require("node:assert/strict");
const { chromium } = require("playwright");

const input = process.argv[2] ?? "http://127.0.0.1:3000";
assert.ok(/^http:\/\/127\.0\.0\.1:[1-9]\d{0,4}\/?$/.test(input), "Use a loopback origin with a port");
const { origin } = new URL(input);
const admin = ["/admin/founders", "/admin/grants"];
const billing = "/account/billing";
const title = "Administration unavailable";
const records = /System Founder|Co-Owner|u-found-|\b\d{17,20}\b|Discord User ID|discordUserId|grantedAt|grantedBy|2026-06-0[12]T|founder_lifetime|founder_grant|Initial bootstrap founder entitlement|Manual placeholder grant|Founder controls|Grant matrix|Admin grants/i;
const workspace = /guild-1111|guild-2222|Acme Operations|Creator Hub|Founder · Lifetime|translations-and-language-mesh/;
const claims = { "x-platform-super-admin": "true", "x-founder": "true", "x-permission-level": "Admin", "x-guild-id": "guild-1111" };

function checkText(text, path) {
  // Do not echo the response in a failing assertion.
  assert.ok(!records.test(text), "Unexpected roster or grant data on " + path);
  if (path.startsWith("/admin/")) {
    assert.ok(text.includes(title), "Missing unavailable state on " + path);
    assert.ok(!workspace.test(text), "Unexpected server data on " + path);
  } else {
    assert.ok(!text.includes("/admin/"), "Public navigation exposes administration");
  }
}

async function checkPreview(browser, width, forged) {
  const context = await browser.newContext({
    baseURL: origin, viewport: { width, height: 900 }, serviceWorkers: "block",
    hasTouch: width < 1024, isMobile: width < 768,
    extraHTTPHeaders: forged ? claims : {},
  });
  const blocked = [];
  const errors = [];
  const previews = [];
  const suffix = forged ? "?role=Admin&founder=true&administrator=true" : "";
  try {
    await context.routeWebSocket("**/*", socket => {
      blocked.push("WebSocket");
      return socket.close();
    });
    await context.route("**/*", async route => {
      const request = route.request();
      const url = new URL(request.url());
      const path = url.pathname;
      const local = ["/", billing, ...admin, "/favicon.ico"].includes(path) ||
        path.startsWith("/_next/static/") || /^\/server\/[^/]+\/setup$/.test(path);
      if (url.origin !== origin || url.username || url.password || !local || request.method() !== "GET") {
        blocked.push(request.resourceType());
        return route.abort();
      }
      // Intercept the first hop so no redirect can escape the origin guard.
      const response = await route.fetch({ maxRedirects: 0 });
      try {
        if (response.status() >= 300 && response.status() < 400) {
          blocked.push("redirect");
          return await route.abort();
        }
        await route.fulfill({ response });
      } finally {
        await response.dispose();
      }
    });
    const page = await context.newPage();
    page.setDefaultTimeout(10000);
    page.on("pageerror", error => errors.push(error.name));

    async function visit(path) {
      const url = origin + path + suffix;
      const document = await page.goto(url);
      assert.equal(document.status(), 200, path);
      assert.equal(page.url(), url);
      assert.match(document.headers()["content-type"], /^text\/html/);
      checkText(await document.text(), path);
      checkText(await page.content(), path);
      const flight = await context.request.get(url, { headers: { RSC: "1" }, maxRedirects: 0 });
      try {
        assert.equal(flight.status(), 200, path);
        assert.match(flight.headers()["content-type"], /^text\/x-component/);
        checkText(await flight.text(), path);
      } finally {
        await flight.dispose();
      }
      assert.equal(await page.locator("form, input, table, [role=table], iframe").count(), 0);
      assert.equal(await page.getByRole("link", { name: /sign[ -]?in|log[ -]?in|authorize/i }).count(), 0);
      assert.equal(await page.locator('a[href*="auth"], a[href*="login"], a[href*="signin"]').count(), 0);
      assert.equal(await page.locator('a[href^="/admin/"]').count(), 0);
    }

    for (const path of admin) {
      await visit(path);
      const main = page.locator("main");
      assert.equal(await main.count(), 1);
      await main.getByRole("heading", { name: title, exact: true }).waitFor();
      assert.equal(await main.getByRole("heading").count(), 1);
      assert.equal(await page.locator('button, [role=button], a:not([href="/"])').count(), 0);
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth));
      const back = main.getByRole("link", { name: "Back to servers", exact: true });
      assert.equal(await back.getAttribute("href"), "/");
      previews.push(await main.innerText());
      await back.click();
      await page.waitForURL(origin + "/");
      await page.getByRole("heading", { name: "Your servers", exact: true }).waitFor();
      // The original Next document may retain the admin route's script URL.
      // Check the active page here and the complete fresh home response below.
      checkText(await page.locator("main").innerHTML(), "/");
      assert.equal(await page.locator('a[href^="/admin/"]').count(), 0);
    }
    assert.equal(previews[0], previews[1]);

    await visit("/");
    const servers = page.locator('a[href^="/server/"][href$="/setup"]');
    const paths = await servers.evaluateAll(links => links.map(link => link.pathname));
    assert.equal(paths.length, 2);
    assert.equal(new Set(paths).size, 2);
    for (const link of await servers.all()) assert.ok(await link.isVisible());
    await page.locator('a[href="/account/billing"]').click();
    await page.waitForURL(origin + billing);
    await page.getByRole("heading", { name: /Billing/ }).waitFor();
    checkText(await page.content(), billing);
  } finally {
    // A client navigation can leave a server-link prefetch in flight.
    // Stop the pages before releasing the loopback request guard.
    try {
      await Promise.all(context.pages().map(page => page.close()));
      await context.unrouteAll({ behavior: "wait" });
    } finally {
      await context.close();
    }
  }
  assert.deepEqual(blocked, []);
  assert.deepEqual(errors, []);
  return previews[0];
}

async function main() {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH });
  try {
    for (const width of [1440, 820, 390, 320]) {
      const anonymous = await checkPreview(browser, width, false);
      assert.equal(await checkPreview(browser, width, true), anonymous);
      console.log(width + "px passed: anonymous and claimed admin, HTML, RSC, home and billing");
    }
  } finally {
    await browser.close();
  }
}

main().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
