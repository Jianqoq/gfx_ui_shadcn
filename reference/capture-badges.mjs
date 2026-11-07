import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import fs from "node:fs/promises";
import path from "node:path";
import "./generate.mjs";
import { createServer } from "vite";
import { chromium } from "playwright-core";

const root = import.meta.dirname;
const repo = path.dirname(root);
const artifacts = path.join(repo, "artifacts");
const server = await createServer({
  root,
  configFile: path.join(root, "vite.config.mjs"),
  cacheDir: path.join(artifacts, ".vite-badges"),
  optimizeDeps: { entries: ["badges.html"] },
  server: { port: 4201, strictPort: true },
});

const variants = ["default", "secondary", "destructive", "outline", "ghost", "link"];
async function settle(page) {
  await page.evaluate(async () => {
    await document.fonts.ready;
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    await Promise.allSettled(document.getAnimations().map(animation => animation.finished));
  });
}

async function verifySvgCascade(page) {
  const result = await page.getByTestId("unmarked-icon").evaluate(icon => {
    const read = () => {
      const { x, y, width, height } = icon.getBoundingClientRect();
      const hit = document.elementFromPoint(x + width / 2, y + height / 2);
      return { width, height, target: hit?.closest("[data-testid]")?.dataset.testid };
    };
    icon.style.width = "24px";
    icon.style.height = "16px";
    const direct = read();
    icon.style.pointerEvents = "auto";
    const explicit = read();
    icon.style.removeProperty("pointer-events");
    const wrapper = document.createElement("span");
    icon.before(wrapper);
    wrapper.append(icon);
    const nested = read();
    wrapper.replaceWith(icon);
    icon.removeAttribute("style");
    return { direct, explicit, nested };
  });
  assert.deepEqual(result, {
    direct: { width: 12, height: 12, target: "unmarked" },
    explicit: { width: 12, height: 12, target: "unmarked-icon" },
    nested: { width: 24, height: 16, target: "unmarked-icon" },
  });
}

async function read(page, locator) {
  return locator.evaluateAll(elements => {
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 1;
    const context = canvas.getContext("2d", { willReadFrequently: true });
    const assertRelativeColor = value => {
      if (!CSS.supports("color", value)) throw new Error(`Unsupported relative color: ${value}`);
    };
    const rgba = color => {
      context.clearRect(0, 0, 1, 1);
      context.fillStyle = color;
      context.fillRect(0, 0, 1, 1);
      const pixel = context.getImageData(0, 0, 1, 1).data;
      if (pixel[3] === 0 || pixel[3] === 255) return Array.from(pixel);
      // Read RGB before 8-bit premultiplication rounds low-opacity channels.
      const opaque = `rgb(from ${color} r g b / 1)`;
      assertRelativeColor(opaque);
      context.clearRect(0, 0, 1, 1);
      context.fillStyle = opaque;
      context.fillRect(0, 0, 1, 1);
      return [...context.getImageData(0, 0, 1, 1).data.slice(0, 3), pixel[3]];
    };
    return elements.map(element => {
      const { x, y, width, height } = element.getBoundingClientRect();
      const css = getComputedStyle(element);
      const ring = css.boxShadow.match(/(okl(?:ab|ch)\([^)]+\)|rgba?\([^)]+\)) 0px 0px 0px 3px/);
      return {
        id: element.dataset.testid,
        tag: element.tagName.toLowerCase(),
        slot: element.dataset.slot ?? null,
        variant: element.dataset.variant ?? null,
        callbackVariant: element.dataset.renderState ?? null,
        box: { x, y, width, height },
        padding: [css.paddingLeft, css.paddingRight, css.paddingTop, css.paddingBottom],
        background: css.backgroundColor,
        foreground: css.color,
        border: css.borderTopColor,
        shadow: css.boxShadow,
        radius: css.borderTopLeftRadius,
        outline: css.outlineStyle,
        decoration: css.textDecorationLine,
        decorationOffset: css.textUnderlineOffset,
        pointerEvents: css.pointerEvents,
        transitionDuration: css.transitionDuration,
        timing: css.transitionTimingFunction,
        font: [css.fontSize, css.lineHeight, css.fontWeight],
        wrap: css.whiteSpace,
        hovered: element.matches(":hover"),
        focusVisible: element.matches(":focus-visible"),
        invalid: element.getAttribute("aria-invalid") === "true",
        rgba: {
          background: rgba(css.backgroundColor),
          foreground: rgba(css.color),
          border: rgba(css.borderTopColor),
          ring: rgba(ring?.[1] ?? "transparent"),
        },
      };
    });
  });
}

async function readLiterals(page) {
  return page.locator("[data-literal-row] > [data-testid]").evaluateAll(elements => {
    const box = ({ x, y, width, height }) => ({ x, y, width, height });
    return elements.map(element => {
      const node = Array.from(element.childNodes).find(child => child.nodeType === Node.TEXT_NODE);
      const range = document.createRange();
      if (node) range.selectNode(node);
      const rects = node ? Array.from(range.getClientRects()) : [];
      const icon = element.querySelector("svg");
      return {
        id: element.dataset.testid,
        box: box(element.getBoundingClientRect()),
        text: element.innerText,
        textBounds: rects.map(({ x, width }) => ({ x, width })),
        icon: icon ? box(icon.getBoundingClientRect()) : null,
      };
    });
  });
}

let browser;
try {
  await fs.mkdir(artifacts, { recursive: true });
  await server.listen();
  browser = await chromium.launch({
    executablePath: process.env.CHROME_PATH || "C:/Program Files/Google/Chrome/Application/chrome.exe",
    headless: true,
  });
  const reports = [];
  for (const style of ["nova", "vega"]) for (const mode of ["light", "dark"]) {
    const page = await browser.newPage({ viewport: { width: 860, height: 360 } });
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(`http://127.0.0.1:4201/badges.html?style=${style}&mode=${mode}`);
    await page.waitForFunction(() => typeof window.switchBadgeState === "function");
    await settle(page);
    await verifySvgCascade(page);
    const initial = await read(page, page.locator(
      '[data-testid]:not([data-testid="state"], [data-literal-row] *)',
    ));
    const literals = await readLiterals(page);
    const literal = id => literals.find(entry => entry.id === `literal-${id}`);
    for (const id of ["empty", "whitespace", "icon", "icon-whitespace", "form-feed", "composed-whitespace"]) {
      assert.equal(literal(id).text, "");
      assert.deepEqual(literal(id).textBounds, []);
      assert.equal(literal(id).box.width, literal(id).icon ? 28 : 18);
    }
    assert.equal(literal("breaks").text, "A B");
    assert.equal(literal("breaks").box.width, literal("baseline").box.width);
    assert.equal(literal("nbsp").text, "A\u00a0\u00a0B");
    assert.equal(literal("zero-width").text, "A\u200bB");
    const entry = id => initial.find(row => row.id === id);
    for (const variant of variants) {
      assert.equal(entry(`span-${variant}`).box.height, 20);
      assert.equal(entry(`link-${variant}`).callbackVariant, variant);
      assert.equal(entry(`link-${variant}`).tag, "a");
    }
    assert.equal(entry("leading-icon").box.width, 12);
    assert.equal(entry("leading-icon").pointerEvents, "none");
    assert.deepEqual(entry("leading").padding, ["6px", "8px", "2px", "2px"]);
    assert.deepEqual(entry("trailing").padding, ["8px", "6px", "2px", "2px"]);
    assert.deepEqual(entry("both").padding, ["6px", "6px", "2px", "2px"]);
    assert.ok(entry("rtl-icon").box.x > entry("rtl-label").box.x);
    assert.equal(entry("clipped").box.width, 80);
    assert.equal(entry("clipped-label").box.height, 16);
    await page.screenshot({ path: path.join(artifacts, `browser-badges-${style}-${mode}.png`) });
    const hover = [];
    for (const id of [
      ...variants.map(value => `span-${value}`), ...variants.map(value => `link-${value}`),
      "placeholder", "decoration",
    ]) {
      const locator = page.getByTestId(id);
      await locator.hover();
      await settle(page);
      hover.push((await read(page, locator))[0]);
      if (["span-ghost", "link-default", "span-link", "decoration"].includes(id)) {
        await page.screenshot({ path: path.join(artifacts, `browser-badges-${style}-${mode}-${id}-hover.png`) });
      }
    }
    await page.mouse.move(840, 340);
    const focus = [];
    for (const id of [...variants.map(value => `link-${value}`), "invalid", "custom"]) {
      await page.keyboard.press("Tab");
      assert.equal(await page.evaluate(() => document.activeElement.dataset.testid), id);
      await settle(page);
      focus.push((await read(page, page.getByTestId(id)))[0]);
      if (id === "link-outline") {
        await page.keyboard.press("Space");
        assert.equal(await page.getByTestId("state").textContent(), "0");
        await page.keyboard.press("Enter");
        assert.equal(await page.getByTestId("state").textContent(), "1");
        await page.screenshot({ path: path.join(artifacts, `browser-badges-${style}-${mode}-focus.png`) });
      }
    }
    await page.keyboard.press("Space");
    assert.equal(await page.getByTestId("state").textContent(), "2");
    const previous = await page.getByTestId("live").elementHandle();
    await page.evaluate(() => {
      window.badgeLiveTransitions = [];
      document.querySelector('[data-testid="live"]').addEventListener("transitionrun", event => {
        window.badgeLiveTransitions.push(event.propertyName);
      });
      window.switchBadgeState();
    });
    await page.waitForFunction(() =>
      ["padding-right", "border-top-left-radius"].every(name => window.badgeLiveTransitions.includes(name)),
    );
    await settle(page);
    const live = (await read(page, page.getByTestId("live")))[0];
    assert.equal(live.variant, "destructive");
    assert.equal(live.box.width, entry("live").box.width + 2);
    assert.equal(live.radius, "7.8px");
    await page.screenshot({ path: path.join(artifacts, `browser-badges-${style}-${mode}-live.png`) });
    assert.ok(await previous.evaluate(node => node === document.querySelector('[data-testid="live"]')));
    assert.deepEqual(errors, []);
    reports.push({ style, mode, initial, hover, focus, live, literals });
    await page.close();
  }
  const paths = [
    "upstream/base/badge.tsx", "upstream/styles/nova.css", "upstream/styles/vega.css",
    "upstream/themes.ts", "reference/generate.mjs", "reference/badges.html",
    "reference/badges.tsx", "reference/capture-badges.mjs", "reference/package-lock.json",
    "tests/fixtures/badge-literal-cases.json",
    "reference/generated/reference.css", "reference/generated/nova/badge.tsx",
    "reference/generated/vega/badge.tsx", "assets/Inter.ttf",
  ];
  const sources = Object.fromEntries(await Promise.all(paths.map(async file => [
    file, createHash("sha256").update(await fs.readFile(path.join(repo, file))).digest("hex"),
  ])));
  await fs.writeFile(path.join(artifacts, "badge-browser.json"), JSON.stringify({
    browser: await browser.version(), sources, reports,
  }, null, 2) + "\n");
  console.log(`Captured ${reports.length} official Badge scenes`);
} finally {
  await browser?.close();
  await server.close();
}
