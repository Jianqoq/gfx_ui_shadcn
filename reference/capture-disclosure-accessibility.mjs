import assert from "node:assert/strict";
import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs/promises";
import path from "node:path";
import { promisify } from "node:util";
import { chromium } from "playwright-core";
import { createServer } from "vite";
import "./generate.mjs";

const root = import.meta.dirname;
const repo = path.resolve(root, "..");
const artifacts = path.join(repo, "artifacts");
const url = "http://127.0.0.1:4276";
const run = promisify(execFile);
const server = await createServer({
  root, configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-disclosure-accessibility"),
  server: { port: 4276, strictPort: true },
});
const expandAndCollapse = [["Expand", true], ["Collapse", false]];
const groups = [
  {
    page: "/label-pressables.html?style=nova&mode=light",
    cases: ["collapsible", "accordion"].map(id => ({
      id, name: "Label for " + id, selector: "#" + id, steps: expandAndCollapse,
    })),
  },
  {
    page: "/?scene=collapsibles&style=nova",
    exclude: "section.dark",
    cases: [
      ["default", "Default disclosure", false, expandAndCollapse],
      ["initial", "Initially open", true, [["Collapse", false], ["Expand", true]]],
      ["retained", "Keep mounted", false, expandAndCollapse],
      ["override", "Enabled override", false, expandAndCollapse],
      ["controlled", "Controlled proposal", false, [["Expand", false]]],
      ["veto", "Canceled proposal", false, [["Expand", false]]],
      ["disabled", "Disabled disclosure", false, [["Expand", false]], true],
    ].map(([id, name, open, steps, disabled = false]) => ({
      id: "light-" + id + "-trigger", selector: "[data-testid=light-" + id + "-trigger]",
      name, open, steps, disabled,
    })),
  },
];

async function uia(pid, by, target, action = "Inspect", open = false) {
  const { stdout } = await run("powershell.exe", [
    "-NoProfile", "-NonInteractive", "-File", path.join(repo, "tools/disclosure_uia.ps1"),
    "-TargetProcessId", String(pid), "-By", by, "-Target", target, "-Action", action,
    ...(action === "Inspect" ? [] : ["-Expected", open ? "Expanded" : "Collapsed"]),
  ], { timeout: 16000, windowsHide: true });
  return JSON.parse(stdout);
}

async function ax(cdp, selector) {
  const { root: document } = await cdp.send("DOM.getDocument");
  const { nodeId } = await cdp.send("DOM.querySelector", { nodeId: document.nodeId, selector });
  const { nodes: [node] } = await cdp.send("Accessibility.getPartialAXTree", { nodeId, fetchRelatives: false });
  const properties = Object.fromEntries(node.properties.map(({ name, value }) => [name, value]));
  return {
    name: node.name.value,
    role: node.role.value,
    expanded: properties.expanded.value,
    disabled: properties.disabled?.value ?? false,
    controls: properties.controls?.relatedNodes.length ?? 0,
  };
}

function checkTree(node, test, open) {
  assert.deepEqual(node, {
    name: test.name, role: "button", expanded: open,
    disabled: !!test.disabled, controls: open ? 1 : 0,
  }, test.id);
}

async function browserReports(browser, pid) {
  const page = await browser.newPage({ viewport: { width: 920, height: 900 } });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Accessibility.enable");
  const reports = [];
  for (const group of groups) {
    await page.goto(url + group.page, { waitUntil: "networkidle" });
    if (group.exclude) {
      await page.addStyleTag({ content: group.exclude + "{display:none!important}" });
      await page.locator(group.exclude).waitFor({ state: "hidden" });
    }
    await page.bringToFront();
    for (const test of group.cases) {
      await page.locator(test.selector).waitFor();
      const initial = await ax(cdp, test.selector);
      checkTree(initial, test, !!test.open);
      const platform = await uia(pid, "Name", test.name);
      const steps = [];
      for (const [operation, open] of test.steps) {
        const result = await uia(pid, "Name", test.name, operation, open);
        const tree = await ax(cdp, test.selector);
        steps.push({ operation, tree, result });
      }
      reports.push({ id: test.id, initial, platform, steps });
    }
  }
  assert.deepEqual(errors, []);
  return reports;
}

function checkUia(node, tree) {
  assert.equal(node.name, tree.name);
  assert.equal(node.enabled, !tree.disabled);
  assert.equal(node.focusable, true);
  assert.equal(node.state, tree.expanded ? "Expanded" : "Collapsed");
}

async function nativeReports(executables, reference) {
  const reports = [];
  for (const [index, group] of groups.entries()) {
    const env = { ...process.env, SHADCN_STYLE: "nova", SHADCN_MODE: "light" };
    delete env.SHADCN_CAPTURE;
    delete env.SHADCN_CASE;
    const child = spawn(path.resolve(executables[index]), { cwd: repo, env, stdio: "ignore" });
    await once(child, "spawn");
    const exited = once(child, "exit");
    try {
      for (const test of group.cases) {
        const expected = reference.find(entry => entry.id === test.id);
        const initial = (await uia(child.pid, "Id", test.id)).after;
        checkUia(initial, expected.initial);
        const steps = [];
        for (const [index, [operation, open]] of test.steps.entries()) {
          const result = await uia(child.pid, "Id", test.id, operation, open);
          assert.equal(result.error, test.disabled ? "System.Windows.Automation.ElementNotEnabledException" : null, test.id);
          checkUia(result.before, index ? expected.steps[index - 1].tree : expected.initial);
          checkUia(result.after, expected.steps[index].tree);
          assert.equal(result.after.identity, initial.identity, test.id + " trigger identity");
          steps.push({ operation, ...result });
        }
        reports.push({ id: test.id, initial, steps });
      }
    } finally {
      child.kill();
      await exited;
    }
  }
  return reports;
}

let browser;
try {
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: false,
    args: ["--force-renderer-accessibility=complete", "--enable-features=UiaProvider"],
  });
  const session = await browser.newBrowserCDPSession();
  const { processInfo } = await session.send("SystemInfo.getProcessInfo");
  const reference = await browserReports(browser, processInfo.find(({ type }) => type === "browser").id);
  const receipt = { browser: browser.version(), reference };
  await fs.mkdir(artifacts, { recursive: true });
  await fs.writeFile(path.join(artifacts, "disclosure-browser-uia.json"), JSON.stringify(receipt, null, 2) + "\n");
  console.log(`${reference.length} browser disclosures captured`);
  for (const group of groups) for (const test of group.cases) {
    const report = reference.find(entry => entry.id === test.id);
    checkUia(report.platform.after, report.initial);
    test.steps.forEach(([, open], index) => {
      const { result, tree } = report.steps[index];
      checkTree(tree, test, open);
      checkUia(result.after, tree);
      assert.equal(Boolean(result.error), !!test.disabled, test.id + " action availability");
    });
  }
  if (process.argv.length > 2) {
    assert.equal(process.argv.length, 4, "Pass label_pressables and collapsibles executables in that order");
    const native = await nativeReports(process.argv.slice(2), reference);
    await fs.writeFile(path.join(artifacts, "disclosure-native-uia.json"), JSON.stringify({ native }, null, 2) + "\n");
    console.log(`${native.length} native disclosure controls match Chromium`);
  }
} finally {
  await browser?.close();
  await server.close();
}
