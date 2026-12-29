"use strict";

const assert = require("node:assert/strict");
const { expect } = require("playwright/test");

function routePreview(page, width) {
  const panel = page.getByRole("region", { name: "Language mesh", exact: true });
  const single = panel.getByRole("tabpanel", { name: "Single route" });
  const tabs = panel.getByRole("tablist", { name: "Translation mode" });
  const network = tabs.getByRole("tab", { name: "Mesh network" });
  const route = tabs.getByRole("tab", { name: "Single route" });
  const select = name => single.getByRole("combobox", { name, exact: true });
  const reverse = single.getByRole("button", { name: "Reverse direction" });
  const reset = single.getByRole("button", { name: "Reset route" });
  const native = single.getByRole("radio", { name: "Webhook-native" });
  const activate = control => width < 1024 ? control.tap() : control.press("Enter");

  async function fresh() {
    await expect(network).toHaveAttribute("aria-selected", "true");
    await expect(route).toHaveAttribute("tabindex", "-1");
    await expect(single).toBeHidden();
    if (width < 1024) await activate(route);
    else {
      await network.press("ArrowRight");
      await expect(route).toBeFocused();
      await route.press("ArrowLeft");
      await expect(network).toBeFocused();
      await network.press("ArrowLeft");
      await expect(route).toBeFocused();
      await route.press("Home");
      await expect(network).toBeFocused();
      await network.press("End");
      await expect(route).toBeFocused();
    }
    await expect(select("From")).toHaveValue("en");
    await expect(select("To")).toHaveValue("de");
    await expect(single).toContainText("Original sample test passed");
    await expect(single.locator('[data-format="embedded"] p[lang="de"]')).toBeVisible();
    await expect(select("Route alias")).toHaveCount(0);
    await activate(network);
  }

  async function exercise() {
    const before = page.url();
    await fresh();
    await activate(route);
    await activate(reverse);
    await expect(single).toContainText("Direction not listed");
    await expect(single.locator("[data-format]")).toHaveCount(0);
    await activate(reverse);
    await expect(single).toContainText("No test for these settings");
    await activate(reset);
    await expect(single).toContainText("Original sample test passed");

    if (width < 1024) await native.tap();
    else await native.press("Space");
    const alias = select("Route alias");
    await expect(alias).toHaveValue("");
    await expect(alias.locator("option")).toHaveText(["Choose an alias", "translations-forward"]);
    await expect(single.locator("[data-format]")).toHaveCount(0);
    await alias.selectOption("translations-forward");
    await expect(single.locator('[data-format="native"] strong')).toHaveText("Example member");
    await expect(single).toContainText("No test for these settings");
    const aliasLabel = single.locator('span[aria-hidden="true"] bdi');
    if (width === 320) {
      const large = await page.addStyleTag({ content: "html { font-size: 200% !important }" });
      try {
        await expect(aliasLabel).toBeVisible();
        await expect(aliasLabel).toHaveText("translations-forward");
      } finally {
        await large.evaluate(element => element.remove());
      }
    }
    await select("To").selectOption("fr");
    await expect(aliasLabel).toHaveCount(0);
    await expect(alias).toBeDisabled();
    await expect(single).toContainText("No matching translation alias");
    await expect(single.locator("[data-format]")).toHaveCount(0);
    await activate(reverse);
    await expect(alias).toHaveValue("");
    await expect(alias.locator("option")).toHaveText(["Choose an alias", "global-fallback"]);
    await alias.selectOption("global-fallback");
    await select("From").selectOption("de");
    await expect(alias).toHaveValue("");
    await expect(single).toContainText("Direction not listed");
    await select("From").selectOption("fr");
    await alias.selectOption("global-fallback");
    await expect(single.locator('[data-format="native"] p[lang="en"]')).toBeVisible();
    await activate(network);
    await expect(panel.locator("#mesh-controls select").first()).toHaveValue("2");
    await activate(route);
    await expect(alias).toHaveValue("global-fallback");
    await expect(single).not.toContainText("Original sample test passed");
    assert.equal(page.url(), before);
    assert.deepEqual(await page.evaluate(() => [localStorage.length, sessionStorage.length]), [0, 0]);
    // Leave the tab and draft changed for the real in-app server switch.
  }

  return { exercise, fresh };
}

module.exports = { routePreview };
