# Progress overlap fidelity

Progress remains in progress; this checkpoint does not promote it or change the five-of-64
verified registry count.

The pinned official Progress appends its generated Track after caller-authored Label and Value.
A native root alias previously painted and hit-tested the wrapped private subtree separately from
the caller's fields. Its layout order was correct while an overlapping Label incorrectly won.
The renderer now projects one native sibling order across transparent generated root aliases,
using the same order for painting and reverse pointer traversal. Layers change presentation only.
Explicit clip/opacity groups, declared child clips, portals and opaque manual composites retain
their documented boundaries. This changes the traversal rather than elevating Progress Track.

Native window validation then found a second root cause below the component layer: after a
repeated reorder, a persistent target reused old pixels despite a correct new painter order.
A topology delta can retain its base painter indices; fallback comparison had included only the
current delta's output damage. Including the previous and current overlay damage alongside the
base comparison correctly bounds the actual change. This preserves direct-delta and unchanged
zero-damage paths instead of forcing full redraws.

## Independent evidence

- Official browser source: reference/progress-overlap.tsx and
  reference/capture-progress-overlap.mjs. The fixture preserves hashes of the pinned source,
  generated recipes, Base UI behavior files and capture inputs.
- Headless regression and source provenance: tests/progress_overlap.rs.
- Actual native window: examples/progress_overlap.rs.
- Native/browser comparison: tools/compare_progress_overlap.py.

Nova/Vega, light/dark each execute four phases: default, elevate Label, restore, elevate again.
The generated Track remains last in the logical child list. The four actual native windows
match 32 real pointer targets and 32 color samples; all 16 complete 360-by-80 frames are
pixel-identical to the independent browser captures (460,800 pixels, maximum RGB delta zero).
These fixtures deliberately hide text to isolate painter order; they do not claim text raster,
all Progress composition, all timing/DPR states or full registry fidelity.

The renderer regression also covers live source-order changes without replacing widgets,
nested aliases, hidden descendants, overlay planes, declared clipping and projection reuse after
unrelated topology edits. The GPU acceptance runs repeated ordinary-leaf/clip-group reordering
with both fresh capture targets and persistent native targets. The latter failed at phase three
before the damage-comparison fix.

## SVG checks

The complete Tileink SVG corpus rendered successfully. Against historical Git PNGs, this session
has 722 differing files among 3,442 images. An independent checkout of unmodified renderer base
3691b054d103f4e7f2e57ea114cb92a2a50f7733 was therefore rendered with the same local environment.
All 3,442 unmodified-versus-patched outputs are byte-identical. The change introduces no SVG
output difference in that controlled comparison; no golden images are updated for this fix.

Final published revision and complete release-gate provenance belong to the accompanying
verification report, after the exact Git dependency graph has been tested.

## Final Git dependency validation

The final SDK is ad2421602bdffedea2c48f9020eeb24ad60aebda and Tileink is
2ac9c89fe567dac12d4af5af441e117eb5fa7a1e. The component candidate merges the published
Sonner e4d99ec9edfa8d8ab6725fc33726f83fef08f984 into the Progress/locale baseline.
The already accepted modal-branch, custom-width and whole-notice transform fixes are preserved.
Motion remains the independent ed9807a0 implementation; official Taffy and Cosmic Text remain.

The SDK passes 2,184 Release tests in 41 suites (three original ignores), plus four documentation
tests (one original ignore), formatting and strict all-target workspace Release Clippy.
The final component/CLI workspace passes 1,327 Release tests in 127 suites (five original ignores),
its compiled and running source-installed consumer, documentation tests (zero cases), formatting,
strict all-target workspace Release Clippy and 53 evidence-tool tests. All 387 public runtime
exports across the pinned 64 components remain present.

Thirty fresh native windows cover Progress overlap, ordinary Sonner, animated custom Sonner and
both modal boundary policies. The 72 ordinary Sonner states compare 480 boxes within 0.021485px.
Custom content retains 66 row observations and 132 exact solid samples. Modal Copy/Close preserves
background isolation in all four profiles. These checks preserve the separately accepted Sonner
behavior while publishing the larger candidate; they do not promote Sonner or Progress.

The overlap comparator now rejects any differing frame pixel, including pixels outside pointer
samples. A failed-first rejection regression exposed that the previous tool only reported the
difference count. Other regressions reject missing phases, wrong pointer targets and source changes.
The actual final 16 frames still differ at zero pixels.

[The source/executable report](screenshots/progress-overlap-native.json) binds compiler inputs,
exact Git dependencies, capture hashes and validation logs. The report distinguishes the original
native build inputs from later evidence-directory changes and verifies every runtime source/asset
is unchanged. Historical screenshots and reports retain their original contents.

App adoption stays HOLD; the App owns its manifests and three lockfiles. Full Intl/browser data,
broader CSS composition, text raster/DPR and platform accessibility acceptance remain open.
The full goal remains all 64 components, with five currently verified.
