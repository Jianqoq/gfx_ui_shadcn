# Combined component and renderer candidate

This candidate merges the published Progress/number-format line 16fb9cd with the App's
ColorPicker and safe controlled-submit line 66205215. The merged renderer is fc3fdf625e10fd7d3ade1a6291c1474454ecbba6:
it retains the renderer-owned inspector and availability checks from 4dd503b2 together with
the prepared text/base typography and Motion style interfaces from e4463f6d.
Tileink stays at 3691b054 (a descendant of the App's 1fb6f760) and Motion stays at ed9807a0.

## Root cause and preserved ownership

Updating only the renderer pin to 4dd503b2 failed compilation on TextWrapStyle,
provide_base_text_style and style-transition/color-space APIs. The published lines had diverged;
removing those calls would have silently removed already implemented behavior. Merging the SDK
histories repairs that dependency graph without component-local shims or another animation engine.

The retired gfx_components and gallery stay absent from the renderer. The component crate has no
legacy dependency, local SDK path override, browser implementation, Taffy fork or Cosmic Text fork.
The App's callback-before-source-borrow-release fix stays intact. ColorPicker is still an extra
native extension and does not become an invented official registry entry.

The currently App-accepted pair remains App 8916cf27 / shadcn 66205215 / renderer 4dd503b2.
The App owns its manifests, all three locks and adoption. Publishing this larger candidate does
not silently change that accepted graph; Progress/Currency/Unit/Notation adoption remains HOLD.

## Verification

The renderer workspace passes 2,171 Release tests in 41 suites (three existing ignores), four
documentation tests (one existing ignore), formatting and strict all-target workspace Release Clippy.
Its published proof binds 805 exact SDK inputs and separately records Git LF versus compiler
checkout bytes, including Windows line-end conversions.

The combined component/CLI workspace passes 1,311 Release tests in 124 suites (five existing
ignores), the source-installed consumer which actually compiles and runs, formatting, strict
all-target workspace Release Clippy, documentation tests (zero cases), and 44 evidence-tool tests.
All earlier independent numeric matrices and source provenance assertions remain required.

Sixteen freshly executed native theme windows cover four independent families:

- Notation: 384 boxes, 256 text fields and 384 solid samples match the pinned browser reference.
- Style transitions: 180 boxes differ by at most 0.0106201171875 logical px; 540 solid/edge samples match.
- Empty text: 36 boxes match; 48 line-ink extents differ by at most one physical pixel.
- ColorPicker: 80 native interaction phases and 16 SV pixel samples pass with zero RGB-byte error.

Empty's four browser profiles are freshly recaptured. The notation and transition comparisons
reuse unchanged pinned official geometry and committed browser images. Historical proof files
and screenshots are preserved; the new executions are recorded separately in
[screenshots/progress-integration-native.json](screenshots/progress-integration-native.json).

## Remaining full-port gates

Progress and Empty remain in_progress. Explicit localeMatcher, full Intl/browser-data fidelity,
remaining CSS properties and painter/hit order, full text raster/DPR fidelity and platform AT
remain open. The entire pinned registry still has 64 entries and five fully verified components.
These successful integration checks do not redefine full completion.

## Explicit matching follow-up

The later [locale matching checkpoint](number-matching.md) adds both typed matcher options and
fixes negotiation before data fallback. Its BestFit policy matches the pinned Chromium default;
earlier checkpoint counts and limitations above remain historical. Remaining full-port gates
are recorded in the newer report. App dependency adoption remains a separate HOLD decision.
