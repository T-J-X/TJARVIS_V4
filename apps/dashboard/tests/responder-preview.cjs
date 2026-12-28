const assert = require("node:assert/strict");
const { previewFlights, switchPreview } = require("./preview-flight.cjs");

const suffix = "/modules/auto-responder-and-triggers";
const name = "Automatic reply example";
const title = "Auto-Responder and Triggers";
const markers = /Automatic reply example|responder-intent-title|Message Content Intent required|intent_required|keyword and pattern rules|#general/i;
const missingExample = /^(?![\s\S]*Automatic reply example)|^(?![\s\S]*intent_required)|^(?![\s\S]*#general)/;
const responderFlights = () => previewFlights(suffix, markers);

async function checkResponderExample(context) {
  const { page, visit, first, second, fits, flight } = context;
  const preview = page.getByRole("region", { name, exact: true });
  const badge = page.locator(".module-card .module-status-badge");

  async function disabled() {
    await preview.getByRole("heading", { name: "Message Content Intent required" }).waitFor();
    assert.equal(await badge.innerText(), "Disabled");
    assert.equal(await preview.locator("code").innerText(), "intent_required");
    assert.equal(await preview.locator("bdi").innerText(), "#general");
    assert.match(await preview.innerText(), /synthetic data/);
    assert.equal(await page.getByRole("main").locator("form, textarea, select, input, button").count(), 0);
    await fits(first + suffix);
  }

  for (const base of ["/server/unknown-guild", second, first]) {
    const missing = base !== first && base !== second;
    const path = base + suffix + (base === first ? "" : "?owner=true&admin=true");
    const response = await visit(path);
    assert.equal(response.status(), missing ? 404 : 200);
    const html = await response.text();
    await flight(path, missing, base === first ? missingExample : markers);
    if (!missing) {
      await page.getByRole("heading", { name: "Configuration unavailable", exact: true }).waitFor();
    }
    if (base === first) {
      assert.doesNotMatch(html, missingExample);
      await disabled();
    } else {
      assert.doesNotMatch(html, markers);
      assert.doesNotMatch(await page.locator("body").innerHTML(), markers);
      assert.equal(await preview.count(), 0);
      if (missing) assert.equal(await page.locator(".app-shell").count(), 0);
      else assert.equal(await badge.innerText(), "No status");
    }
  }
  await switchPreview(context, { suffix, forbidden: markers, title, preview });
  await disabled();
}

module.exports = { checkResponderExample, responderFlights };
