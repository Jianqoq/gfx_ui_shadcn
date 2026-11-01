# AspectRatio source contract

Pinned source: shadcn/ui Base, commit `24a16429815cc4d691f38b49d0f4ffc11a9daef4`,
`upstream/base/aspect-ratio.tsx`. The public export is `AspectRatio`.

## Native API and ownership

`AspectRatio<W = DynChildren>` has one real root. Configure its preferred ratio with
`configure(ratio)`; configure layout/decoration through the caller-owned root. A custom `W`
can retain composed static content or a decorated Rect without adding a layout wrapper. The
default DynChildren root retains arbitrary dynamic content and stable element identities.

The root starts as an ordinary relative block. It adds no clipping, background, border,
minimum/maximum size, role, keyboard behavior, focus target, or animation. Normal gfx_ui widget
and style APIs remain available for caller configuration. The root's height remains automatic
unless the caller sets it. Either width or height can determine the other axis.

The source writes `--ratio` to CSS. Zero, negative and non-finite ratios therefore result in
automatic sizing; native `configure` clears its old ratio in the same cases. Rejecting those
updates instead would leave a stale previous ratio, which was the old implementation error.

The reference matrix applies individual CSS property overrides. That corresponds to native
StyleExt configuration. A replacement React `style` object can replace the source's entire
`--ratio` style object; native callers explicitly override the ratio property instead.

## Official layout dependency and known differences

All layout stays on official Taffy. Do not vendor it, patch it, maintain a fork, or emulate its
missing sizing rules through per-component height probes and post-layout writes. The user has
explicitly accepted upstream layout differences instead of maintaining a private layout engine.

The source's ordinary block root replaces the old forced flex column at the component boundary.
Official Taffy still differs from browser CSS in several aspect-ratio cases: content-based automatic
minimums, constraints transferred across axes, some intrinsic sizing keywords, and interactions
with Flex/Grid measurement. The official reference capture retains those cases for documentation
and future upstream comparisons. Do not label those browser rectangles as passing native tests.

A source-correct generic component does not resolve every difference in its external layout
engine. The full port's manifest remains explicit about incomplete native fidelity.

## Evidence and regeneration

- `tests/layout_parts.rs` covers responsive and height-driven sizes, arbitrary retained content,
  automatic minimum versus explicit zero, box edges, invalid updates and custom composed roots.
- `reference/aspect-ratio-cases.json` and `capture-aspect-ratio.mjs` exercise 70 configurations of
  the actual pinned official component in Chromium HTML standards mode. They cover positive and
  degenerate ratios, both dimensions, min/max constraints, percentage/intrinsic sizes, content
  versus border boxes, empty roots, overflow, positioned children and Block/Flex/Grid parents.
- The native tests assert the component's supported geometry, explicit zero minimum, ratio
  normalization and retained-root/content semantics. They do not assert that official Taffy has
  implemented the browser's automatic minimum or every intrinsic sizing rule.
- `examples/layout_parts.rs` runs the actual native component in light/dark windows and verifies
  its root geometry before recording the native screenshot. The browser `layout` scene uses
  the pinned official component and the same content.

```text
node reference/capture-aspect-ratio.mjs
node reference/capture.mjs
cargo test --release --features dx12 --test layout_parts
cargo run --release --features dx12 --example layout_parts
```

Set `SHADCN_CAPTURE=1` for the native geometry/screenshot acceptance. Browser reference pages must
include `<!doctype html>` and assert `document.compatMode === "CSS1Compat"`; the earlier missing
doctype accidentally ran comparisons in quirks mode. Source capture artifacts remain separate
from the shipped Rust implementation.

This contract is a checkpoint, not completion of the full 64-component port. The manifest's
verification status and the remaining parity notes remain authoritative.
