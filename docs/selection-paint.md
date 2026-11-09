# Selection paint fidelity

This checkpoint addresses missing native highlight paint, not the full component
port. Formal acceptance remains 5/64 with all 387 pinned public exports in scope.

The reference imports the unchanged pinned CardDescription, Input and Textarea.
The caller explicitly authors font size/leading, pre-wrap, a blue selection
background and transparent selected glyph ink. Ten cases in each Nova/Vega
light/dark profile distinguish ordinary/loose/tight/fractional lines, a partial
ligature, hard breaks, an empty paragraph, mixed font sizes and both editor types.
Transparent selected ink makes the actual background directly measurable.

DOM Range boxes are recorded separately. They must not be substituted for painted
background bounds. In the earlier Badge checkpoint, the browser Range was 15px
high while the actual source and native highlight backgrounds were both 16px.
This corrects that interpretation without rewriting its immutable evidence.

The SDK adds TextSelectionBox::Line / Font as paint-only policy. Readonly and
multiline text cover the full line plus font overflow. A single-line editor
covers its font content. Copy, logical range/caret/hit boxes, source ownership
and password mapping are unchanged. Continued rows include a source-font space,
including selected empty paragraphs. Omitted wrapping blanks reuse official
Cosmic Text's original cached advances rather than cloned/reflowed glyph arrays.
Background and explicit selected ink use the same snapped device-pixel domain.

Preparation is lazy for noncollapsed ranges and keyed by the shared flow
revision. Stable pointer movement does not shape, reflow, load text or start an
animation clock. Collapsed editors and ordinary labels do not allocate these
font-row caches. This is a shared renderer root fix, not a component offset.

The editor also reuses its existing range-state subscription to hide the insertion
caret while a noncollapsed range is selected. Focus alone previously left that
caret over the first blue column. No extra observer, timer or Motion driver is
introduced. The caret returns for collapsed editable ranges and stays hidden in
readonly fields.

Reproduce the actual source/native matrix with:

- node reference/capture-selection-paint.mjs
- the selection_paint native example, SHADCN_CAPTURE=1, SHADCN_STYLE,
  SHADCN_MODE and each SHADCN_SELECTION_PAINT shared case
- python tools/compare_selection_paint.py

The comparator reports exact solid highlight bands and fails on every difference;
it does not permit a tolerance that hides outstanding layout behavior. Source
input hashes, missing/repeated profiles and shared-case coverage are validated.
It is not a whole-font-raster equality check. Browser internal single-line
centering, mixed-font CSS strut leading, optical sizing, platform-default
selection colors and the wider document interaction gates remain open.
No official dependency is forked, and App adoption remains HOLD.

## Current measured boundary

The first 40-case baseline had 8 exact solid-background matches. With the shared
paint geometry and caret fix, the local consumer smoke matrix has 32/40 exact
matches. The strict verifier still reports the eight other cases:

- Four mixed-size profiles: source line height 31px versus native 28px; the
  22px variable-font sample also differs by one painted edge pixel.
- Four single-line editor profiles: both backgrounds are 17px high, but the
  browser's internal centering places this authored-leading sample one pixel
  lower than the shared native UI baseline.

These are measured open fidelity gates, not hidden tolerances or promoted
component status. The original official source, fonts and expected images are
unchanged. The remaining eight cases are retained in the matrix.

The final background painter also uses one compound nonzero path. This matters
when tight lines' font boxes overlap: independently filling each rectangle
previously blended a half-alpha highlight twice. A failed-first native GPU
regression compares the overlap against an independent single-fill rectangle,
across immediate/retained frames and 1x/1.25x/2x. It additionally protects the lazy
first-selection frame after scene finalization. Relative image/gradient brushes
use the content extent in the retained cache key; solid colors do not depend on
that extent. No new shader, shaper or animation execution path is added.


## Published SDK validation

The locked Git SDK is da158a60d80695304e455798358696e4f5f317d0, with unchanged
Tileink 64a4aedb and Motion ed9807a0. The final real-window matrix is rebuilt from
that immutable Git source, not the temporary local-path smoke dependency.

The component workspace passes 1,413 Release tests in 137 suites, with five
unchanged ignores, including the actual copied-source consumer compile/run.
The SDK passes 2,231 library/integration Release tests in 40 suites, with three
unchanged ignores, plus four documentation tests and one unchanged doc ignore.
Both repositories pass formatting and strict workspace all-target Release Clippy.
The reference tools pass 76 Python tests, eight Node tests and all 387 pinned
public export checks. These counts do not promote any additional complete
component: formal acceptance remains 5/64.

The [immutable evidence bundle](screenshots/selection-paint/evidence.json)
contains the original baseline, final 40-case executable/capture receipt, exact
source inputs, raw test journals and strict background comparison. Only four
listed samples were manually viewed. The solid-band metric does not establish
whole-control focus-ring, glyph-raster, or cross-platform visual parity.
