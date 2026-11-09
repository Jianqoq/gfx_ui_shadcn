
# Integrated Slider visibility recovery

The complete candidate reconciles the App-accepted correction
112aa8528375a538da2543ff38bab61a3e7fe605 with the newer Slider alignment and Root
metadata implementation from da5ed768aef73e362fb259bdc93ec0fe8d0b9c67.
Renderer f67126cb962a6b6c1bbf25d0dd7756c2034452ac, Tileink64a4aedb, Motioned9807a0,
official Taffy and official Cosmic Text remain unchanged. No App pin is edited.

## Root cause and preservation rule

The failed-first regression in the complete candidate still returned zero physical
thumbs after an initially hidden controlled scalar zero became visible. Its first
edge measurement had cached no finite position before a resize observer existed.
The unchanged zero value never invalidated that cached failure.

Only a cached nonfinite position is retried when both control and thumb extents
are finite and positive. An already finite position keeps its original source
measurement lifetime. The newer Center path remains a live percentage, and the
Edge/EdgeClientOnly observer and mode-switch rules are retained. No dummy value,
remount, value callback, layout-tree rebuild or data load is introduced.

The integrated regression covers Nova/Vega light/dark, hidden Root, hidden ancestor
and initial zero width, for both native edge alignment modes. It verifies unchanged
controlled zero, retained owner identity, restored physical thumbs and absent
numeric change callbacks. A separate finite-cache regression prevents converting
this correction into eager resize recomputation.

## Independent reference boundary

The literal official visibility, lifecycle and projection captures remain unchanged.
They preserve the upstream first-effect defect instead of pretending the official
source already recovered. Separate source-only recovery captures invalidate and
restore the controlled value after genuinely unmeasurable extents. They record
all temporary/restored props, callbacks, owner/input identities and observer/cache
effects. Every previously finite box and percentage is retained exactly.

The native lifecycle and projection tests compare those independent measured
references across 316 states, with twelve explicit reference-only interventions.
The production crate and App never execute those value cycles. Both original and
measured references remain hash-checked. The actual native visibility example
exercises the approved correction with unchanged zero after showing, then an
explicit external value change and another hide/show cycle.

## Acceptance scope

This reconciliation is required before the fuller platform candidate can replace
the App's accepted isolated pair. App adoption remains a separate owner acceptance.
The reference correction does not close repeated-IDREF, full Field/Label, raster,
Motion, high-DPI or actual assistive-technology parity gates. Slider remains
in_progress, and the complete 64-component objective remains open.


## Verified checkpoint

The complete candidate passes 1,433 Release tests / 141 suites / five original
ignores, the actual source-install consumer compile/run, documentation, formatting
and strict workspace/all-target Clippy. The evidence checkers pass 107 Python and
eight reference tests. All 47 Slider internal checks plus seven unfiltered
visibility/alignment integration tests pass.

The new initial-hidden physical matrix runs the default Edge mode: twelve real
windows / sixty states. EdgeClientOnly's initial-hidden recovery is covered by the
24-scene semantic regression; the broader 64-window / 516-state native alignment
matrix separately exercises both edge modes and Center. Thirty-two metadata windows
repeat 256 states. Another 32 Windows UIA windows compare 200 Name/FullDescription
properties: 180 match exactly and twenty repeated-IDREF text differences remain
explicit. Four pre-existing fixed-point alignment differences remain classified.

The current adjacent 1,544 captured images exactly match their archived bytes and
are reused only after hash equality. Seventy-two new visibility/reference images
are archived separately. The [bound validation](screenshots/slider-visibility/validation.json)
records source, executable, original reference, actual capture and receipt hashes.
This remains bounded acceptance rather than complete Slider parity.
