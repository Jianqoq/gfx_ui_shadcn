# Official browser acceptance reference

This development-only harness compiles the hash-verified upstream TSX and style files directly.
It is not part of the Rust library, a runtime dependency or an alternate component implementation.
Base UI 1.6.0, React 19.2.3 and Lucide 0.474.0 match the pinned official package manifest. The lock
file pins the local build tools. The Inter font is the same licensed font loaded by native scenes.

Run npm ci, then npm run capture. Capture generates the reference CSS, starts and stops its own
local server, and uses an installed Chromium browser for visual and interaction acceptance. For
manual review, run npm run prepare-reference followed by npm run dev instead. Only fixture layout,
import aliases and the upstream IconPlaceholder adapter are local; component behavior and CSS
remain official source. Captures and metrics are acceptance evidence, not implementation status.
