# Slider initial-hidden measurement recovery

This is an isolated fix on the App-accepted component revision
e4d99ec9edfa8d8ab6725fc33726f83fef08f984 and renderer
341566696f8be1f6d8e354cc4f073154df2b6bc6.
Cargo.toml, Cargo.lock, public props, alignment, numeric algorithms, Motion,
Tileink and Taffy are unchanged.

## Reproduction and root cause

Mount a controlled Scalar(0) slider while its Root or an ancestor uses display:none,
or while the control has zero width. Keep the same owner/value and reveal it at
320px. Waiting sixteen native settled snapshots did not restore a visible range
thumb. The failed-first test reproduced zero visible inputs on the accepted pair.

The original first-born edge thumb can measure before its control ref becomes
available to the resize-observer effect. Its cache therefore has no resize observer.
A zero/nonmeasurable extent produces position=None; unchanged input plus unchanged
observer state then preserves that invalid result indefinitely after display.

The pinned, unmodified official Base UI 1.6.0/shadcn wrapper has the same defect.
The source capture covers Nova/Vega, light/dark, Root display:none, ancestor
display:none and zero width: 12 scenes / 60 lifecycle states. After showing and
waiting sixteen actual browser animation frames, both scalar-zero thumbs still
have visibility:hidden. Changing the external value to 1 makes them visible.
The evidence retains this discrepancy; it is not replaced by a corrected browser
snapshot or called bug-for-bug parity.

## Fix and invariants

Only a cached invalid position is retried when both the control-axis extent and
the thumb-axis extent have become finite positive dimensions. A finite cache
keeps the original source lifetime and percentage behavior, including the existing
first-born resize behavior. While dimensions are still invalid, no new repeated
measurement path is introduced.

The original owner, numeric inputs, raw zero, callbacks and form projection remain
intact. There is no dummy nonzero value, component copy, synthetic value event,
forced remount, general layout compensation or forked dependency.
The correction is in the component measurement cache, not an App workaround.

tests/slider_visibility.rs proves the failed-first lifecycle, 12 corrected native
scenarios, unchanged valid-cache resize semantics, and the independent source
defect/hash contract. examples/slider_visibility.rs supplies real window evidence
for all 12 scenarios and 60 states, including retained owner/input identities,
actual successful form entries and zero callbacks. Non-defect visible states also
compare their geometry with the official source within the existing 0.025px bound.

The native checker explicitly labels the shown-zero phase as an intentional
upstream bug correction. Its negative tests reject fake nonzero state, remounts,
missing handles/phases, altered availability, nonfinite geometry and source data
that does not independently demonstrate the defect.

## Publication scope

This branch contains no Root ARIA or thumbAlignment candidate changes. App
integration still requires its own window and Release checks before its lockfiles
move. The complete 64-component port remains active; this fix does not promote
Slider to verified or claim full raster, Field, Motion or platform accessibility
acceptance.


## Preserved historical geometry acceptance

The existing 176-state lifecycle and 140-state projection matrices also recorded
this same source defect. Their original browser JSON and source snapshots remain
unchanged. Fresh measured references exercise all 316 states with the same
unmodified wrapper and retain 12 explicitly recorded, reference-only controlled
value invalidations/restorations at unusable cached positions. This drives the
source measurement effect through its public value prop, preserves owner/input
identities and observer lifetimes, restores the exact authored value, emits no
callbacks, and is forbidden to change any previously finite position. It is an
independent geometry reference for the intended correction, not a claim that the
literal defect version recovers by itself. No such value cycle exists in native
production code or App. A source-integrity regression checks all counts, hashes,
restored properties, real identity records and finite-cache preservation.


## Release acceptance checkpoint

The isolated branch passes 1,226 Release tests across 110 suites, with five original
ignored tests; documentation, formatting and strict workspace/all-target Release
Clippy pass. All 33 Python checker tests and eight reference integrity tests pass;
the registry retains 64 components / 387 public runtime exports. The final native
executable repeats 12 windows / 60 states. The immutable bundle binds 685 code/resource inputs, 72 PNGs and 16 terminal receipts. The manifest and Cargo
lock stay identical to the accepted base. App integration remains an independent
gate; Slider and the entire port are not declared complete.
