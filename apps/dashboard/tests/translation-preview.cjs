const assert = require("node:assert/strict");
const { checkDestinationLabel } = require("./destination-check.cjs");
const { componentType, previewFlights } = require("./preview-flight.cjs");
const { meshPreview } = require("./translation-mesh.cjs");
const { routePreview } = require("./translation-route.cjs");

const suffix = "/modules/translations-and-language-mesh";
const aliases = ["global-fallback", "translations-forward"];
const privateFields = /primary-events|\b(?:wa|c)-[123]\b|targetChannelId|moduleScope|channelScope|removed-example|message_content_required|mapped_echo|\b(?:channel_id|mesh_id)\b/;
const forbidden = new RegExp([
  privateFields.source, ...aliases, "#general", "#alerts", "#announcements",
  "Translation destination", "Target channel", "Webhook alias", "Reset selection",
  "mesh-(?:title|controls|destinations|map)", "Sample routes only", "noIntent",
  "single-panel|network-panel|Translation mode|Original sample test passed|Meet at the fountain|directions.{0,12}source",
].join("|"), "i");
const translationFlights = () => previewFlights(suffix, forbidden);

async function checkTranslationPreview({ page, first, second, visit, flight, fits, width, switchServer, flights }) {
  const channel = page.getByRole("combobox", { name: "Target channel", exact: true });
  const alias = page.getByRole("combobox", { name: "Webhook alias", exact: true });
  const reset = page.getByRole("button", { name: "Reset selection", exact: true });
  const badge = page.locator(".module-card .module-status-badge");
  const origin = new URL(page.url()).origin;
  const selected = control => control.evaluate(el => el.selectedOptions[0]?.label);
  let stage = "checking unavailable destinations";

  // Allow placeholder copy to vary, but never count a selected alias as a placeholder.
  async function choices(control, expected) {
    const current = await selected(control);
    await checkDestinationLabel(control);
    const labels = await control.evaluate(el => Array.from(el.options, option => option.label));
    assert.ok(!aliases.includes(current) && current !== "primary-events");
    assert.deepEqual(labels.filter(label => label !== current).sort(), expected);
    assert.ok(labels.length <= expected.length + 1);
    return current;
  }

  async function discovery() {
    for (const control of [channel, alias, reset]) await control.waitFor();
    assert.equal(await badge.innerText(), "Attention");
    const target = await choices(channel, ["#alerts", "#announcements", "#general"]);
    const webhook = await choices(alias, aliases);
    assert.ok(await alias.isDisabled());
    assert.equal(await channel.inputValue(), "");
    assert.equal(await alias.inputValue(), "");
    assert.equal(await page.getByText(/Automatic mirroring requires Message Content Intent/).count(), 1);
    await fits(first + suffix);
    return [target, webhook];
  }

  async function choose(target, label) {
    stage = "checking destination " + target;
    await channel.selectOption({ label: target });
    assert.equal(await selected(channel), target);
    await checkDestinationLabel(channel);
    const placeholder = await choices(alias, label ? [label] : []);
    assert.equal(await alias.inputValue(), "");
    assert.equal(await alias.isDisabled(), !label);
    const result = page.getByRole("main").getByRole("status").filter({ hasText: target });
    if (label) {
      await alias.selectOption({ label });
      assert.equal(await selected(alias), label);
      await checkDestinationLabel(alias);
      assert.ok((await result.innerText()).includes(label));
    } else {
      assert.ok(placeholder && (await result.innerText()).includes("No translation alias"));
    }
    assert.equal(page.url(), origin + first + suffix);
    await fits(first + suffix);
  }

  async function unavailable() {
    await page.getByRole("heading", { name: "Configuration unavailable", exact: true }).waitFor();
    assert.equal(await badge.innerText(), "No status");
    for (const control of [channel, alias, reset]) assert.equal(await control.count(), 0);
    assert.doesNotMatch(await page.locator(".app-shell").innerHTML(), forbidden);
    await fits(second + suffix);
  }

  async function open(base) {
    await switchServer(base);
    const nav = page.getByRole("navigation", {
      name: width < 768 ? "Mobile navigation" : "Server navigation",
    });
    await nav.getByRole("link", { name: "Modules", exact: true }).click();
    await page.waitForURL(origin + base + "/modules");
    const link = page.getByRole("link", { name: "Inspect Translations & Language Mesh", exact: true });
    const path = base + suffix;
    assert.equal(await link.getAttribute("href"), path);
    if (base === second) {
      const [response] = await Promise.all([
        page.waitForResponse(res => {
          const url = new URL(res.url());
          return url.origin === origin && url.pathname === path && componentType.test(res.headers()["content-type"]);
        }),
        link.click(),
      ]);
      assert.ok(flights.verified(response));
    } else {
      await link.click();
    }
    await page.waitForURL(origin + path);
  }

  try {
    const other = await visit(second + suffix);
    assert.equal(other.status(), 200);
    assert.doesNotMatch(await other.text(), forbidden);
    await flight(second + suffix, false, forbidden);
    await unavailable();

    stage = "checking module discovery";
    const primary = await visit(first + suffix);
    assert.equal(primary.status(), 200);
    assert.doesNotMatch(await primary.text(), privateFields);
    await flight(first + suffix, false, privateFields);
    const initial = await discovery();
    await choose("#general", "global-fallback");
    await choose("#alerts", "translations-forward");
    await choose("#announcements");
    await choose("#general", "global-fallback");
    stage = "resetting a populated selection";
    if (width < 1024) await reset.tap();
    else await reset.press("Enter");
    assert.deepEqual(await discovery(), initial);

    await choose("#alerts", "translations-forward");
    stage = "inspecting route outcomes";
    const mesh = meshPreview(page, width);
    await mesh.exercise();
    stage = "checking directional examples and native aliases";
    const route = routePreview(page, width);
    await route.exercise();
    assert.equal(await selected(channel), "#alerts");
    assert.equal(await selected(alias), "translations-forward");
    await fits(first + suffix);
    // A full reload would destroy this handle and mask stale client state.
    const original = await page.evaluateHandle(() => document);
    try {
      stage = "switching to Creator Hub";
      await open(second);
      await unavailable();
      stage = "returning to Acme Operations";
      await open(first);
      assert.deepEqual(await discovery(), initial);
      await mesh.fresh();
      await route.fresh();
      assert.ok(await original.evaluate(doc => doc === document));
    } finally {
      await original.dispose();
    }
  } catch {
    throw new Error("Translation preview failed while " + stage);
  }
}

module.exports = { checkTranslationPreview, translationFlights, translationMarkers: forbidden };
