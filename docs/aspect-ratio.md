# AspectRatio source contract

Pinned source: shadcn/ui Base, commit `24a16429815cc4d691f38b49d0f4ffc11a9daef4`,
`upstream/base/aspect-ratio.tsx`. The public export is `AspectRatio`.

## Native API and ownership

`AspectRatio<W = DynChildren>` has one real root. Configure its preferred ratio with
`configure(ratio)`; configure layout/decoration through the caller-owned root. A custom `W`
can retain composed static content or a decorated Rect without adding a layout wrapper. The
default DynChildren root retains arbitrary dynamic content and stable element identities.
The official `data-slot="aspect-ratio"` belongs to that same root and survives ratio updates.
`DataAttributes<AspectRatio<W>>` can override, remove or restore it. The native selector uses
the real root and the existing child hierarchy.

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
Applications can select the authored sizing box with `StyleExt::box_sizing` on that same root.
The native setter projects Taffy's existing property through the ordinary layout binding.

The complete 70-case matrix agrees exactly with an unmodified Taffy 0.15.1 tree rebuilt from the
actual native declarations. Of those cases, 38 match the Chromium rectangles within 1/32px.
The other 32 are recorded by ID in `tools/compare_aspect_ratio.py` as accepted engine differences.
They cover automatic content minima, transferred constraints, intrinsic sizing and some Flex/Grid
measurements. For example, a 240px content box with 12px combined border/padding per edge has
a 264 × 144px outer box in both engines when its child fits. With a 300px child, Chromium grows
that box to 324px high and Taffy keeps it at 144px. Component verification includes these documented
stock-engine exceptions.

## Evidence and regeneration

- The native slot regression checks the default marker on an authored root, stable identity
  during ratio changes, authored overrides, removal, restoration and retirement.
- `tests/layout_parts.rs` covers responsive and height-driven sizes, arbitrary retained content,
  automatic minimum versus explicit zero, box edges, invalid updates and custom composed roots.
- `reference/aspect-ratio-cases.json` and `capture-aspect-ratio.mjs` exercise 70 configurations of
  the actual pinned official component in Chromium HTML standards mode. They cover positive and
  degenerate ratios, both dimensions, min/max constraints, percentage/intrinsic sizes, content
  versus border boxes, empty roots, overflow, positioned children and Block/Flex/Grid parents.
- `examples/aspect_ratio_constraints.rs` runs those same 70 cases through the actual native
  widget, including both sizing boxes. It compares each committed root and child rectangle with
  stock Taffy before writing the native measurements. The comparison script checks Chromium
  geometry and reports any new or resolved upstream difference.
- `examples/layout_parts.rs` runs the actual native component in light/dark windows and verifies
  its root geometry before recording the native screenshot. The browser `layout` scene uses
  the pinned official component and the same content.

```text
node reference/capture-aspect-ratio.mjs
cargo run --release --features dx12 --example aspect_ratio_constraints
python tools/compare_aspect_ratio.py
cargo test --release --features dx12 --test layout_parts
cargo run --release --features dx12 --example layout_parts
```

Set `SHADCN_CAPTURE=1` for the native geometry/screenshot acceptance. Browser reference pages must
include `<!doctype html>` and assert `document.compatMode === "CSS1Compat"`; the earlier missing
doctype accidentally ran comparisons in quirks mode. Source capture artifacts remain separate
from the shipped Rust implementation.

The registry tracks the other components separately in the parity inventory.
