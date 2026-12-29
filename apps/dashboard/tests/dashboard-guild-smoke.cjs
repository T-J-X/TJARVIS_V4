// Run against the production build of the synthetic dashboard on loopback.
const assert = require("node:assert/strict");
const { chromium } = require("playwright");
const { checkAuditPreview } = require("./audit-preview.cjs");
const { auditFlights, checkAuditSwitch } = require("./audit-switch.cjs");
const { checkCatalogue } = require("./catalogue-smoke.cjs");
const { checkInspection } = require("./module-inspection.cjs");
const { channelFlights, checkChannelPreview } = require("./channel-rename-preview.cjs");
const { accessFlights, checkServerAccess } = require("./server-access.cjs");
const { checkTicketPreview, ticketMarkers } = require("./ticket-preview.cjs");
const { ticketFlights, checkTicketSwitch } = require("./ticket-switch.cjs");
const { checkVerificationPreview, verificationFlights } = require("./verification-preview.cjs");
const { checkResponderExample, responderFlights } = require("./responder-preview.cjs");
const { checkEventsPreview, eventsFlights, eventsMarkers } = require("./events-preview.cjs");
const { checkWelcomePreview, welcomeFlights, welcomeMarkers } = require("./welcome-preview.cjs");
const { checkModerationPreview, moderationFlights, moderationMarkers } = require("./moderation-preview.cjs");
const { checkTranslationPreview, translationFlights, translationMarkers } = require("./translation-preview.cjs");

const target = new URL(process.argv[2] || process.env.DASHBOARD_URL || "http://127.0.0.1:3000");
assert.equal(target.protocol, "http:");
assert.ok(["127.0.0.1", "localhost"].includes(target.hostname));
assert.equal(target.href, target.origin + "/", "Supply a loopback origin only");

const routes = new Map([
  ["", /Server overview/i],
  ["/setup", /Setup/i],
  ["/modules", /Module Control Centre/i],
  ["/modules/events", /Events module/i],
  ["/access", /Access|Permissions/i],
  ["/analytics", /Analytics/i],
]);
const viewports = [[1440, 960], [820, 1180], [390, 844], [320, 740]];
const workspaceData = /Acme Operations|Creator Hub|Founder · Lifetime|Dispatcher healthy|First-run onboarding|Module Control Centre/;
const primaryData = /Founder · Lifetime|Setup blocked pending server verification|Dispatcher healthy|First-run onboarding|discord.events.create|#announcements|primary-events|translations-forward|global-fallback|98[.]7%|Calendar sync|permission checks and module prerequisites|Webhook management for translations/;
const unknownGuildData = new RegExp([
  workspaceData.source, primaryData.source, ticketMarkers.source, translationMarkers.source, moderationMarkers.source, welcomeMarkers.source,
  eventsMarkers.source,
].join("|"), "i");
const secondaryEvents = new RegExp([primaryData.source, eventsMarkers.source].join("|"), "i");
const moduleData = /primary-events|translations-forward|global-fallback|Feature preview|Routing and targets/;
const notFound = /NEXT_NOT_FOUND|NEXT_HTTP_ERROR_FALLBACK/;

async function checkViewport(browser, width, height) {
  const context = await browser.newContext({
    baseURL: target.origin,
    viewport: { width, height },
    hasTouch: width < 1024,
    isMobile: width < 768,
    serviceWorkers: "block",
  });
  const blocked = [];
  const errors = [];
  const flights = auditFlights();
  const ticketChecks = ticketFlights();
  const verificationChecks = verificationFlights();
  const responderChecks = responderFlights();
  const eventChecks = eventsFlights();
  const welcomeChecks = welcomeFlights();
  const moderationChecks = moderationFlights();
  const translationChecks = translationFlights();
  const channelChecks = channelFlights();
  const accessChecks = accessFlights();
  let secondAccess;
  try {
    await context.routeWebSocket("**/*", (socket) => {
      blocked.push("websocket");
      return socket.close();
    });
    async function guard(route) {
      const request = route.request();
      const url = new URL(request.url());
      const local = ["/", "/favicon.ico"].includes(url.pathname) ||
        url.pathname.startsWith("/_next/static/") ||
        /^\/server\/[^/]+(?:\/(?:setup|access|analytics|modules(?:\/[^/]+)?))?$/.test(url.pathname);
      if (!local || url.origin !== target.origin || url.username || url.password || request.method() !== "GET") {
        blocked.push(request.resourceType());
        return route.abort();
      }
      // Next can close a reused socket during a prefetch. The pinned
      // Playwright retries ECONNRESET once on this allowlisted local GET.
      // Never follow a redirect or retry an HTTP status.
      const response = await route.fetch({ maxRedirects: 0, maxRetries: 1 });
      try {
        if (response.status() >= 300 && response.status() < 400) {
          blocked.push("redirect");
          return await route.abort();
        }
        await flights.inspect(request, response);
        await ticketChecks.inspect(request, response);
        await verificationChecks.inspect(request, response);
        await responderChecks.inspect(request, response);
        await eventChecks.inspect(request, response);
        await welcomeChecks.inspect(request, response);
        await moderationChecks.inspect(request, response);
        await translationChecks.inspect(request, response);
        await channelChecks.inspect(request, response);
        await accessChecks.inspect(request, response);
        await route.fulfill({ response });
      } finally {
        await response.dispose();
      }
    }
    const pending = new Set();
    await context.route("**/*", async (route) => {
      const handling = guard(route);
      pending.add(handling);
      try {
        await handling;
      } finally {
        pending.delete(handling);
      }
    });
    const page = await context.newPage();
    page.setDefaultTimeout(10000);
    page.on("pageerror", (error) => errors.push(error.name));
    async function visit(path) {
      const response = await page.goto(path);
      assert.equal(page.url(), target.origin + path, "Unexpected redirect from " + path);
      return response;
    }
    // Next can send a streamed not-found marker with HTTP 200 on a client
    // navigation. Check the payload as well as the visible document.
    async function flight(path, missing, forbidden, inspect) {
      const response = await context.request.get(path, { headers: { RSC: "1" }, maxRedirects: 0 });
      assert.match(response.headers()["content-type"], /^text\/x-component/, path);
      const body = await response.text();
      if (missing) {
        assert.ok([200, 404].includes(response.status()), path);
        assert.match(body, notFound, path);
      } else {
        assert.equal(response.status(), 200, path);
        assert.doesNotMatch(body, notFound, path);
      }
      assert.doesNotMatch(body, forbidden, path);
      if (inspect) inspect(body);
      await response.dispose();
    }
    async function fits(path) {
      const overflow = await page.evaluate(() =>
        document.documentElement.scrollWidth - document.documentElement.clientWidth
      );
      assert.ok(overflow <= 0, path + " overflows by " + overflow + "px at " + width);
    }

    assert.equal((await visit("/")).status(), 200);
    const paths = await page.locator('a[href^="/server/"][href$="/setup"]').evaluateAll(
      (links) => links.map((link) => link.pathname.slice(0, -"/setup".length))
    );
    assert.equal(new Set(paths).size, 2, "Expected two synthetic workspaces");
    const [first, second] = [...new Set(paths)];
    secondAccess = target.origin + second + "/access";

    async function checkSetupSummary(base) {
      const panel = page.locator(".server-summary");
      assert.equal(await panel.isVisible(), width >= 768);
      const message = base === first ? "Setup blocked pending server verification" : "Setup status unavailable";
      assert.ok((await panel.textContent()).includes(message));
      assert.equal(await panel.locator("a").getAttribute("href"), base + "/setup");
    }

    for (const id of ["unknown-guild", "__proto__", "constructor"]) {
      for (const suffix of [...routes.keys(), "/modules/tickets-and-transcripts", "/modules/moderation-and-auto-mod", "/modules/onboarding-welcome-and-goodbye", "/modules/translations-and-language-mesh"]) {
        const path = "/server/" + id + suffix;
        const response = await visit(path);
        assert.equal(response.status(), 404, path);
        // A generic error screen alone is insufficient if server data was serialized.
        assert.doesNotMatch(await response.text(), unknownGuildData, path);
        await flight(path, true, unknownGuildData);
        assert.equal(await page.locator(".app-shell, .founder-chip, .module-card").count(), 0, path);
        await fits(path);
      }
    }

    for (const [base, name, founder] of [[first, "Acme Operations", 1], [second, "Creator Hub", 0]]) {
      for (const [suffix, heading] of routes) {
        const path = base + suffix;
        const response = await visit(path);
        assert.equal(response.status(), 200, path);
        if (base === second) {
          const forbidden = suffix === "/modules/events" ? secondaryEvents : primaryData;
          assert.doesNotMatch(await response.text(), forbidden, path);
          await flight(path, false, forbidden);
        }
        await page.getByRole("heading", { name: heading }).first().waitFor();
        assert.equal(await page.getByRole("main").count(), 1, path);
        assert.equal(await page.getByRole("heading", { level: 1 }).count(), 1, path);
        assert.equal(await page.getByRole("main").locator("h1").count(), 1, path);
        assert.ok((await page.locator(".app-topbar").innerText()).includes(name), path);
        assert.equal(await page.locator(".founder-chip").count(), founder, path);
        assert.equal(await page.locator("#server-selector").inputValue(), base.split("/")[2], path);
        await checkSetupSummary(base);
        const nav = page.getByRole("navigation", {
          name: width < 768 ? "Mobile navigation" : "Server navigation",
        });
        await nav.waitFor();
        for (const section of ["setup", "modules", "access", "analytics"]) {
          await nav.locator('a[href="' + base + "/" + section + '"]').waitFor();
        }
        const content = page.locator(".dashboard-content-area");
        if (suffix === "/setup" || suffix === "/access") {
          assert.doesNotMatch(await content.innerText(), /Ready to authorize|Ready · |Ready to publish runtime/, path);
          if (base === second) {
            assert.match(await content.innerText(), /Setup unavailable|Permissions unavailable/, path);
          } else if (suffix === "/setup") {
            assert.match(await content.innerText(), /Guild authority has not been verified/, path);
            assert.equal(await content.locator('a[href^="https:"]').count(), 0);
          }
        }
        if (suffix === "/modules") {
          const links = await content.locator("article a").evaluateAll((nodes) => nodes.map((a) => a.pathname));
          assert.equal(await content.locator("article").count(), 35, path);
          assert.equal(links.length, 34, path);
          assert.equal(new Set(links).size, 34, path);
          assert.ok(links.every((link) => link.startsWith(base + "/modules/") && !link.endsWith("/music")), path);
          const badges = await content.locator("article .module-status-badge").allInnerTexts();
          if (base === second) {
            assert.equal(badges.filter((label) => label === "No status").length, 34, path);
          } else {
            assert.ok(badges.includes("Disabled") && badges.includes("Active"), path);
          }
          await checkCatalogue({ page, base, primary: base === first, width, fits });
        }
        if (suffix === "/modules/events" && base === second) {
          assert.match(await content.innerText(), /Configuration unavailable/, path);
          assert.equal(await content.locator("select").count(), 0, path);
        }
        await fits(path);
        if (base === first && suffix === "/modules/events") {
          await checkEventsPreview({
            page, first, second, response, visit, flight, fits, width, switchServer, flights: eventChecks,
          });
        }
      }

      for (const key of ["unknown-module", "constructor", "__proto__"]) {
        const missing = base + "/modules/" + key;
        const response = await visit(missing);
        assert.equal(response.status(), 404, missing);
        assert.doesNotMatch(await response.text(), moduleData, missing);
        await flight(missing, true, moduleData);
        assert.equal(await page.locator(".module-card").count(), 0, missing);
      }
      for (const key of ["music", "tickets-and-transcripts"]) {
        const path = base + "/modules/" + key;
        const response = await visit(path);
        assert.equal(response.status(), 200, path);
        const html = await response.text();
        assert.doesNotMatch(html, moduleData, path);
        assert.match(await page.locator(".app-empty-state").innerText(),
          key === "music" ? /On the roadmap/ : /Configuration unavailable/, path);
        if (key === "tickets-and-transcripts") {
          await checkTicketPreview({ page, path, html, primary: base === first, width, fits, flight });
          if (base === first) {
            await checkTicketSwitch({ page, first, second, width, fits, switchServer, flights: ticketChecks });
          } else {
            const claimed = path + "?owner=true&admin=true";
            const result = await visit(claimed);
            assert.equal(result.status(), 200);
            await checkTicketPreview({ page, path: claimed, html: await result.text(), primary: false, width, fits, flight });
          }
        } else {
          assert.doesNotMatch(html, ticketMarkers, path);
          await flight(path, false, ticketMarkers);
        }
      }
    }

    await checkInspection({ page, first, second, visit, flight, fits });
    await checkServerAccess({ page, first, second, visit, flight, fits, width, switchServer, flights: accessChecks });
    await checkChannelPreview({ page, first, second, visit, flight, fits, width, switchServer, flights: channelChecks });
    await checkAuditPreview({ page, first, second, visit, flight, fits, width });
    await checkVerificationPreview({
      page, first, second, visit, flight, fits, width, switchServer, flights: verificationChecks,
    });
    await checkWelcomePreview({
      page, first, second, visit, flight, fits, width, switchServer, flights: welcomeChecks,
    });
    await checkModerationPreview({
      page, first, second, visit, flight, fits, width, switchServer, flights: moderationChecks,
    });
    await checkResponderExample({
      page, first, second, visit, flight, fits, width, switchServer, flights: responderChecks,
    });
    await visit(first + "/modules");
    for (const [id, alias, excluded, expected] of [
      ["events", "primary-events", "translations-forward", "Active"],
      ["translations-and-language-mesh", "translations-forward", "primary-events", "Attention"],
    ]) {
      const path = first + "/modules/" + id;
      await page.locator('a[href="' + path + '"]').click();
      await page.waitForURL(target.origin + path);
      const options = await page.getByRole("combobox", { name: "Webhook alias" }).locator("option").allTextContents();
      assert.ok(options.includes(alias) && options.includes("global-fallback") && !options.includes(excluded), path);
      assert.equal(await page.locator("li .module-status-badge").innerText(), expected, path);
      await fits(path);
      await page.getByRole("link", { name: "Back to modules" }).click();
      await page.waitForURL(target.origin + first + "/modules");
    }

    async function switchServer(base) {
      if (width < 768) {
        await page.getByRole("link", { name: "Switch server" }).click();
        await page.waitForURL(target.origin + "/");
        await page.locator('a[href="' + base + '/setup"]').click();
      } else {
        await page.locator("#server-selector").selectOption(base.split("/")[2]);
      }
      await page.waitForURL(target.origin + base + "/setup");
      await page.getByRole("heading", { name: base === second ? "Setup unavailable" : "Setup checklist" }).waitFor();
      const name = base === first ? "Acme Operations" : "Creator Hub";
      assert.ok((await page.locator(".app-topbar").innerText()).includes(name));
      assert.equal(await page.locator(".founder-chip").count(), base === first ? 1 : 0);
      assert.equal(await page.locator("#server-selector").inputValue(), base.split("/")[2]);
      await checkSetupSummary(base);
      const paths = await page.locator(".app-shell nav a").evaluateAll((nodes) => nodes.map((a) => a.pathname));
      assert.ok(paths.length > 0 && paths.every((path) => path.startsWith(base + "/")));
      const text = await page.locator(".app-shell").innerText();
      if (base === second) assert.doesNotMatch(text, primaryData);
      else assert.match(text, /First-run onboarding/);
    }
    // Switch with a local query and a status selected. Neither state belongs
    // to the next server or to a persistent URL.
    const search = page.getByRole("searchbox", { name: "Search modules" });
    const category = page.getByRole("combobox", { name: "Module category" });
    await category.selectOption("Core");
    await page.getByRole("button", { name: "List view" }).click();
    await search.fill("translations");
    await page.getByRole("button", { name: "Attention", exact: true }).click();
    assert.equal(await page.locator(".module-card").count(), 1);
    assert.equal(new URL(page.url()).search, "");
    await switchServer(second);
    const nav = page.getByRole("navigation", {
      name: width < 768 ? "Mobile navigation" : "Server navigation",
    });
    await nav.getByRole("link", { name: "Modules", exact: true }).click();
    await page.waitForURL(target.origin + second + "/modules");
    await page.getByRole("heading", { name: /Module Control Centre/i }).waitFor();
    assert.equal(await search.inputValue(), "");
    assert.equal(await category.inputValue(), "");
    assert.equal(await page.locator(".module-grid").getAttribute("data-layout"), "grid");
    assert.equal(await page.locator(".module-card").count(), 35);
    assert.equal(await page.getByRole("button", { name: "All", exact: true }).getAttribute("aria-pressed"), "true");
    assert.equal(await page.locator(".founder-chip").count(), 0);
    assert.equal(await page.locator("#server-selector").inputValue(), second.split("/")[2]);
    assert.match(await page.locator(".app-topbar").innerText(), /Creator Hub/);
    const secondary = second + "/modules/translations-and-language-mesh";
    await page.locator('a[href="' + secondary + '"]').click();
    await page.waitForURL(target.origin + secondary);
    await page.getByRole("heading", { name: "Configuration unavailable" }).waitFor();
    assert.doesNotMatch(await page.locator(".app-shell").innerText(), primaryData);
    await flight(secondary, false, primaryData);
    await switchServer(first);
    await checkAuditSwitch({ page, first, second, width, fits, switchServer, flights });
    await checkTranslationPreview({
      page, first, second, visit, flight, fits, width, switchServer, flights: translationChecks,
    });
    // The last reload can still have a static asset or link prefetch in flight.
    // Finish those guarded requests before closing their page.
    await Promise.all(pending);
  } finally {
    try {
      await Promise.all(context.pages().map(page => page.close()));
      await context.unrouteAll({ behavior: "wait" });
    } finally {
      await context.close();
    }
  }
  accessChecks.assertPrefetchClean(secondAccess);
  assert.deepEqual(blocked, [], "Unexpected external request or write");
  assert.deepEqual(errors, [], "Unexpected browser exceptions");
  console.log(width + "x" + height + " passed guild isolation, catalogue filters, HTML, RSC, event-studio, events, welcome, moderation, translations, responder, verification, ticket and audit preview switching");
}

async function main() {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH });
  try {
    for (const [width, height] of viewports) await checkViewport(browser, width, height);
  } finally {
    await browser.close();
  }
}
main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
