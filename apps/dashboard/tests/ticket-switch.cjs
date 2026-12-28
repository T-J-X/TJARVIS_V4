const assert = require("node:assert/strict");

const suffix = "/modules/tickets-and-transcripts";
const { componentType, previewFlights } = require("./preview-flight.cjs");
const { ticketMarkers: forbidden } = require("./ticket-preview.cjs");

const ticketFlights = () => previewFlights(suffix, forbidden);

// Run immediately after the first checkTicketPreview. Exercise the same
// document in both directions using the real server chooser and Inspect links.
async function checkTicketSwitch({ page, first, second, width, fits, switchServer, flights }) {
  const origin = new URL(page.url()).origin;
  const preview = page.getByRole("region", { name: "Ticket panel preview", exact: true });
  const stage = preview.getByRole("combobox", { name: "Example stage", exact: true });
  const topic = preview.getByRole("combobox", { name: "Example topic", exact: true });
  const status = preview.getByRole("status");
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
    const inspect = page.getByRole("link", { name: "Inspect Tickets & Transcripts", exact: true });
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
    assert.equal(await stage.inputValue(), "summary");
    assert.equal(await topic.inputValue(), "access");
    await status.getByRole("heading", { name: "Closed ticket summary", exact: true }).waitFor();
    await status.getByText("Server access", { exact: true }).waitFor();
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
      await status.getByRole("heading", { name: "Get help", exact: true }).waitFor();
      await status.getByText("#general", { exact: true }).waitFor();
      assert.equal(await stage.inputValue(), "panel");
      assert.equal(await topic.inputValue(), "general");
      assert.deepEqual(await status.locator("dd").allTextContents(), ["General help", "Ask a question"]);
      assert.ok(await unchanged.evaluate(check => check()));
    } finally {
      await unchanged.dispose();
    }
  } catch {
    throw new Error("Ticket switch failed while " + step);
  }
}

module.exports = { ticketFlights, checkTicketSwitch };
