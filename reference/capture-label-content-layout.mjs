import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import {createServer} from "vite";
import {chromium} from "playwright-core";
import "./generate.mjs";

const root = import.meta.dirname;
const repo = path.dirname(root);
const artifacts = path.join(repo, "artifacts");
const casesSource = "tests/fixtures/label-content-layout-cases.json";
const cases = JSON.parse(await fs.readFile(path.join(repo, casesSource), "utf8"));
const server = await createServer({
  root, configFile:path.join(root, "vite.config.mjs"),
  cacheDir:path.join(artifacts, ".vite-label-content-layout"),
  optimizeDeps:{entries:["label-content-layout.html"]},
  server:{port:4383, strictPort:true},
});
let browser;
try {
  await server.listen();
  browser = await chromium.launch({executablePath:process.env.CHROME_PATH ??
    "C:/Program Files/Google/Chrome/Application/chrome.exe", headless:true});
  const errors = [], reports = [];
  for (const scale of [1, 1.25, 1.5, 2]) {
    const page = await browser.newPage({viewport:{width:380,height:370}, deviceScaleFactor:scale});
    page.on("pageerror", error => errors.push(error.message));
    for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
      await page.goto("http://127.0.0.1:4383/label-content-layout.html?" + new URLSearchParams({style,mode}));
      await page.getByTestId("empty-label").waitFor();
      await page.evaluate(() => document.fonts.ready);
      const name = "browser-label-content-layout-" + style + "-" + mode;
      const frame = await page.screenshot({path:path.join(artifacts, name + "-" + scale + ".png")});
      if (scale !== 1) continue;
      await fs.writeFile(path.join(artifacts, name + ".png"), frame);
      const nodes = [];
      for (const {id} of cases) {
        assert.equal(await page.getByTestId(id + "-label").evaluate(label => label.contains(label.control)), true, id);
        for (const part of ["label","control"]) {
          const key = id + "-" + part;
          const box = await page.getByTestId(key).boundingBox();
          assert.ok(box, key);
          nodes.push({id:key,...box});
        }
      }
      reports.push({style,mode,nodes});
    }
    await page.close();
  }
  assert.deepEqual(errors,[]);
  const files = [casesSource, "reference/label-content-layout.tsx", "upstream/base/label.tsx",
    "upstream/base/checkbox.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css"];
  const sources = Object.fromEntries(await Promise.all(files.map(async file =>
    [file,createHash("sha256").update(await fs.readFile(path.join(repo,file))).digest("hex")])));
  const {commit} = JSON.parse(await fs.readFile(path.join(repo,"upstream/manifest.json"),"utf8"));
  await fs.writeFile(path.join(repo,"tests/fixtures/label-content-layout-browser.json"),
    JSON.stringify({commit,chromium:browser.version(),sources,reports},null,2)+"\n");
  console.log(reports.length * cases.length * 2 + " actual Label and Checkbox boxes captured");
} finally {
  await browser?.close();
  await server.close();
}
