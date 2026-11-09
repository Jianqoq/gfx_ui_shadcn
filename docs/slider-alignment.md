# Slider thumb alignment

The pinned shadcn wrapper writes `thumbAlignment="edge"` before spreading Root props, so callers
can override it with Base UI's Center, Edge or EdgeClientOnly mode. The native wrapper now exposes
`SliderState.thumb_alignment: StateCell<SliderThumbAlignment>` and publishes the effective mode in
`SliderSnapshot`. The default remains Edge.

```rust
use gfx_ui_shadcn::slider::{SliderState, SliderThumbAlignment};

let state = SliderState::default();
state.thumb_alignment.set(SliderThumbAlignment::Center);
```

This fixes a missing public Root property, rather than compensating with padding or a component
offset. Center positions thumb centers directly at live value percentages, including endpoints
outside the control and finite percentages on a zero-width control. The centered indicator also
uses live percentages. An empty centered horizontal indicator stretches because the official CSS
percentage is invalid and its relative block width falls back to auto; the native solid fill is
verified against actual browser/native pixels.

Edge and EdgeClientOnly keep measured insets. Their distinction concerns server hydration; native
windows have no server markup or React hydration, so their settled client layout is the same.
Changing from Center into an inset mode attaches the source's inset-dependent resize observation
after native refs exist. A first-born inset thumb retains its original observer lifetime. Changing
only Edge versus EdgeClientOnly does not recreate an observer, remount an input or reset a value.

## Pointer and lifecycle rules

Base captures the selected thumb's inset radius at startPressing. It does not recompute that radius
on every move, and a Center press leaves an earlier inset radius intact. Preserve that observable
reference behavior across a held mode change and later presses. The native pointer adapter now
retains the radius for that lifetime; its former per-move part lookup and redundant active-index
cell are removed. Numeric steps, collision policy, grab offset, CSS direction versus behavior
direction and the independent model gesture index remain unchanged.

Alignment publications retain input identity, authored track dimensions, numeric/form state and
change/commit callbacks. State subscriptions are retired on reconfiguration; a rejected replacement
keeps the valid configuration and its subscriptions. Regression tests exercise these invariants.
No new timer, animation sampler, layout engine fork or renderer API is introduced.

## Independent acceptance

The unmodified pinned official wrapper is executed by
`reference/capture-slider-alignment.mjs` in Chromium, using both Nova/Vega and light/dark themes.
Sixteen scenarios produce 64 scenes / 516 states: default and all explicit modes, empty/scalar/
range values, resize, zero width, late births, orientation, independent CSS/context directions,
actual pointer down/move/up, offset thumb grabs, disabled capture and keyboard changes.

The native geometry matrix covers all 252 property-only states. The 64 actual native windows
repeat all 516 states and compare exact values, event order/reasons/indices, successful form
entries, focus, disabled state and retained identity. Twelve solid pixel probes independently
verify the unusual empty centered indicator. Source and native PNGs are retained, but this is
not a claim of complete browser/native raster parity.

### Recorded browser fixed-point differences

Four vertical indicator Y coordinates differ by 0.0281219482421875px. These remain recorded
differences, with the ordinary 0.025px checker still applied everywhere else. The exception is
accepted only when the recorded official percentage declarations independently prove separate
positive bottom/height truncation to 1/64px, and the native result matches the unquantized
calculation to 0.0001px. Arbitrary extra offsets, wrong source heights, remounted inputs,
nonfinite geometry, stale executables and missing/reordered states are rejected.

The measured example has bottom 179.28px and height 31.92px. Chromium resolves them to
179.265625px and 31.90625px, yielding Y=76.828125px in a track ending at 288px. The native
floating result is approximately 76.800003px. This matches Chromium's
[LayoutUnit fixed-point implementation](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/platform/geometry/layout_unit.h).
It is an upstream layout representation difference, not a component translation offset.
Taffy remains the official 0.15.1 package.

[Native/source evidence](screenshots/slider-alignment/evidence.json) binds the executable and
complete native source/resource graph. [Validation](screenshots/slider-alignment/validation.json)
retains the terminal receipts and exact scope. All earlier evidence bundles remain immutable.

Slider and the complete 64-component port remain in progress. Public Root ARIA/label and full
Field composition, Motion, broader raster and high-DPI acceptance remain open. Custom aria-value
callbacks on Base's private Thumb part are not public props of the exported shadcn Slider wrapper;
they are not a separate public-wrapper completion requirement.

## Final validation checkpoint

The final workspace passes 1,425 Release tests in 139 suites (five original ignores), including
actual source-installed consumer compilation/run. Documentation, formatting and strict
workspace/all-target Release Clippy pass. Eighty-six evidence-tool tests, eight official-reference
tests and all 64 components / 387 runtime exports pass their current integrity checks.

The final binary completes every one of the 64 native windows / 516 states. All value, callback,
form, focus and disabled comparisons are exact; twelve solid pixel probes match. The four
0.0281219482421875px fixed-point differences above stay explicit in the evidence. Full-component
parity is false and formal full-port completion remains 5/64.
