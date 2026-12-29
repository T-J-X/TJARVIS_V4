"use strict";

const assert = require("node:assert/strict");
const { expect } = require("playwright/test");

function meshPreview(page, width) {
  const main = page.getByRole("main");
  const panel = main.getByRole("region", { name: "Language mesh", exact: true });
  const cards = panel.getByRole("listitem");
  const map = panel.locator("#mesh-map");
  const choices = panel.locator("#mesh-controls select");
  const button = name => panel.getByRole("button", { name });
  const select = name => panel.getByRole("combobox", { name, exact: true });
  const activate = control => width < 1024 ? control.tap() : control.press("Enter");
  const states = locator => locator.evaluateAll(items => items.map(item => item.dataset.state));

  async function fresh() {
    await expect(panel).toBeVisible();
    await expect(choices.nth(0)).toHaveValue("0");
    await expect(choices.nth(1)).toHaveValue("0");
    assert.deepEqual(await states(cards), ["candidate", "candidate", "missing"]);
    assert.equal(await panel.locator("dialog[open]").count(), 0);
    if (await button(/Change$/).isVisible()) {
      await expect(choices.first()).toBeHidden();
      await expect(map).toBeHidden();
    }
  }

  async function exercise() {
    const before = page.url();
    await fresh();
    const german = cards.nth(1).getByRole("button");
    const candidate = panel.getByRole("dialog", { name: "English to German", exact: true });
    const native = candidate.getByRole("radio", { name: "Webhook-native" });
    const alias = candidate.getByRole("combobox", { name: "Route alias" });
    await activate(german);
    await expect(candidate.locator('[data-format="embedded"] p[lang="de"]')).toBeVisible();
    await expect(candidate).toContainText("No test for these settings");
    await expect(candidate).not.toContainText("Original sample test passed");
    if (width < 1024) await native.tap();
    else await native.press("Space");
    await expect(alias).toHaveValue("");
    await expect(alias.locator("option")).toHaveText(["Choose an alias", "translations-forward"]);
    await expect(candidate.locator("[data-format]")).toHaveCount(0);
    await alias.selectOption("translations-forward");
    await expect(candidate.locator('[data-format="native"] strong')).toHaveText("Example member");
    await page.keyboard.press("Escape");
    await expect(candidate).toBeHidden();
    if (width >= 1024) await expect(german).toBeFocused();
    await activate(german);
    await expect(candidate.getByRole("radio", { name: "Embedded" })).toBeChecked();
    await expect(alias).toHaveCount(0);
    await activate(candidate.getByRole("button", { name: "Close route" }));
    if (await button(/Change$/).isVisible()) await activate(button(/Change$/));
    await select("Source channel").selectOption("1");
    await select("Example").selectOption("1");
    await expect(panel.locator("#mesh-destinations + [aria-live]")).toContainText("1 candidate");
    const expected = ["candidate", "recorded", "missing"];
    assert.deepEqual(await states(cards), expected);
    await expect(cards.nth(0)).toContainText("#general");
    await expect(cards.nth(1)).toContainText("Already copied");
    if (await button(/Done$/).isVisible()) await activate(button(/Done$/));
    if (await button("Show channel map").isVisible()) await activate(button("Show channel map"));
    await expect(map).toBeVisible();
    assert.deepEqual(await states(map.locator(":scope > [data-state]")), expected);

    const missing = cards.nth(2).getByRole("button");
    await activate(missing);
    const sheet = page.getByRole("dialog", { name: "French to Spanish", exact: true });
    await expect(sheet).toBeVisible();
    await expect(sheet.locator("dd")).toHaveText(["#announcements", "Unresolved"]);
    await expect(sheet).toContainText("no other channel takes its place");
    await expect(sheet.getByRole("radio")).toHaveCount(0);
    await expect(sheet.locator("[data-format]")).toHaveCount(0);
    const close = sheet.getByRole("button", { name: "Close route" });
    await expect(close).toBeFocused();
    if (width < 1024) await close.tap();
    else {
      await page.keyboard.press("Escape");
      await expect(missing).toBeFocused();
    }
    await expect(sheet).toBeHidden();
    await activate(cards.nth(1).getByRole("button"));
    const recorded = panel.getByRole("dialog", { name: "French to German" });
    await expect(recorded).toContainText("Already copied");
    await expect(recorded.getByRole("radio")).toHaveCount(0);
    await expect(recorded.locator("[data-format]")).toHaveCount(0);
    await activate(recorded.getByRole("button", { name: "Close route" }));
    if (await button(/Change$/).isVisible()) await activate(button(/Change$/));
    for (const [index, reason] of [["2", "Loop prevented"], ["3", "Message access required"]]) {
      await select("Example").selectOption(index);
      await expect(panel.getByText(reason, { exact: true })).toBeVisible();
      await expect(cards).toHaveCount(0);
      await expect(map).toHaveCount(0);
    }
    await activate(button("Reset example"));
    await expect(choices.nth(0)).toHaveValue("0");
    await expect(choices.nth(1)).toHaveValue("0");
    // Leave the client in a distinctive state for the in-app guild switch.
    await select("Source channel").selectOption("2");
    await activate(cards.first().getByRole("button"));
    const unsupported = panel.getByRole("dialog", { name: "German to English" });
    await expect(unsupported).toContainText("Direction not listed");
    await expect(unsupported.getByRole("radio")).toHaveCount(0);
    await expect(unsupported.locator("[data-format]")).toHaveCount(0);
    await activate(unsupported.getByRole("button", { name: "Close route" }));
    await select("Example").selectOption("1");
    assert.deepEqual(await states(cards), ["recorded", "candidate", "missing"]);
    await expect(main.locator(".permission-levels dd")).toHaveText(["Publish", "View"]);
    assert.equal(page.url(), before);
  }
  return { fresh, exercise };
}

module.exports = { meshPreview };
