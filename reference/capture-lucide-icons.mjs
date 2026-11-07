// Export the geometry from the exact package used by the official browser reference.
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import Command, { __iconNode as command } from "./node_modules/lucide-react/dist/esm/icons/command.js";
import defaults from "./node_modules/lucide-react/dist/esm/defaultAttributes.js";
import fs from "node:fs/promises";
import path from "node:path";
import { createHash } from "node:crypto";

const root = path.resolve(import.meta.dirname, "..");
const packageRoot = path.join(import.meta.dirname, "node_modules/lucide-react");
const { version } = JSON.parse(
  await fs.readFile(path.join(packageRoot, "package.json"), "utf8"),
);
if (version !== "0.474.0") {
  throw new Error("Review the locked Lucide source before updating the icon oracle.");
}

const hashes = {};
await fs.mkdir(path.join(root, "upstream/lucide"), { recursive: true });
for (const [name, source] of [
  ["command.js", "dist/esm/icons/command.js"],
  ["defaultAttributes.js", "dist/esm/defaultAttributes.js"],
]) {
  const bytes = await fs.readFile(path.join(packageRoot, source));
  const target = "upstream/lucide/" + name;
  await fs.writeFile(path.join(root, target), bytes);
  hashes[target] = createHash("sha256").update(bytes).digest("hex");
}
await fs.copyFile(
  path.join(packageRoot, "LICENSE"),
  path.join(root, "assets/lucide/LICENSE"),
);
const svg = renderToStaticMarkup(React.createElement(Command)) + "\n";
await fs.writeFile(
  path.join(root, "tests/fixtures/lucide-icons.json"),
  JSON.stringify({
    version,
    source_hashes: hashes,
    default_attributes: defaults,
    icons: { command },
    svg,
  }, null, 2) + "\n",
);
// Use the official renderer output directly; Native contains no React runtime.
await fs.writeFile(path.join(root, "assets/lucide/command.svg"), svg);
console.log("Exported locked Lucide geometry, source hashes and native Command asset.");
