// Render the exact installed browser title under a common authored layout for pixel comparison.
import fs from "node:fs/promises";
import path from "node:path";

export async function captureTitlePixels(page, name, direction, reduce) {
  const title = page.getByTestId("h-default-title");
  await page.evaluate(async ({ direction, background }) => {
    document.documentElement.dir = direction;
    window.attachmentCommand("state:done");
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const title = document.querySelector('[data-testid="h-default-title"]');
    const attachment = title.closest('[data-slot="attachment"]');
    Object.assign(attachment.style, {
      backgroundColor: background, width: "350px", height: "72px", transitionProperty: "none",
      position: "fixed", top: "0", left: "0", zIndex: "50", border: "0", borderRadius: "0",
    });
    for (const child of attachment.querySelectorAll('[data-slot]')) {
      if (child !== title && !child.contains(title)) child.style.visibility = "hidden";
    }
    Object.assign(title.style, {
      visibility: "visible", position: "absolute", left: "24px", top: "20px",
      width: "300px", height: "24px", maxWidth: "none", color: "rgb(132, 132, 132)",
      fontSize: "14px", lineHeight: "20px",
    });
    const spans = [["20px", "rgb(150, 10, 20)"], ["224px", "rgb(20, 25, 170)"]].map(([left, color]) => {
      const span = document.createElement("span");
      Object.assign(span.style, { position: "absolute", left, color, top: "2px", width: "64px" });
      // Fix the authored physical text alignment in both directions.
      span.style.textAlign = "left";
      span.textContent = "MMMMM";
      return span;
    });
    const xmlns = "http://www.w3.org/2000/svg";
    const icon = document.createElementNS(xmlns, "svg");
    Object.assign(icon.style, {
      position: "absolute", left: "143px", top: "7px", width: "14px", height: "11px",
      color: "rgb(30, 150, 60)",
    });
    const rectangle = document.createElementNS(xmlns, "rect");
    rectangle.setAttribute("width", "14");
    rectangle.setAttribute("height", "11");
    rectangle.setAttribute("fill", "currentColor");
    icon.append(rectangle);
    title.replaceChildren(...spans, icon);
  }, { direction, background: name.includes("-dark-") ? "#0a0a0a" : "#ffffff" });

  const output = path.resolve(import.meta.dirname, "../artifacts/attachment-title-shimmer");
  await fs.mkdir(output, { recursive: true });
  async function change(state) {
    await page.evaluate(async state => {
      window.attachmentCommand("state:" + state);
      await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    }, state);
  }
  async function shot(phase) {
    await title.screenshot({ path: path.join(output, "browser-" + name + "-" + phase + ".png") });
  }
  await shot("before");
  await change("uploading");
  for (const [phase, time] of [["early", 500], ["middle", 1000], ["late", 1500]]) {
    if (!reduce) {
      await title.evaluate(async (element, time) => {
        const animation = element.getAnimations()[0];
        animation.pause();
        animation.currentTime = time;
        await animation.ready;
        await new Promise(resolve => requestAnimationFrame(resolve));
      }, time);
    }
    await shot(phase);
  }
  await change("processing");
  await shot("processing");
  await change("done");
  await shot("after");
}
