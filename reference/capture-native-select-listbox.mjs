// Drive Chrome's inline select through the pinned React components, including form/event reads.
import { createHash } from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import { chromium } from "playwright-core";
import { createServer } from "vite";

const root = import.meta.dirname;
const read = file => fs.readFile(path.join(root, file));
const hash = async file => createHash("sha256").update(await read(file)).digest("hex");
const cases = JSON.parse(await read("../tests/fixtures/native-select-cases.json"));
const traces = [
  ["select-all", "multiple", "Control+a Control+a Shift+ArrowUp Shift+Home Shift+End ArrowUp"],
  ["modifiers", "multiple", "Control+Shift+a Control+Alt+a Control+a Control+Space Space"],
  ["retained", "multiple", "Enter Space Shift+Space Control+Space Space Control+Space"],
  ["cursor", "multiple", "Control+ArrowDown Enter Space Space Control+Space ArrowUp Space"],
  ["range", "multiple", "Shift+ArrowDown Shift+End Shift+Home Shift+ArrowDown Shift+ArrowUp"],
  ["move-range", "multiple", "Control+ArrowDown Shift+ArrowDown Shift+Home Space"],
  ["toggle-range", "multiple", "Control+ArrowDown Space Shift+Home Shift+End"],
  ["empty", "multiple-required", "Space Enter Control+Space Control+ArrowDown Space Space"],
  ["empty-range", "multiple-required", "Shift+End Shift+Home Shift+ArrowDown Shift+ArrowUp"],
  ["empty-all", "multiple-required", "Control+a Shift+ArrowUp Shift+Home Shift+ArrowDown"],
  ["duplicates", "multiple-duplicates", "Control+a Control+a Control+ArrowUp Space Space"],
  ["group", "long-group-multiple", "Control+End Space Space Control+Home Space Control+a"],
  ["disabled", "multiple-disabled", "Control+a Control+a Control+Space Control+Space"],
  ["disabled-start", "multiple-disabled", "Control+Space Control+Space Control+ArrowDown Space"],
  ["hidden", "multiple-required", "Control+a Control+a ArrowUp", { hidden: [1] }],
  ["hidden-selection", "multiple", "Control+a Control+Space ArrowUp", { hidden: [2] }],
  ["unavailable", "multiple-required", "Control+a Control+Space Space", { disabled: [0, 1, 2] }],
  ["mixed", "multiple-required", "Control+a Shift+ArrowUp Shift+Home", { disabled: [1] }],
];

const server = await createServer({ root, configFile: path.join(root, "vite.config.mjs") });
let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  });
  const page = await browser.newPage({ viewport: { width: 760, height: 540 }, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  const reports = [];
  for (const [name, id, keys, attrs = {}] of traces) {
    const spec = structuredClone(cases.find(s => s.name === id));
    if (!spec?.multiple) throw Error("Invalid listbox case " + id);
    await page.goto("http://127.0.0.1:4185/?scene=native-selects&style=nova&mode=light&case=" + id);
    const select = page.getByTestId("select");
    await select.waitFor();
    await page.evaluate(() => document.fonts.ready);
    for (const [attr, indices] of Object.entries(attrs)) {
      for (const i of indices) {
        spec.nodes[i][attr] = true;
        await select.evaluate((s, [i, attr]) => { s.options[i][attr] = true }, [i, attr]);
      }
    }
    const phases = [];
    let count = 0;
    for (const op of ["Tab", ...keys.split(" ")]) {
      await page.keyboard.press(op);
      const state = await select.evaluate((s, count) => ({
        index: s.selectedIndex, values: Array.from(s.selectedOptions, o => o.value),
        entries: Array.from(new FormData(s.form)), valueMissing: s.validity.valueMissing,
        focused: document.activeElement === s, open: s.matches(":open"),
        events: JSON.parse(document.querySelector("output").textContent).slice(count),
      }), count);
      if (!state.focused || errors.length) throw Error(JSON.stringify({ name, op, errors }));
      count += state.events.length;
      phases.push({ op, state });
    }
    await page.evaluate(async () => Promise.all(document.getAnimations().map(a => a.finished)));
    await page.screenshot({ path: path.join(root, "../artifacts/browser-native-listbox-" + name + ".png") });
    reports.push({ name, spec, phases });
  }
  const header = {
    browser: browser.version(),
    source_sha256: await hash("../upstream/base/native-select.tsx"),
    host_sha256: await hash("native-selects.tsx"),
    case_sha256: await hash("../tests/fixtures/native-select-cases.json"),
    capture_sha256: await hash("capture-native-select-listbox.mjs"),
  };
  const output = JSON.stringify({ ...header, reports }, null, 2);
  await fs.writeFile(path.join(root, "../tests/fixtures/native-select-listbox-browser.json"), output + "\n");
  console.log(reports.length, "listbox cases,", reports.reduce((n, r) => n + r.phases.length, 0), "states");
} finally {
  await browser?.close();
  await server.close();
}
