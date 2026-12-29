const assert = require("node:assert/strict");
const componentType = /^text\/x-component(?:\s*;|\s*$)/i;

// Inspect the exact response before the loopback guard fulfils the request.
// Chromium can discard an intercepted body before response.text() on the
// client side. Retain only the matching request identity, never its body.
function previewFlights(suffix, forbidden, expected = "Configuration unavailable") {
  const checked = new WeakSet();
  return {
    async inspect(request, response) {
      if (!new URL(request.url()).pathname.endsWith(suffix) || response.status() !== 200 ||
          !componentType.test(response.headers()["content-type"])) return;
      const body = await response.text();
      if (body.includes(expected) && !forbidden.test(body) &&
          !/NEXT_NOT_FOUND|NEXT_HTTP_ERROR_FALLBACK/.test(body)) checked.add(request);
    },
    verified(response) {
      return checked.has(response.request());
    },
  };
}

// Navigate without reloading. Keep a handle to the original document and
// bind the second server's exact component response to its inspect link.
async function switchPreview(
  { page, first, second, width, fits, switchServer, flights },
  { suffix, forbidden, title, preview },
) {
  const origin = new URL(page.url()).origin;
  let step = "confirming the primed preview";

  async function isolated() {
    assert.equal(await page.locator("#server-selector").inputValue(), second.split("/")[2]);
    assert.equal(await preview.count(), 0);
    assert.ok(!forbidden.test(await page.locator(".app-shell").innerHTML()));
  }

  async function open(base) {
    await switchServer(base);
    if (base === second) await isolated();
    const nav = page.getByRole("navigation", {
      name: width < 768 ? "Mobile navigation" : "Server navigation",
    });
    await nav.getByRole("link", { name: "Modules", exact: true }).click();
    await page.waitForURL(origin + base + "/modules");
    const inspect = page.getByRole("link", { name: "Inspect " + title, exact: true });
    const path = base + suffix;
    assert.equal(await inspect.getAttribute("href"), path);
    if (base === second) {
      await isolated();
      step = "checking the second server component stream";
      const [response] = await Promise.all([
        page.waitForResponse(res => {
          const url = new URL(res.url());
          return url.origin === origin && url.pathname === path &&
            componentType.test(res.headers()["content-type"]);
        }),
        inspect.click(),
      ]);
      assert.ok(response.status() === 200 && flights.verified(response));
    } else {
      await inspect.click();
    }
    await page.waitForURL(origin + path);
    await page.getByRole("heading", { name: "Configuration unavailable", exact: true }).waitFor();
    assert.equal(await page.locator(".module-status-badge").innerText(), base === second ? "No status" : "Disabled");
    await fits(path);
  }

  try {
    assert.equal(page.url(), origin + first + suffix);
    // A document navigation destroys this handle. No stored values leave the page.
    const unchanged = await page.evaluateHandle(() => {
      const entries = store => Object.keys(store).sort().map(key => [key, store.getItem(key)]);
      const snapshot = () => JSON.stringify([entries(localStorage), entries(sessionStorage)]);
      const before = snapshot();
      return () => before === snapshot();
    });
    try {
      step = "switching to the second server";
      await open(second);
      step = "checking the second server detail";
      await isolated();
      assert.equal(await page.getByRole("main").locator("select, form, textarea, input").count(), 0);
      assert.ok(await unchanged.evaluate(check => check()));

      step = "returning to the first server without reloading";
      await open(first);
      assert.ok(await unchanged.evaluate(check => check()));
    } finally {
      await unchanged.dispose();
    }
  } catch {
    throw new Error(title + " switch failed while " + step);
  }
}

module.exports = { componentType, previewFlights, switchPreview };
