import assert from "node:assert/strict";
import fs from "node:fs/promises";
import path from "node:path";

// Line boxes and raster baselines are separate fidelity contracts.
export async function captureTypography(page, artifacts) {
  const data = await page.evaluate(() => {
    const wrapped = document.querySelector('[data-testid="light-wrapped-field"]');
    const title = wrapped.querySelector('[data-slot="field-label"]');
    const actual = [document.querySelector("h2"),
      document.querySelector('[data-testid="light-email-label"]'), title];
    const wrappedNodes = [wrapped, ...wrapped.querySelectorAll("*")].map(node => {
      const box = node.getBoundingClientRect(), style = getComputedStyle(node);
      return {slot: node.dataset.slot, text: node.textContent, className: node.className,
        x: box.x, y: box.y, width: box.width, height: box.height, font: style.font,
        fontSize: style.fontSize, lineHeight: style.lineHeight, display: style.display};
    });
    const measure = (text, font) => {
      const sample = document.createElement("div"), marker = document.createElement("span");
      Object.assign(sample.style, {position: "fixed", left: "-10000px", top: "0px",
        width: "max-content", whiteSpace: "nowrap", padding: "0px", margin: "0px", border: "0px",
        ...font});
      Object.assign(marker.style, {display: "inline-block", width: "0px", height: "0px",
        padding: "0px", margin: "0px", border: "0px", lineHeight: "0px", fontSize: "0px",
        verticalAlign: "baseline"});
      sample.append(document.createTextNode(text), marker);
      document.body.append(sample);
      const box = sample.getBoundingClientRect(), style = getComputedStyle(sample);
      const baseline = marker.getBoundingClientRect().y - box.y;
      const context = document.createElement("canvas").getContext("2d");
      context.font = style.font;
      const metrics = context.measureText(text);
      const result = {text, font: style.font, fontSize: parseFloat(style.fontSize),
        fontWeight: parseInt(style.fontWeight), lineHeight: style.lineHeight,
        boxHeight: box.height, baseline,
        fontBoundingBoxAscent: metrics.fontBoundingBoxAscent,
        fontBoundingBoxDescent: metrics.fontBoundingBoxDescent,
        actualBoundingBoxAscent: metrics.actualBoundingBoxAscent,
        actualBoundingBoxDescent: metrics.actualBoundingBoxDescent};
      sample.remove();
      return result;
    };
    const baselines = actual.map(node => {
      const style = getComputedStyle(node);
      return measure(node.textContent, {font: style.font, fontFamily: style.fontFamily,
        fontSize: style.fontSize, fontWeight: style.fontWeight, lineHeight: style.lineHeight});
    });
    const samples = [];
    for (const [size, height] of [[8,12],[10,14],[12,16],[13,19.5],[14,19.25],[14,20],
      [14,21],[14,10],[16,24],[18,24],[20,28],[24,32]]) {
      for (const weight of [400,500,600,700]) {
        samples.push(measure("Aa", {fontFamily: getComputedStyle(actual[0]).fontFamily,
          fontSize: `${size}px`, lineHeight: `${height}px`, fontWeight: String(weight)}));
      }
    }
    return {environment: {userAgent: navigator.userAgent, scale: devicePixelRatio},
      wrappedNodes, baselines, samples};
  });
  assert.equal(data.baselines[1].lineHeight, "19.25px");
  assert.equal(data.baselines[2].lineHeight, "20px");
  assert.equal(data.baselines[2].boxHeight, 20);
  await fs.writeFile(path.join(artifacts, "browser-typography-metrics.json"),
    JSON.stringify(data, null, 2) + "\n");
}
