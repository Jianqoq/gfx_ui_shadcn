import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";

async function captureFormReset(form) {
  const read = phase => form.evaluate((form, phase) => ({
    phase, valid: form.checkValidity(), entries: [...new FormData(form)],
    selected: form.querySelector('[role="radio"][aria-checked="true"]')?.getAttribute("aria-label") ?? null,
    changes: JSON.parse(form.dataset.changes),
  }), phase);
  const states = [await read("initial")];
  await form.getByRole("radio", { name: "Form A" }).click();
  states.push(await read("selected"));
  await form.evaluate(form => form.reset());
  states.push(await read("reset"));
  await form.getByRole("radio", { name: "Form A" }).click();
  states.push(await read("reactivated"));
  await form.evaluate(form => form.reset());
  await form.getByRole("radio", { name: "Form B" }).click();
  states.push(await read("selected-default"));
  return states;
}

export async function captureRadioGroups(page, artifacts) {
  for (const style of ["nova", "vega"]) {
    await page.setViewportSize({ width: 1120, height: 1000 });
    await page.goto(`http://127.0.0.1:4185/?scene=radio-groups&style=${style}`, { waitUntil: "networkidle" });
    await page.evaluate(() => document.fonts.ready);
    await page.mouse.move(1110, 990);
    await page.screenshot({ path: path.join(artifacts, `browser-radio-groups-${style}.png`), animations: "disabled" });
    const nodes = await page.locator('[data-testid^="light-"], [data-testid^="dark-"]').evaluateAll(nodes => nodes.map(n => {
      const b = n.getBoundingClientRect(), c = getComputedStyle(n), after = getComputedStyle(n, "::after");
      return { id: n.dataset.testid, x: b.x, y: b.y, width: b.width, height: b.height,
        role: n.getAttribute("role"), checked: n.getAttribute("aria-checked"), tabIndex: n.tabIndex,
        opacity: c.opacity, background: c.backgroundColor, border: c.borderColor, radius: c.borderRadius,
        gap: c.gap, shadow: c.boxShadow, direction: c.direction, text: n.textContent,
        hit: { left: after.left, right: after.right, top: after.top, bottom: after.bottom, width: after.width, height: after.height } };
    }));
    assert.equal(await page.getByTestId("light-direction").textContent(), "rtl");
    assert.equal(await page.getByTestId("light-nested-direction").textContent(), "ltr");
    await page.getByTestId("light-readonly-b").focus();
    await page.keyboard.press("Tab");
    const disabledFocus = await page.evaluate(() => ({ id: document.activeElement?.getAttribute("data-testid"),
      visible: document.activeElement?.matches(":focus-visible") }));
    assert.deepEqual(disabledFocus, { id: "light-disabled-b", visible: true });
    const state = async kind => JSON.parse(await page.getByTestId(`test-${kind}-state`).textContent());
    const checked = async (kind, option) => page.getByTestId(`test-${kind}-${option}`).getAttribute("aria-checked");
    const focused = async (kind, option) => page.getByTestId(`test-${kind}-${option}`).evaluate(n => n === document.activeElement);
    await page.getByTestId("test-normal-b").focus();
    const steps = [];
    for (const [key, option] of [["ArrowRight", "c"], ["ArrowDown", "a"], ["ArrowLeft", "c"], ["ArrowUp", "b"], ["Home", "b"], ["End", "b"]]) {
      await page.keyboard.press(key);
      assert.equal(await focused("normal", option), true, key);
      assert.equal(await checked("normal", option), "true", key);
      steps.push({ key, state: await state("normal"), focus: option });
    }
    await page.getByTestId("test-normal-a").focus();
    await page.keyboard.press("Enter");
    assert.equal((await state("normal")).value, "b");
    await page.keyboard.press("Space");
    assert.equal((await state("normal")).value, "a");
    const count = (await state("normal")).values.length;
    await page.keyboard.press("Space");
    assert.equal((await state("normal")).values.length, count);
    await page.getByTestId("test-readonly-b").focus();
    await page.keyboard.press("ArrowRight");
    assert.equal(await focused("readonly", "c"), true);
    await page.keyboard.press("Space");
    assert.equal((await state("readonly")).value, "b");
    for (const kind of ["controlled", "veto", "reentrant"]) {
      await page.getByTestId(`test-${kind}-a`).click();
      assert.equal((await state(kind)).value, kind === "reentrant" ? "c" : "b");
      assert.deepEqual((await state(kind)).values, ["a"]);
    }
    await page.getByTestId("test-rtl-b").focus();
    await page.keyboard.press("ArrowRight");
    assert.equal(await focused("rtl", "a"), true);
    assert.equal((await state("rtl")).value, "a");

    await page.getByTestId("test-hidden-b").focus();
    await page.keyboard.press("ArrowRight");
    assert.equal(await focused("hidden", "a"), true);
    assert.equal((await state("hidden")).value, "a");
    const normal = nodes.find(n => n.id === "light-normal-a");
    assert.deepEqual(normal.hit, { left: "-12px", right: "-12px", top: "-8px", bottom: "-8px", width: "38px", height: "30px" });
    const formHost = page.getByTestId("form");
    const form = await formHost.evaluate(n => ({ valid: n.checkValidity(), data: [...new FormData(n)] }));
    assert.equal(form.valid, true);
    assert.deepEqual(form.data, [["choice", "b"]]);
    const formReset = await captureFormReset(formHost);
    const formResetEmpty = await captureFormReset(page.getByTestId("empty-form"));
    await fs.writeFile(path.join(artifacts, `browser-radio-groups-${style}.json`),
      JSON.stringify({ nodes, steps, form, formReset, formResetEmpty, disabledFocus }, null, 2) + "\n");
  }
}
if (process.argv[1] === import.meta.filename) {
  await import("./generate.mjs");
  const { createServer } = await import("vite");
  const { chromium } = await import("playwright-core");
  const artifacts = path.resolve(import.meta.dirname, "../artifacts");
  await fs.mkdir(artifacts, { recursive: true });
  const server = await createServer({ root: import.meta.dirname, configFile: path.join(import.meta.dirname, "vite.config.mjs"),
    optimizeDeps: { entries: ["index.html"] } });
  let browser;
  try {
    await server.listen();
    browser = await chromium.launch({ executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe", headless: true });
    const page = await browser.newPage({ deviceScaleFactor: 1 });
    const errors = []; page.on("pageerror", e => errors.push(e.message));
    if (process.argv[2] === "--targets") {
      const { captureRadioTargets } = await import("./radio-targets.mjs");
      await captureRadioTargets(page, artifacts, process.argv[3]);
    } else {
      await captureRadioGroups(page, artifacts);
      console.log("Official RadioGroup values, navigation, readonly, controlled and veto behavior verified");
    }
    assert.deepEqual(errors, []);
  } finally { await browser?.close(); await server.close(); }
}
