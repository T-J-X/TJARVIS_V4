const assert = require("node:assert/strict");

const suffix = "/modules/activity-and-audit-logging";
const componentType = /^text\/x-component(?:\s*;|\s*$)/i;
const forbidden = /AuditNotificationPreview|audit-preview-title|Staff notification preview|Example event|Example notification|config\.published|permission\.missing|ticket\.closed|Ticket closed|Permission missing|Configuration published/i;

// Inspect the exact response before the loopback guard fulfils the request.
// Chromium can discard an intercepted body before response.text() on the
// client side. Retain only the matching request identity, never its body.
function auditFlights() {
  const checked = new WeakSet();
  return {
    async inspect(request, response) {
      if (!new URL(request.url()).pathname.endsWith(suffix) || response.status() !== 200 ||
          !componentType.test(response.headers()["content-type"])) return;
      const body = await response.text();
      if (body.includes("Configuration unavailable") && !forbidden.test(body) &&
          !/NEXT_NOT_FOUND|NEXT_HTTP_ERROR_FALLBACK/.test(body)) checked.add(request);
    },
    verified(response) {
      return checked.has(response.request());
    },
  };
}

// Start on the first setup page inside the guild suite's guarded context.
// Inspect links disable prefetch, so the second detail click must yield a flight.
async function checkAuditSwitch({ page, first, second, width, fits, switchServer, flights }) {
  const preview = page.getByRole("region", { name: "Staff notification preview", exact: true });
  const select = preview.getByRole("combobox", { name: "Example event", exact: true });
  const code = preview.getByRole("status").locator("code");
  const origin = new URL(page.url()).origin;
  let stage = "opening the first preview";

  async function openAudit(base) {
    const nav = page.getByRole("navigation", {
      name: width < 768 ? "Mobile navigation" : "Server navigation",
    });
    await nav.getByRole("link", { name: "Modules", exact: true }).click();
    await page.waitForURL(origin + base + "/modules");
    const inspect = page.getByRole("link", { name: "Inspect Activity & Audit Logging", exact: true });
    const path = base + suffix;
    assert.ok((await inspect.getAttribute("href")) === path);
    if (base === second) {
      stage = "checking the second component stream";
      const [response] = await Promise.all([
        page.waitForResponse((res) => {
          const url = new URL(res.url());
          return url.origin === origin && url.pathname === path &&
            componentType.test(res.headers()["content-type"]);
        }),
        inspect.click(),
      ]);
      assert.ok(response.status() === 200);
      assert.ok(flights.verified(response));
    } else {
      await inspect.click();
    }
    await page.waitForURL(origin + path);
    await page.getByRole("heading", { name: "Configuration unavailable", exact: true }).waitFor();
    await fits(path);
  }

  async function selected(name) {
    await code.filter({ hasText: name }).waitFor();
    assert.ok((await code.innerText()) === name);
    assert.ok((await select.inputValue()) === name);
  }

  try {
    await openAudit(first);
    await selected("config.published");

    // Only booleans leave the page. A reload also destroys this handle, so
    // a full document navigation cannot accidentally pass the switch check.
    const unchanged = await page.evaluateHandle(() => {
      const entries = (store) => Object.keys(store).sort().map((key) => [key, store.getItem(key)]);
      const storage = () => JSON.stringify([entries(localStorage), entries(sessionStorage)]);
      const before = storage();
      const url = location.href;
      return (sameURL) => (!sameURL || location.href === url) && storage() === before;
    });
    try {
      stage = "checking memory-only selection";
      let requested = false;
      const onRequest = () => { requested = true; };
      page.on("request", onRequest);
      try {
        await select.selectOption("ticket.closed");
        await selected("ticket.closed");
        await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
        assert.ok(!requested && await unchanged.evaluate((check) => check(true)));
      } finally {
        page.off("request", onRequest);
      }

      stage = "switching servers without reloading";
      await switchServer(second);
      await openAudit(second);
      stage = "checking the second document";
      assert.ok(await unchanged.evaluate((check) => check(false)));
      assert.ok((await page.locator("#server-selector").inputValue()) === second.split("/")[2]);
      assert.ok((await preview.count()) === 0);
      assert.ok(!forbidden.test(await page.locator(".app-shell").innerHTML()));
    } finally {
      await unchanged.dispose();
    }

    stage = "checking the first preview after reload";
    await switchServer(first);
    await openAudit(first);
    await preview.waitFor();
    assert.ok((await page.reload())?.status() === 200);
    await selected("config.published");
    await fits(first + suffix);
  } catch {
    // Assertions and Playwright errors can contain fixture bodies or URLs.
    throw new Error("Audit switch failed while " + stage);
  }
}

module.exports = { auditFlights, checkAuditSwitch };
