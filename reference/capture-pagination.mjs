import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";

async function rangeLayout(page) {
  // Read the platform names, including NBSP. Playwright's text matcher normalizes them.
  const session = await page.context().newCDPSession(page);
  try {
    const { root } = await session.send("DOM.getDocument");
    const viewport = page.viewportSize().width;
    const parts = [];
    for (const mode of ["light", "dark"]) {
      for (const part of ["ranges", "range-1", "range-2", "range-3"]) {
        const id = mode + "-" + part;
        const { nodeId } = await session.send("DOM.querySelector", {
          nodeId: root.nodeId, selector: `[data-testid="${id}"]`,
        });
        const { nodes: [node] } = await session.send("Accessibility.getPartialAXTree", {
          nodeId, fetchRelatives: false,
        });
        const element = page.getByTestId(id);
        const box = await element.boundingBox();
        assert.equal(node.role.value, part === "ranges" ? "navigation" : "button");
        if (part === "ranges") {
          assert.equal(box.width, 240);
          assert.equal(box.x + box.width / 2, viewport * (mode === "light" ? 0.25 : 0.75));
        }
        parts.push({
          viewport, id, ...box, name: node.name.value, role: node.role.value,
          current: await element.getAttribute("aria-current"),
        });
      }
    }
    return parts;
  } finally {
    await session.detach();
  }
}

async function checkBlankDirectionalLabels(page, style) {
  await page.goto(`http://127.0.0.1:4185/?scene=pagination&style=${style}&blank-labels`);
  await page.evaluate(() => document.fonts.ready);
  const compactWidth = style === "nova" ? 34 : 36;
  for (const mode of ["light", "dark"]) {
    const previous = page.getByTestId(`${mode}-custom-previous`);
    const next = page.getByTestId(`${mode}-custom-next`);
    const originals = [await previous.elementHandle(), await next.elementHandle()];
    await previous.focus();
    for (const width of [720, 639, 640, 639]) {
      await page.setViewportSize({ width, height: 440 });
      for (const [index, link, name] of [
        [0, previous, "Go to previous page"], [1, next, "Go to next page"],
      ]) {
        assert.equal(await link.getAttribute("aria-label"), name);
        assert.equal((await link.boundingBox()).width, compactWidth + (width < 640 ? 0 : 6));
        assert.equal(await link.evaluate((node, original) => node === original, originals[index]), true);
      }
      assert.equal(await previous.evaluate(node => node === document.activeElement), true);
    }
    await Promise.all(originals.map(element => element.dispose()));
  }
}

export async function capturePagination(page,artifacts) {
  for(const style of ["nova","vega"]) {
    const suffix=style==="nova"?"":"-vega";
    await page.setViewportSize({width:1040,height:440});
    await page.goto(`http://127.0.0.1:4185/?scene=pagination&style=${style}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
    const metrics=await page.locator('[data-slot^="pagination"]').evaluateAll(nodes=>nodes.map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return {id:n.dataset.testid,slot:n.dataset.slot,tag:n.tagName,role:n.getAttribute("role"),current:n.getAttribute("aria-current"),ariaHidden:n.getAttribute("aria-hidden"),name:n.getAttribute("aria-label"),width:b.width,height:b.height,x:b.x,y:b.y,gap:s.gap,padding:[s.paddingLeft,s.paddingRight],text:n.textContent,background:s.backgroundColor,border:s.borderColor,svg:n.querySelector("svg")?getComputedStyle(n.querySelector("svg")).transform:null}}));
    await fs.writeFile(path.join(artifacts,`browser-pagination-${style}-metrics.json`),JSON.stringify(metrics,null,2)+"\n");
    const ranges = await rangeLayout(page);
    const link=page.getByTestId("light-pages-2");assert.equal(await link.getAttribute("aria-current"),"page");assert.equal(await link.evaluate(n=>n.tagName),"A");assert.equal(await page.getByTestId("light-pages-ellipsis").getAttribute("aria-hidden"),"true");
    await page.mouse.move(1020,420);await page.screenshot({path:path.join(artifacts,`browser-pagination${suffix}.png`),animations:"disabled"});
    await link.focus();await page.keyboard.press("Space");const space=await page.getByTestId("light-status").textContent();
    await page.keyboard.press("Enter");const enter=await page.getByTestId("light-status").textContent();assert.equal(space,"Page 2 / 0 activations");assert.equal(enter,"Page 2 / 1 activations");
    await page.getByTestId("light-pages-3").click();assert.equal(await page.getByTestId("light-pages-3").getAttribute("aria-current"),"page");assert.equal(await link.getAttribute("aria-current"),null);
    await page.keyboard.press("Tab");assert.equal(await page.getByTestId("light-pages-next").evaluate(n=>n===document.activeElement),true);
    await page.keyboard.press("Shift+Tab");assert.equal(await page.getByTestId("light-pages-3").evaluate(n=>n===document.activeElement),true);
    await fs.writeFile(path.join(artifacts,`browser-pagination-${style}-interaction.json`),JSON.stringify({space,enter},null,2)+"\n");
    await page.setViewportSize({width:600,height:440});await page.mouse.move(590,430);await page.screenshot({path:path.join(artifacts,`browser-pagination-narrow${suffix}.png`),animations:"disabled"});
    assert.equal(await page.getByTestId("light-pages-previous").locator("span").evaluate(n=>getComputedStyle(n).display),"none");
    ranges.push(...await rangeLayout(page));
    await page.setViewportSize({width:640,height:440});assert.equal(await page.getByTestId("light-pages-previous").locator("span").evaluate(n=>getComputedStyle(n).display),"block");
    ranges.push(...await rangeLayout(page));
    await fs.writeFile(path.join(artifacts, `browser-pagination-${style}-ranges.json`), JSON.stringify(ranges, null, 2) + "\n");

    const insideFieldset=page.getByTestId("light-pages-3");
    await insideFieldset.evaluate(node=>{
      const nav=node.closest("nav");
      const fieldset=document.createElement("fieldset");
      fieldset.disabled=true;
      nav.before(fieldset);
      fieldset.append(nav);
      node.id="within-disabled-fieldset";
      const label=document.createElement("label");
      label.htmlFor=node.id;
      label.textContent="Outside label";
      fieldset.before(label);
    });
    await page.getByText("Outside label",{exact:true}).click();
    assert.equal(await page.getByTestId("light-status").textContent(),"Page 3 / 2 activations");
    await insideFieldset.focus();
    await page.keyboard.press("Enter");
    assert.equal(await page.getByTestId("light-status").textContent(),"Page 3 / 3 activations");
    await insideFieldset.evaluate(node=>node.removeAttribute("href"));
    await page.keyboard.press("Space");
    await page.keyboard.press("Enter");
    assert.equal(await page.getByTestId("light-status").textContent(),"Page 3 / 3 activations");
    await insideFieldset.click();
    assert.equal(await page.getByTestId("light-status").textContent(),"Page 3 / 4 activations");

    const custom=page.getByRole("navigation",{name:"Custom labels",exact:true}).first();
    const previous=custom.getByRole("button",{name:"Go to previous page",exact:true});
    await previous.focus();
    await page.keyboard.press("Space");
    assert.equal(new URL(page.url()).hash,"");
    await page.keyboard.press("Enter");
    assert.equal(new URL(page.url()).hash,"#custom");
    await checkBlankDirectionalLabels(page, style);
  }
}
if(process.argv[1]===import.meta.filename) {
  await import("./generate.mjs");const {createServer}=await import("vite"),{chromium}=await import("playwright-core");
  const artifacts=path.resolve(import.meta.dirname,"../artifacts");await fs.mkdir(artifacts,{recursive:true});
  const server=await createServer({configLoader:"runner",root:import.meta.dirname,configFile:path.join(import.meta.dirname,"vite.config.mjs"),cacheDir:path.join(artifacts,".vite-pagination")});let browser;
  try {await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});const page=await browser.newPage({deviceScaleFactor:1});const errors=[];page.on("pageerror",e=>errors.push(e.message));await capturePagination(page,artifacts);assert.deepEqual(errors,[]);console.log("Pagination reference passed");}
  finally {await browser?.close();await server.close();}
}
