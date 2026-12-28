const assert = require("node:assert/strict");
const { previewFlights, switchPreview } = require("./preview-flight.cjs");

const suffix = "/modules/onboarding-welcome-and-goodbye";
const title = "Onboarding, Welcome, and Goodbye";
const name = "Welcome and goodbye preview";
const prompt = "Say hello and share a favorite hobby.";
const privateFields = /\b(?:channelId|roleId|memberId|userId|(?:c|r|wa)-[123])\b|#alerts|#announcements|primary-events|translations-forward|global-fallback/;
const welcomeMarkers = new RegExp([
  privateFields.source, name, "welcome-goodbye", "WelcomePreview", "welcome-preview-title",
  "Example message", "Include a first step", "Welcome aboard!", "Goodbye for now!",
  "glad you[’']re here", "Thanks for being part of our community", "share a favorite hobby",
  "Example role", "No role assigned", "#general", /\b(?:Viewer|roleName|channelName)\b/.source,
].join("|"), "i");
// flight() rejects matches. Require the server wrapper and both display
// props in any order, even if the client component text is absent.
const missingExample = /^(?![\s\S]*"data-example"\s*:\s*"welcome-goodbye")|^(?![\s\S]*"channelName"\s*:\s*"#general")|^(?![\s\S]*"roleName"\s*:\s*"Viewer")/;
const welcomeFlights = () => previewFlights(suffix, welcomeMarkers);

async function checkWelcomePreview(context) {
  const { page, first, second, width, visit, flight, fits } = context;
  const main = page.getByRole("main");
  const preview = main.getByRole("region", { name, exact: true });
  const group = preview.getByRole("group", { name: "Example message", exact: true });
  const welcome = group.getByRole("radio", { name: "Welcome", exact: true });
  const goodbye = group.getByRole("radio", { name: "Goodbye", exact: true });
  const step = group.getByRole("checkbox", { name: "Include a first step", exact: true });
  const status = preview.getByRole("status");
  const badge = main.locator(".module-card .module-status-badge");
  const unavailable = main.getByRole("heading", { name: "Configuration unavailable", exact: true });
  const actions = main.locator("form, button, [role=button], select, textarea, [contenteditable]");
  const touch = width < 1024;
  const path = first + suffix;

  // Direct server responses are independent of viewport. The client switch
  // below checks the actual Creator Hub navigation stream at every size.
  if (!touch) {
    const creator = second + suffix;
    for (const target of ["/server/unknown-guild" + suffix, creator, creator + "?owner=true&admin=true"]) {
      const missing = !target.startsWith(second + "/");
      const response = await visit(target);
      assert.equal(response.status(), missing ? 404 : 200);
      assert.ok(!welcomeMarkers.test(await response.text()));
      await flight(target, missing, welcomeMarkers);
      assert.ok(!welcomeMarkers.test(await page.locator("body").innerHTML()));
      assert.equal(await preview.count(), 0);
      if (missing) assert.equal(await page.locator(".app-shell").count(), 0);
      else {
        await unavailable.waitFor();
        assert.equal(await badge.innerText(), "No status");
        assert.equal(await main.locator("input").count(), 0);
        assert.equal(await actions.count(), 0);
      }
      await fits(target);
    }
  }

  const response = await visit(path);
  assert.equal(response.status(), 200);
  const html = await response.text();
  assert.ok(html.includes('data-example="welcome-goodbye"') && html.includes(name));
  assert.ok(!privateFields.test(html));
  if (!touch) await flight(path, false, new RegExp([missingExample.source, privateFields.source].join("|")));
  const heading = preview.getByRole("heading", { level: 2, name, exact: true });
  assert.equal(await heading.getAttribute("id"), "welcome-preview-title");
  assert.equal(await main.locator('[data-example="welcome-goodbye"] #welcome-preview-title').count(), 1);
  assert.match(await preview.innerText(), /synthetic example[\s\S]*Nothing is saved or sent to Discord\./);
  assert.equal(await status.getAttribute("aria-live"), "polite");
  assert.equal(await status.getAttribute("aria-atomic"), "true");
  for (const control of [welcome, goodbye, step]) {
    assert.ok(await control.isEnabled());
    assert.ok(await control.evaluate(el => {
      const rect = el.labels[0].getBoundingClientRect();
      return rect.width >= 44 && rect.height >= 44;
    }));
  }

  async function state(join, firstStep = false) {
    const text = join ? "Welcome aboard!" : "Goodbye for now!";
    await status.getByRole("heading", { level: 3, name: text, exact: true }).waitFor();
    await status.getByText(prompt, { exact: true }).waitFor({ state: firstStep ? "visible" : "detached" });
    assert.equal(await welcome.isChecked(), join);
    assert.equal(await goodbye.isChecked(), !join);
    assert.equal(await step.count(), Number(join));
    if (join) assert.equal(await step.isChecked(), firstStep);
    const copy = await status.innerText();
    assert.ok(copy.includes("#general"));
    assert.deepEqual(await status.locator("bdi").allTextContents(), join ? ["#general", "Viewer"] : ["#general"]);
    if (join) {
      for (const part of ["Member joins", "We’re glad you’re here.", "Example role", "Viewer", "No role assigned."]) {
        assert.ok(copy.includes(part));
      }
      assert.doesNotMatch(copy, /Member leaves|Goodbye for now|Thanks for being part/);
    } else {
      assert.ok(copy.includes("Member leaves") && copy.includes("Thanks for being part of our community."));
      assert.doesNotMatch(await preview.textContent(), /Member joins|Welcome aboard|glad you’re here|Viewer|Example role|No role assigned|first step|favorite hobby/i);
    }
    assert.equal(await main.locator("input").count(), join ? 3 : 2);
    assert.equal(await actions.count(), 0);
    assert.equal(await preview.locator("a, [role=link]").count(), 0);
    assert.equal(await badge.innerText(), "Disabled");
    assert.ok(await unavailable.isVisible());
    assert.ok(await preview.evaluate(el => el.scrollWidth <= el.clientWidth));
    await fits(path);
  }

  await state(true, true);
  const settle = () => page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  await group.scrollIntoViewIfNeeded();
  await settle();
  const unchanged = await page.evaluateHandle(() => {
    const entries = store => Object.keys(store).sort().map(key => [key, store.getItem(key)]);
    const snapshot = () => JSON.stringify([location.href, entries(localStorage), entries(sessionStorage)]);
    const before = snapshot();
    return () => before === snapshot();
  });
  let requested = false;
  const onRequest = () => { requested = true; };
  const local = async () => assert.ok(!requested && await unchanged.evaluate(check => check()));
  async function choose(join, firstStep) {
    if (touch) await group.getByText(join ? "Welcome" : "Goodbye", { exact: true }).tap();
    else await (join ? goodbye : welcome).press(join ? "ArrowLeft" : "ArrowRight");
    await state(join, firstStep);
    await local();
  }

  page.on("request", onRequest);
  try {
    await choose(false);
    await choose(true, true);
    if (touch) await group.getByText("Include a first step", { exact: true }).tap();
    else {
      await page.keyboard.press("Tab");
      assert.ok(await step.evaluate(el => el.matches(":focus-visible")));
      await page.keyboard.press("Space");
    }
    await state(true, false);
    await local();
    await choose(false);
    await choose(true, false);
    // Leave both settings changed to detect either one leaking on return.
    await choose(false);
    await settle();
    await local();
  } finally {
    page.off("request", onRequest);
    await unchanged.dispose();
  }

  await switchPreview(context, { suffix, forbidden: welcomeMarkers, title, preview });
  await state(true, true);
}

module.exports = { checkWelcomePreview, welcomeFlights, welcomeMarkers };
