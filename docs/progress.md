# Progress source-value fidelity

## Format examples

The currency, locale, locale matching, notation, options and unit examples share
`examples/support/progress_formats.rs`. Each entry point supplies its eight cases,
four input phases and the row key used by its browser fixture. The scene observes
the actual formatter callback and records raw bits separately from displayed text
so negative zero and indeterminate values remain distinguishable. Keep command IDs,
capture filenames and accessibility IDs stable for the comparison scripts.

## Windows desktop acceptance

All five parts passed the Windows DX12 comparison with the pinned shadcn Base and Base UI 1.6.0
source. The current renderer was tested with Nova and Vega in both light and dark mode.

- The 48 visual and interaction windows cover raw and indeterminate values, authored parts,
  nested and RTL roots, retained style transitions, repeated overlapping paint and pointer order,
  and localized decimal, percent, currency, unit and notation output.
- The comparison matched 3,572 layout rectangles within 0.014 logical px and 1,536 localized
  text readings. All 16 overlap frames were pixel-identical and all 32 pointer targets matched.
- Four more native windows originally verified 64 Windows UI Automation control states.
  The [formatter and override follow-up](progress-accessibility.md#formatting-and-overrides)
  extends that comparison to 96 states. Names, readable values, finite ranges and owner identity
  stayed correct across live updates.

The [original desktop acceptance receipt](screenshots/progress-windows/evidence.json) binds the native
executables, pinned browser fixtures and source files. The [native screenshot](screenshots/progress-windows/native-progress-parts-nova-light-updated.png)
shows the authored, nested and RTL examples. The comparison scripts and earlier source captures
below retain their original scope.

### Platform and source differences

- Windows UI Automation exposes a readable status for an indeterminate native bar without a
  numerical range. Chromium's Windows provider can report a range value of zero in that state.
- The native style contract uses the typed style schema and retains discrete mixed pixel/percentage
  transitions at the Taffy boundary. Browser-only CSS and unrepresentably large dimensions remain
  separate compatibility cases.
- The evidence covers the recorded locale data and display scales. Full browser-specific Intl data,
  whole-text raster parity at every scale, touch and accessibility on other operating systems
  remain outside this Windows desktop acceptance.

## Values, status and geometry

The authored value and the indicator's percentage are distinct. Base computes the indicator as
(value - min) * 100 / (max - min), in that exact IEEE-754 operation order. It does not clamp the
authored value or declare an above-maximum value complete. Complete requires a finite value
equal to max. A null or nonfinite value has indeterminate status, but a nonfinite authored value
is retained in ProgressReading and visible value text. Null displays no value.

The default display formats the raw value as a percentage, not the normalized indicator ratio.
For example min=10, max=20, value=15 displays 15% with a 50% indicator; value=25 displays 25%
and remains progressing. A negative or nonfinite calculated CSS width is omitted. The native
indicator uses Auto in that case and ordinary flex shrinking for an above-maximum valid width.
Equal bounds and overflowing arithmetic retain the source's NaN result rather than inventing
zero or using an unrelated numerically stabilized ratio.

These are root fixes to the reading, width declaration and native semantic publication. No
fixture offsets, source-oracle changes, dependency forks or data rewriting are involved.
The previous normalization tests described an invented contract; differential source tests
replace those expectations while retaining domain-validation and subscription-retirement coverage.

Native numeric automation accepts finite values only. It therefore clears the numeric property
for null/NaN/infinities and retains the readable value text. Default null value text is
"indeterminate progress". Finite automation values preserve the raw input, including values
outside the declared range. The official unnamed root is accepted without inventing a label.

A separate failed-first boundary regression caught narrowing the percentage before division:
a finite f64 percentage can exceed f32::MAX while its ratio remains representable. Divide in
f64 first, then validate the native ratio. An unrepresentable native dimension remains Auto
rather than publishing infinity. This guard is a native numeric boundary, not browser fidelity
for astronomical widths. Even a finite ratio near f32::MAX can overflow official Taffy when
multiplied by host width; that separate upstream range limit remains unchanged. The regression
checks the actual declared native style before layout, while ordinary ranges have real-window
geometry and paint evidence.

## Generated value whitespace

The source ProgressValue span uses normal CSS whitespace. Native generated Value text
previously passed the formatter's result directly to the text buffer, where a newline
became a hard line break. The generated Value now applies the shared inline whitespace
rule. Leading and trailing collapsible whitespace disappears, internal runs collapse,
and nonbreaking spaces are preserved. The raw formatted value, the root's readable
automation value and custom native children keep their authored content.

The pinned Chromium scene shows the same Value width for `Packing 40%` and the
equivalent text with leading spaces, tabs and an internal newline. Whitespace-only and
empty content both measure zero width in Nova and Vega light and dark. The native
regression first reproduced the extra text line, then verifies the live widths,
nonbreaking spaces and readable root value through both formatter entry points.

## Evidence and boundaries

reference/capture-progress-reading.mjs executes the generated official component in real
Chromium with the unmodified Nova/Vega recipe, both palettes and the exact native Inter asset.
The shared inputs include offset ranges, under/overflow values, completion, null, nonfinite
values, a rounding half, negative values, equal endpoints and an extreme finite domain.
The browser fixture binds raw source hashes and records status, value text, accessibility
attributes and actual indicator geometry. The first capture preceded the native fix and
reproduced three failing regressions; the final two-column geometry capture keeps the same
source values. Tests never regenerate expectations from native code.

At this source-value checkpoint, remaining gates included arbitrary part composition, Label
associations, state attributes, style precedence, custom aria-value text and direction. The later
[native-parts report](progress-parts.md) records their independent evidence and the current
remaining transition, Intl, browser-domain, style and raster/DPR boundaries. It also replaces this
checkpoint's fixed convenience template. English default numeric formatting still does not implement
the full locale/Intl contract. At that checkpoint, reversed/nonfinite native domains were rejected. The later
[domain fidelity checkpoint](progress-domain.md) removes that native-only restriction.

At this source-value checkpoint, five of the 64 registry components had been verified.

## Reading verification — 2026-11-08

The workspace passes 1,207 library/integration Release tests in 112 suites, with the five
pre-existing ignores. The real copied-source consumer compiles and runs. Formatting and strict
workspace/all-target Release Clippy pass. The inventory and its source-name/count regressions
also pass after the final metadata line-ending normalization.

Four actual native windows and four official Chromium profiles use the final Rust implementation
and unchanged browser optical sizing. Fourteen readings per profile produce 168 box comparisons
(maximum difference 0.009369 logical px) and 280 exact track-color samples. These are geometry
and solid-paint checks, not whole-page text-raster equality.

[The measured comparison](screenshots/progress-reading-comparison.json) and
[source/executable proof](screenshots/progress-reading-native.json) retain exact input, binary,
reference and screenshot hashes. Earlier Controls and Empty evidence keeps its own source/version.

~~~powershell
cargo test --workspace --release --features dx12 --lib --tests
cargo fmt --all --check
cargo clippy --workspace --release --features dx12 --all-targets -- -D warnings
node reference/capture-progress-reading.mjs
$env:SHADCN_CAPTURE='1'
foreach ($styleName in @('nova','vega')) {
    foreach ($modeName in @('light','dark')) {
        $env:SHADCN_STYLE=$styleName
        $env:SHADCN_MODE=$modeName
        cargo run --release --features dx12 --example progress_reading
    }
}
python tools/compare_progress_reading.py
~~~

![Actual native Progress](screenshots/native-progress-reading-nova-light.png)

![Pinned official browser Progress](screenshots/browser-progress-reading-nova-light.png)

### Native action focus and independent foreground outlines

The default Base/native action no longer omits its keyboard-focus outline. The shared Rect
outline primitive preserves a stroke's interior half, authored rings/shadows and current surface
radii without another layout node. Source browser captures also exposed same-owner pointer
focus incorrectly hiding the native keyboard cue; the SDK input rule is fixed at its source.

Four Nova/Vega light/dark windows compare nine real-input/radius states each, with zero button
box delta, 576 solid paint samples within 1/255, and corner means within 0.102077/255. The sixteen
cursor-tracking regression windows retain all 112 states/224 boxes. Full checks pass 1,379 Release
tests/129 suites (five original ignores), independent installed-source consumer compile/run,
documentation, formatting, strict Clippy, 54 evidence tests and eight reference-integrity tests.

[The checkpoint](screenshots/native-action-focus-native.json) preserves 1,996 frozen inputs,
two executable hashes, 110 actual capture/report files and terminal validation receipts.
Renderer d5d5e34f987a277be3454ed89c5f38a661f615ba independently passes 2,202 Release tests/42 suites
(three original ignores), documentation, formatting and strict all-target workspace Clippy.

At this checkpoint, formal acceptance covered 5 of 64 components and App adoption was on hold.
