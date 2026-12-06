import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = import.meta.dirname;
const cases = JSON.parse(await fs.readFile(path.join(root, "../tests/fixtures/collapsible-cases.json")));
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(root, "../artifacts/.vite-collapsible-attributes"),
  server: { port: 4263 },
});

async function capture(page, id) {
  return page.evaluate((id) => {
    function part(suffix) {
      const element = document.querySelector(`[data-testid="${id}${suffix}"]`);
      if (!element) return null;
      return Object.fromEntries(
        ["data-slot", "data-open", "data-closed", "data-panel-open", "data-disabled", "aria-disabled", "hidden"]
          .filter((key) => element.hasAttribute(key))
          .map((key) => [key, element.getAttribute(key)]),
      );
    }
    return { root: part(""), trigger: part("-trigger"), panel: part("-panel") };
  }, id);
}

function expected(cfg, open) {
  const state = { [open ? "data-open" : "data-closed"]: "" };
  const disabled = cfg.disabled ? { "data-disabled": "" } : {};
  const aria = { "aria-disabled": String(cfg.triggerDisabled ?? !!cfg.disabled) };
  const hidden = open ? {} : { hidden: cfg.found ? "until-found" : "" };
  return {
    root: { "data-slot": "collapsible", ...state, ...disabled },
    trigger: { "data-slot": "collapsible-trigger", ...(open ? { "data-panel-open": "" } : {}), ...disabled, ...aria },
    panel: open || cfg.keep || cfg.found ? { "data-slot": "collapsible-content", ...state, ...disabled, ...hidden } : null,
  };
}

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  });
  const page = await browser.newPage({ viewport: { width: 920, height: 900 } });
  const errors = [];
  const report = [];
  page.on("pageerror", (error) => errors.push(error.message));
  for (const style of ["nova", "vega"]) {
    await page.goto(`http://127.0.0.1:4263/?scene=collapsibles&style=${style}`, { waitUntil: "networkidle" });
    for (const mode of ["light", "dark"]) {
      const id = (name) => `${mode}-${name}`;
      const locator = (name) => page.getByTestId(id(name));
      async function check(name, step, open) {
        const cfg = cases.find((cfg) => cfg.id === name);
        const actual = await capture(page, id(name));
        assert.deepEqual(actual, expected(cfg, open), `${style}/${mode}/${name}/${step}`);
        report.push({ style, mode, name, step, ...actual });
      }
      for (const cfg of cases) await check(cfg.id, "initial", !!cfg.open);
      for (const name of ["default", "retained", "override"]) {
        await locator(`${name}-trigger`).click();
        await locator(`${name}-panel`).waitFor({ state: "visible" });
        await check(name, "opened", true);
        await locator(`${name}-trigger`).click();
        await locator(`${name}-panel`).waitFor({ state: name === "retained" ? "hidden" : "detached" });
        await check(name, "closed", false);
      }
      await locator("found-find").click();
      await locator("found-body").waitFor({ state: "visible" });
      await check("found", "revealed", true);
      for (const name of ["controlled", "veto"]) {
        await locator(`${name}-trigger`).click();
        await check(name, "unchanged", false);
      }
    }
  }
  assert.deepEqual(errors, []);
  const profile = (style, mode) => report.filter((row) => row.style === style && row.mode === mode)
    .map(({ name, step, root, trigger, panel }) => ({ name, step, root, trigger, panel }));
  const fixture = profile("nova", "light");
  for (const style of ["nova", "vega"]) {
    for (const mode of ["light", "dark"]) assert.deepEqual(profile(style, mode), fixture);
  }
  const output = "[\n" + fixture.map((row) => `  ${JSON.stringify(row)}`).join(",\n") + "\n]\n";
  await fs.writeFile(path.join(root, "../artifacts/browser-collapsible-attributes.json"), output);
  console.log(`${report.length} official Collapsible states verified`);
} finally {
  await browser?.close();
  await server.close();
}
