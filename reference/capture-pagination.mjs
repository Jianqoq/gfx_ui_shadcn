import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
export async function capturePagination(page,artifacts) {
  for(const style of ["nova","vega"]) {
    const suffix=style==="nova"?"":"-vega";
    await page.setViewportSize({width:1040,height:440});
    await page.goto(`http://127.0.0.1:4185/?scene=pagination&style=${style}`,{waitUntil:"networkidle"});await page.evaluate(()=>document.fonts.ready);
    const metrics=await page.locator('[data-slot^="pagination"]').evaluateAll(nodes=>nodes.map(n=>{const b=n.getBoundingClientRect(),s=getComputedStyle(n);return {id:n.dataset.testid,slot:n.dataset.slot,tag:n.tagName,role:n.getAttribute("role"),current:n.getAttribute("aria-current"),ariaHidden:n.getAttribute("aria-hidden"),name:n.getAttribute("aria-label"),width:b.width,height:b.height,x:b.x,y:b.y,gap:s.gap,padding:[s.paddingLeft,s.paddingRight],text:n.textContent,background:s.backgroundColor,border:s.borderColor,svg:n.querySelector("svg")?getComputedStyle(n.querySelector("svg")).transform:null}}));
    await fs.writeFile(path.join(artifacts,`browser-pagination-${style}-metrics.json`),JSON.stringify(metrics,null,2)+"\n");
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
    await page.setViewportSize({width:640,height:440});assert.equal(await page.getByTestId("light-pages-previous").locator("span").evaluate(n=>getComputedStyle(n).display),"block");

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
  }
}
if(process.argv[1]===import.meta.filename) {
  await import("./generate.mjs");const {createServer}=await import("vite"),{chromium}=await import("playwright-core");
  const artifacts=path.resolve(import.meta.dirname,"../artifacts");await fs.mkdir(artifacts,{recursive:true});
  const server=await createServer({root:import.meta.dirname,configFile:path.join(import.meta.dirname,"vite.config.mjs")});let browser;
  try {await server.listen();browser=await chromium.launch({executablePath:process.env.CHROME_PATH||"C:/Program Files/Google/Chrome/Application/chrome.exe",headless:true});const page=await browser.newPage({deviceScaleFactor:1});const errors=[];page.on("pageerror",e=>errors.push(e.message));await capturePagination(page,artifacts);assert.deepEqual(errors,[]);console.log("Pagination reference passed");}
  finally {await browser?.close();await server.close();}
}
