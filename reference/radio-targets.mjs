import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import { promisify } from "node:util";

const root = path.resolve(import.meta.dirname, "..");
const stepsPath = "tests/fixtures/radio-targets.json";
const run = promisify(execFile);
const digest = async file => createHash("sha256").update(await fs.readFile(path.resolve(root, file))).digest("hex");

async function sample(page, directory, { items, steps }) {
  await page.getByRole("radio", { name: "small", exact: true }).waitFor();
  const ids = items.map(item => item.id);
  const boxes = await Promise.all(ids.map(id => page.getByTestId(id).boundingBox()));
  const bounds = boxes.map(({ x, y, width, height }) => [x, y, width, height]);
  const cursors = await page.getByRole("radio").evaluateAll(nodes => nodes.map(node =>
    getComputedStyle(node, "::after").cursor));
  assert.equal(cursors[ids.indexOf("button")], "not-allowed");
  assert.notEqual(cursors[ids.indexOf("disabled")], "not-allowed");
  const states = [];
  for (const [name, target, dx, dy] of steps) {
    if (target) {
      const box = boxes[ids.indexOf(target)];
      await page.mouse.click(box.x + dx, box.y + dy);
    }
    const state = await page.evaluate(ids => {
      const byId = id => document.querySelector('[data-testid="' + id + '"]');
      return {
        checked: ids.filter(id => byId(id).getAttribute("aria-checked") === "true"),
        focus: ids.find(id => document.activeElement === byId(id)) ?? null,
        changes: JSON.parse(byId("changes").textContent),
      };
    }, ids);
    states.push({ name, ...state });
    if (["initial", "large-right-in", "wide-right-in"].includes(name)) {
      await page.screenshot({ path: path.join(directory, "browser-" + name + ".png"),
        clip: { x: 0, y: 0, width: 160, height: 260 } });
    }
  }
  assert.deepEqual(states.find(s => s.name === "overlap-later").checked, ["small"]);
  assert.deepEqual(states.find(s => s.name === "overlap-earlier").checked, ["large"]);
  return { bounds, states, cursors };
}

async function compareInk(page, directory, name) {
  // Compare the selected shape and its center dot. A rasterizer may cover an edge
  // differently, but a one-pixel neighborhood must contain the matching ink.
  const paths = ["browser", "native"].map(source => path.join(directory, source + "-" + name + ".png"));
  const pngs = await Promise.all(paths.map(file => fs.readFile(file, "base64")));
  const mismatches = await page.evaluate(async images => {
    const [browser, native] = await Promise.all(images.map(async png => {
      const image = new Image();
      image.src = "data:image/png;base64," + png;
      await image.decode();
      const { width, height } = image;
      const canvas = document.createElement("canvas");
      canvas.width = width;
      canvas.height = height;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(image, 0, 0);
      const rgba = ctx.getImageData(0, 0, width, height).data;
      return { width, height, dark: (x, y) => rgba[(y * width + x) * 4] < 128 };
    }));
    const { width, height } = browser;
    if (native.width !== width || native.height !== height) throw Error("Radio captures differ in size");
    let errors = 0;
    for (let y = 1; y < height - 1; y++) for (let x = 1; x < width - 1; x++) {
      if (browser.dark(x, y) === native.dark(x, y)) continue;
      for (const image of [browser, native]) {
        if (image.dark(x, y) === image.dark(x - 1, y) && image.dark(x, y) === image.dark(x + 1, y)
          && image.dark(x, y) === image.dark(x, y - 1) && image.dark(x, y) === image.dark(x, y + 1)) errors++;
      }
    }
    return errors;
  }, pngs);
  assert.equal(mismatches, 0, directory + "/" + name + " silhouette");
  return { browser: await digest(paths[0]), native: await digest(paths[1]), mismatches };
}

export async function captureRadioTargets(page, artifacts, binary) {
  const output = path.join(artifacts, "radio-targets");
  const exe = path.resolve(binary);
  const fixture = JSON.parse(await fs.readFile(path.join(root, stepsPath), "utf8"));
  const inputs = [stepsPath, "upstream/base/radio-group.tsx", "upstream/styles/nova.css",
    "upstream/styles/vega.css", "reference/package-lock.json", "reference/radio-groups.tsx",
    "reference/capture-radio-groups.mjs", "reference/radio-targets.mjs",
    "src/checkable/hit_area.rs", "src/radio_group/item.rs", "src/radio_group/member.rs",
    "src/radio_group/source.rs", "examples/radio_targets.rs", "Cargo.lock"];
  const sources = Object.fromEntries(await Promise.all(inputs.map(async file => [file, await digest(file)])));
  const nativeSha256 = await digest(exe);
  const profiles = {}, differences = [];
  await page.setViewportSize({ width: 320, height: 260 });
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const profile = style + "-" + mode;
    const directory = path.join(output, profile);
    await fs.mkdir(directory, { recursive: true });
    await page.goto("http://127.0.0.1:4185/?scene=radio-groups&style=" + style + "&targets=" + mode,
      { waitUntil: "networkidle" });
    const browser = await sample(page, directory, fixture);
    await fs.writeFile(path.join(directory, "browser.json"), JSON.stringify(browser, null, 2) + "\n");
    await run(exe, [], { cwd: root, timeout: 45000, windowsHide: true, env: { ...process.env,
      SHADCN_STYLE: style, SHADCN_MODE: mode, SHADCN_RADIO_TARGETS: directory } });
    const nativeFile = path.join(directory, "native.json");
    const native = JSON.parse(await fs.readFile(nativeFile, "utf8"));
    assert.deepEqual(native.bounds, browser.bounds);
    assert.equal(native.states.length, browser.states.length);
    for (const [i, state] of browser.states.entries()) {
      const result = native.states[i];
      assert.equal(result.name, state.name);
      for (const key of ["focus", "checked", "changes"]) {
        if (JSON.stringify(result[key]) !== JSON.stringify(state[key])) {
          differences.push({ profile, step: state.name, key, browser: state[key], native: result[key] });
        }
      }
    }
    const images = {};
    for (const name of ["initial", "large-right-in", "wide-right-in"]) {
      images[name] = await compareInk(page, directory, name);
    }
    profiles[profile] = { bounds: native.bounds, states: native.states.length, images,
      browserSha256: await digest(path.join(directory, "browser.json")), nativeSha256: await digest(nativeFile) };
  }
  assert.equal(await digest(exe), nativeSha256);
  const { commit: upstream } = JSON.parse(await fs.readFile(path.join(root, "upstream/manifest.json"), "utf8"));
  const report = { upstream, chromium: page.context().browser().version(), nativeSha256,
    sources, profiles, steps: fixture.steps.map(step => step[0]), differences };
  await fs.writeFile(path.join(output, "summary.json"), JSON.stringify(report, null, 2) + "\n");
  if (differences.length) console.error(JSON.stringify(differences.slice(0, 6)));
  assert.equal(differences.length, 0);
  console.log("Radio targets matched in " + (fixture.steps.length * Object.keys(profiles).length) + " states");
}
