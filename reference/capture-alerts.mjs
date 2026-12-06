import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";
export async function captureAlerts(page,artifacts){
  await page.setViewportSize({width:1040,height:740});
  for(const selected of ["nova","vega"]){
    await page.goto(`http://127.0.0.1:4185/?scene=alerts&style=${selected}`,{waitUntil:"networkidle"});
    await page.evaluate(()=>document.fonts.ready);
    const metrics=await page.locator('[role="alert"]').evaluateAll(nodes=>nodes.map(n=>{
      const s=getComputedStyle(n),b=n.getBoundingClientRect();
      return {id:n.dataset.testid,bounds:{x:b.x,y:b.y,width:b.width,height:b.height},padding:[s.paddingTop,s.paddingRight,s.paddingBottom,s.paddingLeft],gap:[s.rowGap,s.columnGap],columns:s.gridTemplateColumns,role:n.getAttribute("role"),parts:[...n.children].map(p=>{const r=p.getBoundingClientRect(),c=getComputedStyle(p);return{slot:p.getAttribute("data-slot")||p.tagName,x:r.x-b.x,y:r.y-b.y,width:r.width,height:r.height,color:c.color,font:c.fontWeight,line:c.lineHeight,row:c.gridRow,column:c.gridColumn}})};
    }));
    await fs.writeFile(path.join(artifacts,`browser-alerts-${selected}-metrics.json`),JSON.stringify(metrics,null,2)+"\n");
    const icon=metrics.find(n=>n.id==="light-alert-icon");assert.equal(icon.bounds.height,selected==="nova"?60:68);
    const nova = selected === "nova";
    assert.deepEqual([icon.parts[0].x,icon.parts[0].y,icon.parts[0].width,icon.parts[0].height],nova?[11,11,16,16]:[17,15,16,16]);
    assert.equal(icon.parts.find(p=>p.slot==="alert-title").x,nova?35:43);
    const action=metrics.find(n=>n.id==="light-alert-action");assert.equal(action.padding[1],"72px");
    assert.equal(action.parts.find(p=>p.slot==="alert-action").y,selected==="nova"?9:11);
    await page.screenshot({path:path.join(artifacts,`browser-alerts${selected==="nova"?"":"-vega"}.png`),animations:"disabled"});
    await page.getByTestId("light-alert-toggle").click();
    const resized = await page.getByTestId("light-alert-icon").evaluate(n=>{
      const svg=n.querySelector(":scope > svg").getBoundingClientRect();
      const title=n.querySelector('[data-slot="alert-title"]').getBoundingClientRect();
      return [svg.width,svg.height,title.x-n.getBoundingClientRect().x];
    });
    assert.deepEqual(resized,nova?[20,18,39]:[20,18,47]);
    assert.equal(await page.getByTestId("light-alert-error").evaluate(n=>getComputedStyle(n).color),await page.getByTestId("light-alert-plain").evaluate(n=>getComputedStyle(n).color));
    await page.getByTestId("light-alert-dismiss").click();
    assert.equal(await page.getByTestId("light-alert-action").evaluate(n=>getComputedStyle(n).paddingRight),selected==="nova"?"10px":"16px");
    await page.screenshot({path:path.join(artifacts,`browser-alerts-updated${selected==="nova"?"":"-vega"}.png`),animations:"disabled"});

    const structure = await page.getByTestId("light-alert-icon").evaluate(alert=>{
      const artwork=alert.querySelector(":scope > svg");
      const title=alert.querySelector('[data-slot="alert-title"]');
      const root=alert.getBoundingClientRect();
      const tracks=()=>getComputedStyle(alert).gridTemplateColumns.split(" ").length;
      artwork.style.display="none";
      const hidden=[tracks(),artwork.getBoundingClientRect().width];
      const wrapper=document.createElement("div");
      artwork.before(wrapper);
      wrapper.append(artwork);
      Object.assign(artwork.style,{display:"",width:"24px",height:"24px"});
      const svg=artwork.getBoundingClientRect(), heading=title.getBoundingClientRect();
      const nested=[tracks(),svg.x-root.x,svg.y-root.y,svg.width,svg.height,heading.x-root.x,heading.y-root.y];
      wrapper.remove();
      const plain=[tracks(),title.getBoundingClientRect().x-root.x,title.getBoundingClientRect().y-root.y];
      return {hidden,nested,plain};
    });
    assert.deepEqual(structure.hidden,[2,0]);
    assert.deepEqual(structure.nested,nova?[1,11,9,24,24,11,35]:[1,17,13,24,24,17,39]);
    assert.deepEqual(structure.plain,nova?[1,11,9]:[1,17,13]);
  }
  await captureAlertProse(page,artifacts);
  await captureAlertLayout(page,artifacts);
}

async function captureAlertLayout(page, artifacts) {
  await page.setViewportSize({width:520,height:240});
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    const name = `browser-alert-layout-${style}-${mode}`;
    await page.goto(`http://127.0.0.1:4185/?scene=alert-layout&style=${style}&mode=${mode}`,
      {waitUntil:"networkidle"});
    await page.getByTestId("layout-alert").waitFor();
    await page.evaluate(()=>document.fonts.ready);
    const phases = {};
    async function read(phase) {
      phases[phase] = await page.getByTestId("layout-alert").evaluate(alert => {
        const origin = alert.getBoundingClientRect();
        const box = node => {
          const r = node.getBoundingClientRect();
          return [r.x-origin.x,r.y-origin.y,r.width,r.height];
        };
        const part = name => alert.querySelector(`[data-testid="layout-${name}"]`);
        const action = part("action");
        return {
          origin: [origin.x,origin.y],
          root: box(alert),
          icon: box(part("icon")),
          title: box(part("title")),
          description: box(part("description")),
          action: getComputedStyle(action).display === "none" ? null : box(action),
          rightPadding: parseFloat(getComputedStyle(alert).paddingRight),
          alignment: getComputedStyle(part("title")).textAlign,
        };
      });
      return phases[phase];
    }
    const leading = style === "nova" ? 11 : 17;
    const ltr = await read("ltr");
    assert.equal(ltr.icon[0],leading);
    assert.equal(ltr.title[0],style==="nova"?35:43);
    await page.getByTestId("layout-direction").click();
    await page.mouse.move(500,225);
    const rtl = await read("rtl");
    assert.equal(rtl.icon[0],383);
    assert.equal(rtl.title[0],leading);
    assert.equal(rtl.alignment,"left");
    assert.deepEqual(rtl.action,ltr.action);
    await page.screenshot({path:path.join(artifacts,`${name}-rtl.png`),animations:"disabled"});
    await page.getByTestId("layout-undo").click();
    assert.equal(await page.getByTestId("layout-status").textContent(),"Restored");

    await page.getByTestId("layout-visibility").click();
    const hidden = await read("hidden");
    assert.equal(hidden.action,null);
    assert.equal(hidden.rightPadding,72);
    assert.deepEqual(hidden.title,rtl.title);
    await page.getByTestId("layout-marker").click();
    const unmarked = await read("unmarked");
    assert.equal(unmarked.rightPadding,style==="nova"?10:16);
    assert.equal(unmarked.title[2],style==="nova"?426:412);
    await page.getByTestId("layout-custom").click();
    assert.deepEqual(await read("custom"),hidden);
    await page.getByTestId("layout-custom").click();
    assert.deepEqual(await read("removed"),unmarked);

    const selectors = await page.getByTestId("layout-alert").evaluate(alert => {
      const icon = alert.querySelector(":scope > svg");
      const inner = alert.cloneNode(false);
      inner.removeAttribute("data-testid");
      const title = alert.querySelector('[data-testid="layout-title"]').cloneNode(true);
      inner.append(title);
      alert.append(inner);
      const column = () => getComputedStyle(title).gridColumnStart;
      const iconColumns = [column()];
      icon.remove();
      iconColumns.push(column());
      alert.prepend(icon);
      iconColumns.push(column());
      inner.remove();

      const marker = document.createElement("span");
      marker.dataset.slot = "alert-action";
      marker.hidden = true;
      const padding = () => parseFloat(getComputedStyle(alert).paddingRight);
      const actionPadding = [padding()];
      alert.append(marker);
      actionPadding.push(padding());
      document.body.append(marker);
      actionPadding.push(padding());
      marker.remove();
      return {iconColumns, actionPadding};
    });
    assert.deepEqual(selectors.iconColumns, ["2", "auto", "2"]);
    assert.deepEqual(selectors.actionPadding, [unmarked.rightPadding, 72, unmarked.rightPadding]);
    await fs.writeFile(path.join(artifacts,`${name}.json`),JSON.stringify(phases,null,2)+"\n");
  }
}

async function captureAlertProse(page, artifacts) {
  const ids = ["rich-alert","rich-title","rich-direct","rich-first","rich-last","rich-nested",
    "title-link","description-link"];
  await page.setViewportSize({width:520,height:300});
  for (const style of ["nova","vega"]) for (const mode of ["light","dark"]) {
    const name = `browser-alert-prose-${style}-${mode}`;
    await page.goto(`http://127.0.0.1:4185/?scene=alert-prose&style=${style}&mode=${mode}`,
      {waitUntil:"networkidle"});
    await page.getByTestId("rich-alert").waitFor();
    await page.evaluate(()=>document.fonts.ready);
    const read = () => page.evaluate(ids => Object.fromEntries(ids.map(id => {
      const node=document.querySelector(`[data-testid="${id}"]`);
      const {x,y,width,height}=node.getBoundingClientRect(),s=getComputedStyle(node);
      return [id,{box:{x,y,width,height},color:s.color,size:s.fontSize,weight:s.fontWeight,
        line:s.lineHeight,underline:s.textDecorationLine,offset:s.textUnderlineOffset,
        margin:s.marginBottom,href:node.getAttribute("href")}];
    })), ids);
    await page.mouse.move(500,280);
    const idle = await read();
    assert.equal(idle["rich-title"].weight,"500");
    assert.equal(idle["rich-direct"].line,"20px");
    assert.equal(idle["rich-first"].margin,"16px");
    assert.equal(idle["rich-last"].margin,"0px");
    assert.notEqual(idle["rich-direct"].color,idle["rich-nested"].color);
    const slotColors = await page.getByTestId("rich-direct").evaluate(node => {
      const color = () => getComputedStyle(node).color;
      const colors = [color()];
      node.dataset.slot = "note";
      colors.push(color());
      node.removeAttribute("data-slot");
      colors.push(color());
      node.dataset.slot = "alert-description";
      colors.push(color());
      return colors;
    });
    const tint = idle["rich-direct"].color, muted = idle["rich-nested"].color;
    assert.deepEqual(slotColors, [tint, muted, muted, tint]);
    const genericColors = await page.getByTestId("rich-alert").evaluate(alert => {
      const slot = document.createElement("div");
      slot.dataset.slot = "alert-description";
      slot.textContent = "Check this connection.";
      const color = node => getComputedStyle(node).color;
      alert.append(slot);
      const colors = [color(slot)];
      slot.removeAttribute("data-slot");
      colors.push(color(slot));
      slot.dataset.slot = "alert-description";
      alert.querySelector('[data-testid="rich-nested"]').parentElement.append(slot);
      colors.push(color(slot));
      alert.append(slot);
      slot.style.color = "rgb(24, 86, 120)";
      colors.push(color(slot));
      slot.remove();
      return {colors, foreground: color(alert)};
    });
    assert.deepEqual(genericColors.colors, [
      tint, genericColors.foreground, genericColors.foreground, "rgb(24, 86, 120)",
    ]);
    for (const id of ["title-link","description-link"]) {
      assert.equal(idle[id].underline,"underline");
      assert.equal(idle[id].offset,"3px");
    }
    await page.screenshot({path:path.join(artifacts,`${name}.png`),animations:"disabled"});
    await page.getByTestId("description-link").hover();
    const hover = await read();
    const foreground = await page.locator("main").evaluate(node=>getComputedStyle(node).color);
    assert.equal(hover["description-link"].color,foreground);
    assert.deepEqual(hover["description-link"].box,idle["description-link"].box);
    await page.screenshot({path:path.join(artifacts,`${name}-hover.png`),animations:"disabled"});

    await page.mouse.move(500,280);
    await page.keyboard.press("Tab");
    assert.equal(await page.getByTestId("title-link").evaluate(a=>document.activeElement===a),true);
    await page.keyboard.press("Space");
    assert.equal(await page.getByTestId("rich-route").textContent(),"Ready");
    await page.keyboard.press("Enter");
    assert.equal(await page.getByTestId("rich-route").textContent(),"#settings");
    await page.getByTestId("description-link").click();
    assert.equal(await page.getByTestId("rich-route").textContent(),"#guide");
    await page.getByTestId("rich-toggle").click();
    await page.mouse.move(500,280);
    const normal = await read();
    assert.equal(normal["rich-direct"].color,normal["rich-nested"].color);
    for (const id of ids) assert.deepEqual(normal[id].box,idle[id].box);
    await fs.writeFile(path.join(artifacts,`${name}.json`),JSON.stringify({idle,hover,normal},null,2)+"\n");
  }
}
