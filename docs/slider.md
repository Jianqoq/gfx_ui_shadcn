# Slider

The pinned official Slider exports one wrapper. It uses Base UI Root/Control/Track/Indicator/Thumb
with edge-aligned thumbs by default and the installed Nova/Vega recipes. The public
Root override is available as [`SliderState::thumb_alignment`](slider-alignment.md).
The native module is `src/slider.rs`, and the CLI can install its source and dependencies.

## Windows desktop acceptance

The current locked build passed 196 native windows across Nova and Vega in light
and dark mode. The standard matrix matched 1,300 keyboard, pointer, resize,
direction and controlled-value states across 100 windows. The separate native
matrices matched 400 focus and hit-target states, 156 live direction states,
and 256 accessibility and form-related states. The current Chromium captures
reproduced the pinned focus, direction and accessibility observations.

All 64 sampled thumb-center pixels match Chromium exactly. The largest difference
across 64 sampled outer-halo pixels is two RGB units. The 32 Windows UI Automation
windows reproduced the expected initial names and descriptions under the native
ordered-unique relationship contract. Twenty property readings retain the
documented difference for repeated HTML ID references. Chromium can repeat the
same label or description text. Native relationships preserve target order and
deduplicate IDs.

Full Field/submission behavior, dynamic UI Automation and assistive speech,
arbitrary compositions, per-frame motion/raster comparison and additional DPI
and operating-system coverage retain separate verification needs. The sections
below preserve the earlier implementation and acceptance checkpoints.

[Current evidence](screenshots/slider-windows/evidence.json) ·
[Native hover capture](screenshots/slider-windows/native-slider-paint-nova-light-range-hover-outer.png) ·
[Chromium hover capture](screenshots/slider-windows/browser-slider-paint-nova-light-range-hover-outer.png)

## Authoritative evidence

`reference/generate-slider.mjs` applies the pinned official install transform to the untouched
wrapper. `reference/slider.tsx` and `capture-slider.mjs` exercise real components, not reconstructed
DOM. Nova/Vega light/dark cover 100 scenes / 1,400 states, including scalar/array/empty/unsorted values,
three thumbs, overlap, explicit CSS versus independent behavior direction, vertical layout, decimal
steps, all three collision modes, controlled acceptance/rejection/transformation and cancellation.
They record actual thumb/control/track/range boxes, native hidden range values, ARIA metadata,
focus, computed paint, form entries and callback order. Finite CSS transitions finish naturally
before steady-state observation; transition fidelity itself remains a separate acceptance gate.

The separate numeric oracle executes the pinned Base UI helper modules directly. Its 171 decimal,
336 step, 2,880 collision, 1,600 input/distance and 672 keyboard-increment cases currently match
Rust exactly (5,659 total). Hash checks
cover every helper and generator input. These are numeric evidence, not native widget evidence.

```shell
node reference/capture-slider-math.mjs
node reference/capture-slider.mjs
cargo test --release --locked --features dx12 --lib slider::math -- --test-threads=1
```

## Value and interaction rules

Scalars are clamped for the view; arrays are copied and sorted without clamping. Array-ness is a
semantic property, not a synonym for multiple values. The wrapper renders as many thumbs as an
array property, but scalar or absent properties render two. The real source therefore renders two
overlapping inputs for the default scalar. Both carry logical index zero and duplicate successful
form entries. A one-element array can produce a scalar pointer proposal while its keyboard
proposal remains an array. Preserve these observed distinctions rather than replacing the wrapper
with a conventional one-thumb slider.

Physical thumb ordinal and logical value index are separate. In the default scalar wrapper,
blank-track nearest-thumb ties can choose ordinal one even though the scalar has only logical
index zero; the real source can therefore ignore that press. Pressing a thumb sets its logical
index before the control handles it. A native controller must preserve both identities.

The recorded keyboard-focus phase also has no thumb ring without hover: the recipe's
focus-visible class is on the outer div, while focus belongs to its nested range input. Do not
infer the final glow from a generic focus flag. Compare actual source paint and native output.

Keyboard/input changes first clamp to the domain and neighbours, then independently validate the
minimum distance. They do not push or swap other thumbs. Pointer push/swap/none operates on current
interaction values; swap also uses the independent press-time baseline when restoring neighbours.
Canceled changes must not leak their swapped active index. Collisions must preserve the source's
max-first/min-last clamp order: when neighbours create an overconstrained interval, the minimum
wins. Reversing that operation order emitted an out-of-domain value; the independent collision
oracle failed before the root-cause fix.

The native numeric boundary requires finite values, an increasing finite domain, a positive
finite step and a nonnegative finite distance. It does not silently substitute a default for an
invalid property. Empty arrays, duplicate values, unsorted declarations and initially out-of-domain
array values remain distinct, valid inputs.

## Decimal and test-data precision

ECMAScript Math.round resolves halves toward the greater integer. Number.toFixed resolves exact
decimal halves toward the larger magnitude, while Rust formatting uses ties to even. The decimal
module detects a true half using the f64 mantissa's binary valuation; only the downward-even tie
needs a one-unit decimal carry. It never approximates a half by multiplying by 10^precision.
The source's 100-digit toFixed domain and its >=1e21 behavior remain intact. Keyboard increment
precision comes from the step-aligned current value passed to the official increment helper,
not the original authored float. A failed-first case with 0.20000000000000004 must advance to
0.3 rather than 0.30000000000000004. The numeric oracle evaluates the untouched private source
helper and locks that boundary across 672 input/step/increment/direction combinations. Finite values with extremely small steps
can overflow during division. The precision helper handles that nonfinite intermediate exactly
as the source does, allowing the next keyboard increment to clamp back to the finite domain
instead of panicking. The failed-first regression exercises that actual call chain.

A failed-first bit-pattern test also found that default serde_json decoding turned 1e-30 into the
adjacent lower f64. Oracle decoding now enables float_roundtrip. This fixes the evidence boundary;
changing the native algorithm or expected precision to match a lossy decoder would be incorrect.
The oracle's source bytes were not changed to hide the difference.

## Native adapter boundaries

Keep raw property value, normalized view values and wrapper thumb count separate. An absent
uncontrolled default resolves to min at first configuration; array defaults retain their template
count after internal scalar proposals. Controlled array shape changes follow the live property.
Use window-local weak context/retirement and configuration-generation guards for callbacks.

A gesture needs distinct press-time values, latest interaction values and last accepted proposal.
Only an accepted swap changes the pressed index. Keyboard commits immediately after an accepted
change; pointer commit happens on release and uses the last accepted proposal even when a
controlled host rejects the displayed value. Cancellation cannot leak into these fields.
Availability is checked before a proposal. The source setter checks cancellation after the
callback, without a second disabled check; use a separate gesture epoch so disabling during the
callback can stop capture without silently discarding an already accepted raw value.

Native pointer observation can use Core's owner-scoped window observer, enabled only during a
gesture, to update before the framework's drag threshold. Capture actual control and thumb
geometry after layout; do not infer source positions from a guessed track length. CSS direction
and the behavior reader must remain independent.

Input availability and hover paint are also separate. The source thumb is a div with a nested
disabled input; CSS :disabled on the outer div does not remove hover. Reusing a generic disabled
button palette would clear a source-visible hover ring. Keep native numeric focus/availability
on the semantic thumb and the larger pointer target's hover state independent.

## Remaining native work

The retained parts now expose live state, edge geometry, independent CSS/behavior direction,
captured pointer transactions, keyboard actions and native numeric semantics. Actual-window
interaction/raster acceptance remains a separate gate.
Controlled values, cancellation/reentrancy, owner retirement, field/form behavior, disabled state,
locale/value text, hidden-input step sanitization versus ARIA raw values, thumb-count changes,
custom sizing, motion and high-DPI rendering need native
semantic tests and actual-window comparison against the recorded source. Numeric success alone
must not mark the component verified. Source-install support is checked separately by the copied-source
consumer; it is not a whole-component fidelity claim.

The Base UI attribution is preserved in `upstream/LICENSE.base-ui`; its relevant numeric source
headers also identify that origin. Source installation preserves this license. No legacy
gfx_components implementation is used.

## Signed zero and the numeric boundary

The official clamp is `Math.max(min, Math.min(value, max))`. Rust's floating-point min/max
do not implement its NaN and signed-zero rules. A failed-first retained-tree regression found
that raw `+0` with a `-0` lower bound became `-0`, before any model or accessibility writeback.
The shared numeric clamp now propagates NaN and chooses ECMAScript's zero sign at each operation.
Its max-first/min-last order remains intact. Finite public property validation is unchanged.

`tests/slider_zero.rs` checks both zero signs against each domain edge, the actual numeric thumb
metadata and unchanged authored properties. Arrays still bypass scalar clamping, preserve their
zero signs and update the existing thumb nodes without remounting. A private regression covers
NaN arguments, infinite intermediates and inverted neighbouring bounds.

## Readable values and locale evidence

The published SDK `99dbb6b8776418bef8e82731a4f3b1bdb7f00515` adds independent
`semantic_value_text` / `SemanticsHandle::set_value_text` metadata. Native range controls can keep
their raw numeric value, range and actions while exposing readable value text. Clearing that
text is distinct from an explicitly empty string. This is the required accessibility seam;
it does not implement Slider locale/format by itself.

`reference/capture-slider-value-text.mjs` runs the unmodified installed official wrapper.
The frozen source-only oracle has 55 configurations in four Nova/Vega light/dark profiles:
220 scenes / 1,028 states. It covers scalar/array/empty values, signed zero, decimal/currency/unit
formatting, locale and numbering systems, precision/sign/rounding options and actual invalid
configuration errors. Live updates preserve input identity, raw f64 bits, submitted values,
focus and geometry, with no value-change callbacks from formatting.

The pinned source keeps format options in `useValueAsRef`, whose current value updates in a
layout effect. A prop-only render therefore reads the previous format options. The recorded
`format` phase can still expose the old text; `clear` can expose the preceding currency options.
Some initially unused invalid locales first throw when those previous options are consumed.
The recorder observes actual inputs and errors; it does not prevalidate unused options with
an independent formatter. Those results are preserved as source facts.

Native descriptions now share the complete typed number formatter with Progress. Set
`SliderState.locale` to `NumberLocale::from("de-DE")` or an ordered locale list;
the empty default uses the platform locale. `SliderState.format` is
`State<Option<NumberFormatOptions>>`, with the same public option types exported from `slider`.
For example:

```rust
use gfx_ui_shadcn::slider::{NumberFormatOptions, NumberStyle, SliderState};

let state = SliderState::default();
state.locale.set("en-US".into());
state.format.set(Some(NumberFormatOptions {
    style: NumberStyle::Currency,
    currency: Some("USD".into()),
    ..Default::default()
}));
```

`None` and `Some(NumberFormatOptions::default())` are distinct. Only two-value ranges get
default descriptions; explicit options also format scalars and other cardinalities. Preserve
the official start/end suffixes only for two values. Unused locale/options are not validated
when no rendered numeric input needs text. The public runtime accepts typed options; the
development-only JSON decoder is shared by number-format tests and native acceptance fixtures.

This fixes the missing runtime options path, rather than approximating currency/units with
component-local string concatenation. The shared formatter covers decimal, percent, currency,
units, notation, grouping, rounding and numbering systems; see [number-format.md](number-format.md)
and its official-data/browser differential oracles.

The native model commits the options reference once per dirty publication, after successfully
preparing that publication's reading from the previous reference. This preserves the pinned source's observable
format-only effect ordering above. Stable frames, per-thumb reads and failed readings do not
advance it again. A failed render cannot
silently commit options and recover just because the framework retries; reconfiguration resets the
error boundary with a validated candidate. Unchanged options are not cloned on every value tick.
Preparing locale/options and formatting numeric bits have separate retained caches. Formatting
publishes only readable semantics, without rebuilding thumbs, overwriting authored dimensions,
changing numeric/form values or emitting change/commit callbacks. Invalid replacement options
are rejected before retiring the committed configuration or its subscriptions.

A failed-first regression also found a live-cardinality error: an uncontrolled two-thumb template
can retain two physical inputs after its value becomes a one-element array. Base maps both to
logical index zero. Checking the raw scalar/array variant instead left the second input's
previous number behind. Native semantic, layout, keyboard, direct-input, direct-thumb and form
paths now share the live logical index. This is a root-cause correction: successful entries duplicate index zero for retained
single-value inputs, while the Root's raw scalar/array callback shape remains independent. A blank-track
nearest-thumb tie still uses its physical ordinal, as the pinned Control does.

`tests/slider_format.rs` replaces the old default-only matrix with all 55 official cases in all
four profiles: 1,004 valid states plus 24 expected source rejection states, with no skipped
format cases. It checks exact text, original IEEE-754 bits (including signed zero), successful
entries, retained input identity, numeric actions/limits, unchanged formatting geometry and
stable-frame behavior. Reconfiguration tests cover rejected options and retired source watchers.

[The new native format evidence](screenshots/slider-format/evidence.json) records the 49 valid
cases through initial, locale, format, clear and numeric-value updates in all four profiles.
Its checker requires every phase, exact text/bits/forms/focus and retained inputs, compares
source geometry within the documented 0.025px Taffy boundary, and requires identical native
PNG bytes through the first four formatting-only phases. The six cases with rejection phases
are covered by the complete native semantic matrix, not claimed as window/raster evidence.
This does not prove complete browser-raster, public Root ARIA/label, Field, motion or high-DPI
parity. Slider and the full port remain in progress.

The final [validation receipt](screenshots/slider-format/validation.json) binds 1,422 passing
workspace Release tests in 138 suites (five existing ignores), the independent source-installed
consumer compile/run, documentation, formatting and strict workspace/all-target Release Clippy.
Seventy-seven evidence-tool and eight official-reference tests pass; all 64 components / 387
runtime exports remain accounted for. The final executable completes all 196 windows / 980 states,
with maximum source geometry delta 0.015251px. Source and resource hashes cover the entire native
crate, and historical bundles retain their original bytes. Formal completion remains 5/64.

The [earlier default-only native report](screenshots/slider-value-text-native.json) remains
immutable evidence for its recorded source/executable combination: 60 windows / 120 states,
with a maximum geometry delta of 0.015236px. It is not relabelled as current explicit-format
coverage.

Earlier default-only validation checkpoint:

This checkpoint passes 1,179 workspace Release tests in 105 suites (five existing ignores),
including the independent copied-source consumer, plus documentation validation, formatting,
strict workspace/all-target Release Clippy and 18 Python acceptance-tool regressions. The complete
source inventory remains 64 components / 387 runtime exports, with five fully verified components.

The paint-checker unit tests previously coupled a historical native packet to a later source
oracle, so freshness rejection prevented the intended validation checks from running. They now
use explicitly synthetic coherent semantic packets for checker rejection tests. Historical
captures retain their original hashes; no old native evidence is relabelled as current.

The earlier signed-zero/readable-value foundation checkpoint passed 1,158 component workspace
Release tests in 104 suites, with five existing ignores,
including the independent copied-source consumer. Documentation tests, formatting and strict
workspace/all-target Release Clippy pass. The SDK's independent readable-value tests are
included in its separate 1,751-test Release gate.

```shell
node reference/capture-slider-value-text.mjs
cargo test --release --locked --features dx12 --test slider_zero
```

## Historical validation checkpoints

The following sections retain evidence and status at each recorded revision. Older statements
about source-install eligibility and test totals describe that checkpoint, not the current
installation contract above. Captures retain their original scope and unresolved differences.

## Recorded foundation validation

The release workspace suite passes 691 tests with the existing three ignores. Formatting and
strict all-target/workspace Clippy pass. The nine Slider numeric tests include the 5,659 independent
official cases and failed-first input-decoder, keyboard precision and finite-domain overflow
regressions. This checkpoint does not supply native Slider parts or prove a completed component.


## Retained native checkpoint

`Slider` builds its own native Root, Control, Track, Indicator and dynamic Thumb primitives. It
never reads or wraps gfx_components. A window-local model owns weak contexts and retires with the
native node even when a caller retains its Rust object. Only the host publishes controlled values;
canceled proposals cannot change the gesture index or its last accepted commit. Disabling in a
callback stops capture but still allows an accepted uncontrolled value, matching the source setter.

The independent browser fixture now checks 500 keyboard states and their complete callback order
against the native controller. A separate actual native-tree layout test checks every initial
Root/Control/Track/Indicator/Thumb box in all 100 official scenes, with the existing 0.025px browser
quantization tolerance. These are real retained native nodes and semantics, not GPU/window proof.

Those failed-first checks found an incorrect geometry clamp: the source clamps scalar values but
preserves out-of-domain array percentages. The native projection now keeps those authored array
positions. Additional failed-first regressions cover three reconfiguration boundaries: existing
thumbs retain their identity while observing the replacement theme, repeated configuration reuses
one owner-scoped pointer observer, and value publications preserve custom track dimensions instead
of re-applying recipe layout.

Native thumb identities follow physical ordinal, not sorted value. Dynamic array length changes
retain surviving nodes, and stable frames neither rebuild the tree nor duplicate the entire values
array for every thumb. The pointer observer is active only for captured gestures and supplies real
window moves before the framework drag threshold; framework capture still owns cancellation.
Layout projection and input mapping use measured native control/thumbnail extents and transforms.

Remaining gates include actual-window pointer/focus/capture and source callback comparison, full
form/Field integration and hidden HTML-range step projection, value text and locale formatting,
large hover targets, source motion/shadow/raster/high-DPI fidelity, and arbitrary composition.
The component remains in_progress with no native_module/source-install eligibility until those
acceptance gates are addressed. No expected browser data or comparator exception was introduced.

This retained-native checkpoint passes 705 workspace release tests, with 3 existing ignores,
plus formatting and strict all-target/workspace Clippy. The seven official reference tests, export
check and audit also pass; zero components are marked fully verified.

## Native measurement and window acceptance

`examples/sliders.rs` opens an actual native window and repeats the source keyboard, track,
five-move thumb drag, independent direction changes, resize, disabled and external-value actions.
`tools/compare_sliders.py` validates every recorded operation and source hash. It compares geometry
with the existing 0.025px browser quantization tolerance and compares numeric semantics, controlled
properties and the complete callback sequence exactly. Its result deliberately says
`full_component_parity: false`: form/reset, hidden-input sanitization, locale, paint/motion and
high-DPI acceptance are separate gates. The native fixture retains its own resize state producer;
a borrowed temporary derived state is not an owned reactive producer.

The first complete native matrix exposed an observation error in the earlier byte-frozen browser
recorder: Base UI 1.6 uses `data-orientation="vertical"`, but that recorder tested for an absent
`data-vertical` attribute. It reported horizontal state and clicked horizontally while the source
was laid out vertically. The earlier recorder and `slider-browser.json` remain unchanged for their
existing numeric/initial-box evidence. `reference/capture-slider-window.mjs` independently records
all 100 source scenes / 1,400 states using the actual attribute for both observation and pointer
coordinates. `slider-window-browser.json` records all source hashes and the previous oracle's hash;
the native window comparator uses this corrected evidence. This repairs the evidence boundary,
not an exception that accepts a component failure.

The separate `capture-slider-projection.mjs` oracle records 20 source scenes / 140 states for
resize, cardinality, orientation, scale, CSS/behavior direction and zero-size mount transitions.
The failed-first retained native regression originally found 208 geometry/visibility differences.
Thumbs now retain their own measured inset percentage and their value-percentage effect key.
In the pinned source, an initially mounted thumb's effect observes an unset parent ref and
registers no ResizeObserver; the post-mount microtask measures once, then only that thumb's changed
value percentage refreshes its measurement. Pure size/orientation changes preserve this initial
thumb's cache. Later-born thumbs have a different observer lifetime, documented below.
Indicator endpoints are retained independently: removing an unchanged last thumb does not update
its old endpoint. Empty/scalar ranges and invalid negative CSS sizes retain their source behavior.
This is component measurement ownership, not a Taffy patch or a translation for an upstream layout
bug. The 140-state regression passes without changing its recorded expected values.

Source `visibility: hidden` retains measurable boxes. Native measurement-hidden parts keep their
layout and gate paint through component opacity; hidden numeric thumbs additionally leave the
semantic and focus projections and reject pointer hits. Using Core's conditional `visible(false)`
would remove their layout, producing zero measurements when they later become visible. The source
zero-size/value-change cases cover this root cause, including independent endpoint updates.

The window matrix also found a distinct overlapping-maxima bug. The source rewinds to the first
maximal thumb only for a direct thumb press; a track click preserves the nearest physical thumb,
including its last-wins distance tie. Applying that rewind to both paths incorrectly changed
[100,100] to [60,100] rather than [60,60]. A failed-first controller regression covers both paths;
the native press path now preserves that distinction.

A zero-length indicator followed by disabled opacity exposed a Tileink execution-plan bug: adding
a new opacity/mask root around existing empty layers retained their old batches alongside the new
ones. Tileink PR #63 fixes the root insertion eligibility and recompiles the affected hierarchy;
it does not suppress missing-owner errors or omit drawings. Its regression covers direct/grouped
reparenting, opacity/mask wrappers and the first subsequent child. All 1,712 SVG renderings are
pixel-identical before/after, and the previously crashing native sequence completes. The fix is
merged in Tileink main at `06d9be0a720e22007d645ec7b0dfef852bcd395b`.

```shell
node reference/capture-slider-projection.mjs
node reference/capture-slider-window.mjs
cargo test --release --locked --features dx12 --lib slider -- --test-threads=1
cargo build --release --locked --features dx12 --example sliders
# Run the example for every Nova/Vega, light/dark and slider-cases.json case with
# SHADCN_CAPTURE=1, SHADCN_STYLE, SHADCN_MODE and SHADCN_SLIDER_CASE, then:
python tools/compare_sliders.py
```

The library remains in_progress and is not source-installable until its remaining form,
accessibility, interaction/composition and raster/motion gates are completed.

This window checkpoint uses the published Core `d4f4d4348326eab77979ac11657c86c8a600a8d7`
and Tileink main revisions through ordinary Git dependencies, with no local dependency override.
Only `gfx_ui`, its macros and Tileink changed in the lockfile; official Cosmic Text and Taffy
remain unchanged. All 100 actual native scenes / 1,300 recorded operations have zero differences
in the comparator's explicitly bounded scope. The workspace release suite passes 708 tests with
three existing ignores; formatting, strict all-target/workspace Clippy, seven reference tests,
export checking and the incomplete-port audit pass. This does not establish complete paint,
form/reset, locale, arbitrary composition or high-DPI parity, and does not mark Slider verified.

Representative unscaled captures from that exact window run:

![Native Nova light, after resize](screenshots/slider-native-nova-light-range-resize.png)
![Official Nova light, after resize](screenshots/slider-browser-nova-light-range-resize.png)
![Native Vega dark, vertical drag](screenshots/slider-native-vega-dark-vertical-drag.png)
![Official Vega dark, vertical drag](screenshots/slider-browser-vega-dark-vertical-drag.png)

## Live property number identity

The independent `capture-slider-identity.mjs` fixture adds 12 source scenes / 84 states that
publish negative/positive zero through real controlled Root properties before and after resizing.
It checks ordinary arrays, repeated zero thumbs and scalar values; the browser bridge records
that the sign survives serialization. The first retained native run found 140 geometry differences,
including a 1.5px missing refresh after narrowing a Nova slider.

The cause was two uses of numeric `PartialEq` at property boundaries: `SliderState::set_value`
suppressed the publication, and the model's snapshot cache also suppressed a direct host
publication. Property/effect identity now preserves signed zeros through publication, snapshots,
retained configuration and thumb readings. User proposals still use ordinary numeric equality,
matching the source setter; a zero-sign publication does not invent a change/commit callback.
Scalar normalization stays independent, so changing a raw scalar sign does not refresh a source
thumb whose clamped percentage is unchanged. Shared number-identity helpers remove the prior
independent effect-key comparison. These changes fix the publication/cache causes without changing
Taffy or translating rendered coordinates.

The two focused model regressions failed first; the full 84-state native comparison now passes.
The ordinary 100-scene / 1,300-operation window matrix remains at zero recorded-scope differences.
The identity checkpoint passes 711 workspace release tests, with three existing ignores,
plus formatting and strict all-target/workspace Clippy. All earlier source oracles remain
unchanged; the new identity oracle is hash-verified alongside them.


## Native form projection (in progress)

The root's raw authored/proposal value is not its submitted value. The pinned SliderThumb renders
an HTML range input. Each physical thumb therefore contributes a separately sanitized value,
clamped to the range and rounded to its allowed step. A scalar/default wrapper template renders
two physical thumbs and therefore two repeated-name entries; an array default retains its own
template count even if a later proposal is scalar. Entries use physical document order, and
disabled or nameless controls contribute no successful entries. An empty array creates no inputs. Required/read-only are not range constraints.

`SliderContext::form_snapshot` reads those values without changing the root or dispatching callbacks.
`FormContext::bind` associates the real Slider with a form, independently of its layout parent.
The adapter follows retained reconfiguration, live scale/disabled changes, name changes and owner
transfer. Range does not block implicit text submission. Like the recorded controlled nested inputs,
its adapter deliberately has no reset-to-initial callback: native form reset must not overwrite the
current Slider state. The complete actual-window form sequence below now proves this behavior;
invalid-control submission focus and Field integration remain separate required gates.

The finite decimal boundary follows the browser input implementation, separately from Base UI's
proposal arithmetic. It retains an 18-digit coefficient during operations and the browser's range
number serialization. Parsing starts with ECMAScript number formatting (`ryu-js`), including the
fractional-leading-zero precision budget. Constraint validation reparses the actual serialized input,
so an extreme minimum rounded down during serialization can be underflowing instead of silently
being declared valid. The Form host now has typed RangeUnderflow/RangeOverflow/StepMismatch errors.
Arithmetic attribution is retained in `licenses/chromium-decimal.txt`.

Primary references: [HTML range state](https://html.spec.whatwg.org/multipage/input.html#range-state-(type=range)),
[Chromium finite Decimal](https://chromium.googlesource.com/chromium/src/+/HEAD/third_party/blink/renderer/platform/wtf/decimal.cc),
source blob `39f5a2ede8adae0550e70b1bd913a7d205abb207`.
This is a targeted native input-value implementation, not a browser runtime.

Evidence at this checkpoint:

- `reference/capture-slider-range.mjs` independently creates 2,052 actual browser range inputs,
  covering boundary ties, decimal bases, off-grid maxima and exponents -320 through 300. Exact
  serialized values and all three range/step validity flags match the native projection.
- `reference/capture-slider-form.mjs` records 34 actual official Nova/Vega scenes / 374 states,
  including enabled reset, rename, disable, owner transfer and live step changes. Hashes bind the
  source components, installed Base UI, scene and recorder. These are source expectations.
- `tests/slider_form.rs` constructs real native Slider/Form widgets, matches all 34 **initial**
  source form states and checks later native binding/constraint/reconfiguration/lifetime edges.
  `examples/slider_forms.rs` separately drives real platform keys, the actual Reset button, live
  native Form association and step changes across all 34 scenes / 374 states. The independent
  comparator finds zero differences for entries/constraints, sanitized values, raw numeric thumb
  semantics, controlled state and every change/commit/reset callback. The source snapshot alone
  is not used as native evidence.
- A separate regression first reproduced rejected dynamic factories replacing a committed Slider's
  state/callback configuration. `Model::validate` now checks candidate ownership before any mutation.
  This fixes the configuration root cause, rather than hiding changed entries at submission time.

Reproduce that window acceptance with:

```shell
node reference/capture-slider-form.mjs
cargo build --release --locked --features dx12 --example slider_forms
python tools/capture_slider_forms.py --exe <target>/release/examples/slider_forms.exe
```

The runner deletes only its own per-scene report before launching that native binary and requires
all 34 unique scenes, all 374 phases and the exact reference hash. The comparator checks the live
reports and source hashes without value exceptions. Its deliberately corrupted-report check must
fail, so a green report is not just a successful process exit. The bounded permanent report is
[saved here](screenshots/slider-native-forms.json). The representative unscaled image pairs cover
initial and reset states in Nova/Vega:

![Native Nova form after reset](screenshots/slider-native-forms-nova-reset.png)
![Official Nova form after reset](screenshots/slider-browser-forms-nova-reset.png)
![Native Vega form after reset](screenshots/slider-native-forms-vega-reset.png)
![Official Vega form after reset](screenshots/slider-browser-forms-vega-reset.png)

Slider remains in progress and not source-installable. Invalid submission focus, Field/screen-reader
integration, locale/value-text, composition, paint/motion and high-DPI gates remain; this checkpoint
does not promote the component or change the official text/layout dependency policy.


The final form checkpoint passes 717 workspace Release tests with three existing ignores,
formatting and strict all-target/workspace Clippy. The freshly built native binary repeats all
34 form scenes / 374 states with zero recorded-scope differences after the final module cleanup;
seven reference tests, all 64 components / 387 export declarations and the incomplete-port audit
also pass. Official Taffy/Cosmic Text/Core/Tileink pins remain unchanged; only `ryu-js` is newly
required for the independent ECMAScript numeric-string boundary.


## Later-mounted thumb observation

Initial and later-born thumbs do not share the same measurement lifetime in the pinned source.
The initial effects run before the parent control ref is assigned; a thumb added after that commit
finds an existing control and registers ResizeObserver for its own and the control's content box.
An unconditional initial-thumb cache therefore preserves the first-mount cases but leaves appended
or remounted thumbs stale after resize. It can also keep a later thumb hidden forever when a
zero-width control becomes nonzero.

`reference/capture-slider-lifecycle.mjs` independently records 24 Nova/Vega light/dark scenes /
176 states: initially empty controls, append/remount/grow/shrink, width changes, orientation changes
and initially zero-sized controls with both old and new thumbs. The failed-first retained native
regression found 248 position/visibility differences. There were no Root/Control/Track box errors,
and no initial/add/grow-phase errors, isolating the observer lifetime rather than layout size or
incorrect part reuse.

The root now records when its configured control has committed layout. Each new physical part
captures whether its birth occurs after that point. Only those later parts also compare actual
observed content-box sizes when updating their cached inset position. Initial parts retain their
value-percentage effect keys. Remounting gives a new observation lifetime; surviving parts keep
their existing one. Indicator endpoints still change only when the corresponding source thumb
would measure. This fixes the lifetime root cause without rebuilding indicators or changing Taffy.
Content-box observation uses the current official layout sizes with border/padding/scrollbar
subtracted; measured positions still use the control and thumb boxes, as the source does.

The focused native comparison now matches all 176 states. `examples/slider_lifecycle.rs` separately
publishes those authored changes through real native commands and reads actual window node boxes,
visible numeric semantics and indicator geometry. Its full 24-scene / 176-state comparator also
reports zero recorded-scope differences; the formal final run and representative image pairs are
recorded with the checkpoint after verification. This is additional scoped evidence, not whole
Slider completion.

```shell
node reference/capture-slider-lifecycle.mjs
cargo build --release --locked --features dx12 --example slider_lifecycle
python tools/capture_slider_lifecycle.py --exe <target>/release/examples/slider_lifecycle.exe
```

The native matrix runners share stale-report rejection, scoped file cleanup, exact executable
hash checks and full-scene comparison through `tools/native_capture.py`. Their component-specific
entry points and comparison scopes remain separate. A discovered checker bug is also covered by
two failed-first CLI regression tests: the legacy default Slider report glob matched the new
form/lifecycle report names and could even count a foreign packet as a missing interaction scene.
It now derives exact report paths from the official scene identities. This is an evidence-selection
fix, not an exception in geometry comparison. `tools/test_compare_sliders.py` uses deliberately
synthetic packets only to isolate filename discovery; those tests are not component fidelity
proof. Real native acceptance remains the independent window runs.


The completed lifecycle checkpoint passes 718 workspace Release tests with three existing ignores,
formatting and strict all-target/workspace Clippy. Two CLI discovery regressions and seven reference
tests also pass. The final native lifecycle run matches all 24 scenes / 176 states; the same built
implementation also repeats the original 100 scenes / 1,300 interaction states and all 34 scenes /
374 form states with zero recorded-scope differences. After cleaning screenshot metadata, the full
32-test Slider library slice and fresh 24-scene native run were repeated; declared source frames now
exist, and uncaptured phases explicitly have no image. The legacy default no-argument comparator
also passes with all three report families present. Official dependencies remain unchanged.

The bounded [native lifecycle report](screenshots/slider-native-lifecycle.json) retains the exact
source and executable hashes. Representative actual-size captures:

![Native Nova later-born thumbs after narrowing](screenshots/slider-native-lifecycle-nova-light.png)
![Official Nova later-born thumbs after narrowing](screenshots/slider-browser-lifecycle-nova-light.png)
![Native Vega initially-zero mixed lifetimes after widening](screenshots/slider-native-lifecycle-vega-dark.png)
![Official Vega initially-zero mixed lifetimes after widening](screenshots/slider-browser-lifecycle-vega-dark.png)

Slider and the complete port remain in progress. This checkpoint does not cover locale/value-text,
invalid form-submission focus, full Field integration, arbitrary composition/paint, focus-visible/
active-thumb stacking, other alignment modes, animation or high-DPI acceptance.


## Native focus layers and expanded pointer coverage

The pinned Thumb puts its numeric input inside a styled outer div. Focus changes the div's
z-index: a range's active logical thumb is at 2, its last-used thumb remains at 1 after blur,
and the other thumbs retain authored order. Scalar wrappers can contain two physical thumbs
that both address logical index zero; their equal priorities must preserve physical painter
order. Focus state is independent of the pointer gesture's active index and survives ordinary
value changes. Reordering the actual children would incorrectly reorder Tab and semantics.

`native/layers.rs` projects that source state through Core's existing
`DynChildren.foreground_children`. Only paint/hit order changes; surviving IDs, layout and the
semantic/Tab projection remain unchanged. The projection retains a safe last-used logical
index across cardinality edits and clears active priority when disabled. No Core modification
or new z-index abstraction is required.

Nova also has a `::after` pseudo-element with an 8px negative inset. Omitting it made a press
just outside the painted circle become a track jump: the failing overlapping-thumb native
repro changed 50 to 47. A transparent, semantics-excluded native child now represents the
actual pseudo-element. It uses ordinary framework layout/hit traversal, preserving inherited
clips and transforms and the unmodified pointer coordinates needed for the drag offset.
It changes neither the thumb's measured size nor its numeric semantic bounds. Vega has no
such pseudo-element; live style changes remove/reinstate its hit coverage.

The real window sequence independently exposed retained focus after disabling a range.
Revoking Core's focus capability deliberately preserves a raw-input owner; HTML-disabled range
inputs instead blur. Thumb now queues an ordinary clear-focus transaction only when it still
owns committed focus and becomes disabled/measurement-hidden. It keeps the outer surface
hoverable, matching the source div, instead of disabling the entire native subtree.

`reference/capture-slider-paint.mjs` records 20 independent official scenes / 400 states,
covering Nova/Vega, light/dark, distinct/overlapping/triple/scalar thumbs and disabled state.
It observes real focus, computed paint, hit-test topmost elements and captures actual images.
`examples/slider_paint.rs` drives the same native platform focus, Tab, arrow, outer/overlap
press, drag, disable and enable operations. Its comparator's explicit scope is control/thumb
geometry, numeric semantics and committed focus. Actual images are retained separately for
visual review; this numeric/focus comparison does **not** prove complete color, shadow,
transition or high-DPI fidelity.

The initial Nova overlap scene had 72 differences. Adding only the pseudo-element reduced
this to 36; focus layers then removed all interaction/geometry differences. The complete
matrix isolated 12 disabled-focus differences, which the clear-focus transaction resolves.
Three native regression tests cover hit coordinates/bounds, clipping/live style and retained
paint order without semantic/identity changes. The checker also rejects changed focus/value/
geometry, duplicate or incomplete scenes and stale source hashes; its failed-first NaN test
prevents non-finite geometry from slipping through an ordinary tolerance comparison.

One source detail is intentionally preserved: keyboard focus belongs to the nested input,
while the pinned wrapper's `focus-visible:ring-*` class belongs to the outer div. In the
recorded keyboard states the input matches `:focus-visible` and the div does not. Native
focus therefore changes priority without inventing a keyboard ring absent from actual source
paint. Hover/active CSS and complete transition acceptance remain separate paint gates.

```shell
node reference/capture-slider-paint.mjs
cargo build --release --locked --features dx12 --example slider_paint
python tools/capture_slider_paint.py --exe <target>/release/examples/slider_paint.exe
python -m unittest discover -s tools -p test_compare_slider_paint.py
```

The shared animation integration requirements are recorded in [motion-integration.md](motion-integration.md).
Slider remains in progress, with no source-install eligibility or whole-component promotion.


This focus/hit checkpoint passes 721 workspace Release tests (three existing ignores),
formatting and strict all-target/workspace Clippy. Seven reference tests, all 64/387 exports,
the incomplete-port audit and five evidence-checker tests also pass. The current actual
native focus matrix matches all 20 scenes / 400 states with zero differences in its bounded
scope. [The aggregate](screenshots/slider-native-paint.json) retains the exact reference and
native executable hashes; [one complete real packet](screenshots/slider-native-paint-overlap.json)
is retained for checker regressions and selected framebuffer images.

![Native Nova expanded hover](screenshots/slider-native-paint-overlap-hover-outer.png)
![Official Nova expanded hover](screenshots/slider-browser-paint-overlap-hover-outer.png)
![Native Nova after Tab](screenshots/slider-native-paint-overlap-tab-first.png)
![Official Nova after Tab](screenshots/slider-browser-paint-overlap-tab-first.png)


The final freshly linked implementation also repeats all 100 original interaction scenes /
1,300 states, 34 form scenes / 374 states and 24 later-mount scenes / 176 states with zero
recorded-scope differences. The [interaction report](screenshots/slider-native-interaction-focus-checkpoint.json),
[form report](screenshots/slider-native-forms.json) and
[lifecycle report](screenshots/slider-native-lifecycle.json) retain this checkpoint's results.
The unscaled Nova expanded-hover and keyboard-focus image pairs were inspected directly.
This completes the focus/hit checkpoint; the remaining Slider gates and the complete port stay active.

## Native button transactions and settled paint

The independent `capture-slider-press.mjs` oracle records the actual pinned browser component
across first/last button releases, outside presses, Right/Middle presses, capture and disabled
input states. It retains 20 Nova/Vega and light/dark scenes / 660 states with real framebuffers.
The numeric/focus/geometry comparator and the outside-ring pixel comparator have separate scopes;
a green semantic report cannot substitute for raster acceptance.

The input adapter consumes published Core `2fe48ec3709d995431abbbb61cbadfea28329c0e`, including
the window-level button observation contract introduced in `a8e183d9`. A Left MouseDown while
Right is already held is not a first-button PointerDown. A Left MouseUp while Right remains held
does not commit the value gesture. Only a final real release commits; cancellation cleans up
without manufacturing a commit. This fixes the actual input seam rather than maintaining another
window button list inside each component. Core moves borrow the observed button slice.

Physical press paint, numeric focus, the logical value gesture and capture hover have different
lifetimes. Retained thumb parts own their physical hover/press state; the first held button names
the physical press origin. Core's resolved hit/ancestry determines the actual target, including
expanded Nova pseudo-element coverage and frontmost overlap layers. Re-sending an unchanged
native/automation coordinate does not manufacture physical capture motion or a value proposal.
When hover observation starts after an outside first button, it starts at that new press position,
not an older position observed before the component owned the interaction.

Core coalesces post-layout hover reconciliation after uncaptured input changes hit geometry.
This includes a remaining Right-only value gesture: the value can keep moving while ordinary
hover resumes. It retains primary draggable capture's existing hover policy. Reconciliation emits
only hover/out; it does not dispatch another move/drag, recompute a value proposal or rearrange
layout/semantic order. Native Core regressions cover move/wheel geometry changes and preservation
of primary capture until release.

A non-primary press can blur a still-owned numeric input even on blank space. The layout guard
never clears another control's committed focus. The deferred clear must request its own native
frame: it is not a bound paint property, so waiting for a screenshot or unrelated state change
would hide a missing wake-up. Its regression failed first before the queue explicitly invalidated
the window. Reconfiguration keeps both owner-scoped observer registrations instead of accumulating
listeners; owner/window removal retires their callback resources.

Thumb anatomy separates the transparent measured group, numeric input, styled visual surface and
Nova hit child. Only the numeric input becomes disabled/focusable/semantic; the outer div remains
hoverable as in the actual source. The visual's border content box and the measured outer box stay
distinct. Vega applies both `shadow-sm` layers, including the second layer's negative spread.
The settled ring follows actual hover/physical press and does not invent a keyboard ring absent
from the pinned outer div.

Pixel validation samples actual native/source framebuffers with a two-level RGB rounding allowance.
It rejects stale sources, duplicate/incomplete packets, wrong extents and reused source images;
synthetic tool tests validate those checks and are never component evidence. The real checker still
reports unresolved opacity/paint differences. In particular, disabled Control opacity currently
clips descendant thumb/ring paint to the Control's four/six-pixel surface; the bound ring width
alone is therefore not proof of output. That is a rendering/group-bounds issue to fix below the
component, without inflating its layout or semantic box. Complete shadows, transitions, high DPI,
locale/value text, invalid-submit focus and full Field integration remain separate gates.

```shell
node reference/capture-slider-press.mjs
cargo build --release --locked --features dx12 --example slider_paint
python tools/capture_slider_press.py --exe <target>/release/examples/slider_paint.exe
# Pixel tooling requires the capture Python environment with Pillow.
python -m unittest discover -s tools -p test_slider_pixels.py
```

Slider remains in progress and is not eligible for source installation.

This button/paint checkpoint passes 724 workspace Release tests (three existing ignores),
formatting and strict workspace/all-target Release Clippy. Seven reference/export checks retain
all 64 components / 387 runtime exports. Six comparison-tool regressions and four pixel-tool
regressions pass; the failed-first numeric checker test also closes a legacy NaN tolerance hole.

The freshly linked implementation matches all 20 press scenes / 660 states, the original
20 focus/overlap scenes / 400 states, all 100 interaction scenes / 1,300 states, 34 form scenes /
374 states and 24 later-mount scenes / 176 states in their explicitly recorded scopes. The
[press report](screenshots/slider-native-press.json),
[one real packet](screenshots/slider-native-press-range.json),
[interaction report](screenshots/slider-native-interaction-buttons-checkpoint.json),
[focus report](screenshots/slider-native-paint.json),
[form report](screenshots/slider-native-forms.json) and
[lifecycle report](screenshots/slider-native-lifecycle.json) retain source/executable identity.
These 2,910 scoped states do not establish complete component parity.

The real [pixel report](screenshots/slider-native-press-pixels.json) deliberately remains red:
327 of 4,356 sampled pixels differ. Three hundred belong to disabled opacity/clipping states;
the remaining 27 are three-level RGB shadow differences in the light Vega triple-thumb scene.
The RGB tolerance stays at two. The actual unscaled framebuffers below show the matching
Right-only move and the unresolved disabled-group clipping. No layout/semantic-box inflation or
source-image reuse is used to hide the rendering defect.

![Native Right-only move](screenshots/slider-native-press-nova-light-range-captured-move.png)
![Official Right-only move](screenshots/slider-browser-press-nova-light-range-captured-move.png)
![Native Vega unchanged-coordinate press](screenshots/slider-native-press-vega-light-range-mixed-right.png)
![Official Vega unchanged-coordinate press](screenshots/slider-browser-press-vega-light-range-mixed-right.png)
![Native disabled opacity clipping](screenshots/slider-native-press-nova-light-range-disabled-press.png)
![Official disabled thumb](screenshots/slider-browser-press-nova-light-range-disabled-press.png)

The complete Slider and complete registry port remain in progress; no entry is promoted by
these bounded input and settled-paint checks.


## Native subtree opacity checkpoint — 2026-11-04

The private port now pins published Core `afb0c35829ab23f19416a9b568af40c612235b04`
and Tileink `7660d7a6c900b8bcd1668e92f274acda7fea63ff`. Rect and Callout fade their
complete descendant paint through an unmasked opacity group. The Control's four/six-pixel
layout is preserved; larger thumbs, rings, text and shadows remain visible without an implicit
layout-sized clip. Explicit clips and backdrop sampling keep their own boundaries.

A second failed-first regression caught an empty retained layer shell replacing the actual
subtree output domain during parameter patches. Consecutive alpha changes could then leave
old pixels. The published materializer resolves the installed subtree for damage, spatial
output and structural ordering. Unmasked groups retain one source surface, allocate no mask,
and preserve unaffected tiles during partial updates. This fixes the rendering causes rather
than changing Slider layout, paint colors or source parameters.

Core passes 1,409 Release tests (one existing ignore), formatting and strict all-target Release
Clippy. Tileink passes 1,036 ordinary Release tests; 51 actual DX12 renderer tests and the new
DX12/Vulkan matrices cover overlapping children, local filters, nested groups, partial cached
updates, movement and explicit clipping. All 1,712 native SVG images match an unmodified build
on the same host byte for byte. Stored repository PNG differences reproduce on that unchanged
build; no reference PNG is updated. The public
[SVG comparison record](https://github.com/Jianqoq/tileink/blob/7660d7a6c900b8bcd1668e92f274acda7fea63ff/docs/native/opacity-groups-svg-check.json)
records that separate baseline.

The freshly linked private implementation passes 724 workspace Release tests (three existing
ignores), formatting and strict workspace/all-target Release Clippy. All 64 pinned components /
387 exports retain their source integrity. Six numeric/evidence checker regressions and four
pixel-checker regressions also pass.

Actual native acceptance repeats all 2,910 states against the independent official captures:
20 press scenes / 660 states, 20 focus/overlap scenes / 400 states, 34 form scenes / 374 states,
24 late-mount scenes / 176 states and 100 interaction scenes / 1,300 states, with zero differences
in their recorded scopes. The [press](screenshots/slider-native-opacity-press.json),
[focus](screenshots/slider-native-opacity-paint.json),
[form](screenshots/slider-native-opacity-forms.json),
[lifecycle](screenshots/slider-native-opacity-lifecycle.json) and
[interaction](screenshots/slider-native-opacity-interaction.json) reports retain the exact
source and executable identities. A [complete representative packet](screenshots/slider-native-opacity-range.json)
retains the phase data; the selected real framebuffers below are copied unchanged.

The [pixel comparison](screenshots/slider-native-opacity-pixels.json) removes all 300 disabled
clipping mismatches from the prior checkpoint. Of 4,356 samples, 27 mismatches remain, all in
three coincident light Vega thumbs during three phases: the source is white and native shadow
tails are three RGB levels darker. The tolerance remains two. This narrow ring-interior check
still does not prove complete shadow/raster, motion, high-DPI, locale/value text, invalid-submit
focus or full Field integration. Slider remains in progress and is not source-install eligible.

![Native disabled subtree after the opacity fix](screenshots/slider-native-opacity-disabled.png)
![Official disabled subtree](screenshots/slider-browser-opacity-disabled.png)
![Native coincident Vega thumbs — remaining shadow samples](screenshots/slider-native-opacity-vega-three.png)
![Official coincident Vega thumbs](screenshots/slider-browser-opacity-vega-three.png)

The original library retirement and complete registry migration remain active. This checkpoint
does not promote a whole component or claim full port completion.


## Shadow alpha precision checkpoint — 2026-11-04

Vega's two CSS `shadow-sm` layers author black at alpha `0.1`. Encoding that value
in `Color` first rounded it to `26/255` (`0.101960786`), changing the parameter
before compositing. The component now keeps opaque black and passes the authored
float through `RectShadow::strength(0.1)`. This fixes parameter precision at the
binding, without changing Core/Tileink, blur order, sigma, offset, spread or layout.
The failed-first regression explicitly rejects the former rounded alpha; the native
binding test still checks both independent layers and live Vega/Nova updates.

The fresh [native press matrix](screenshots/slider-native-shadow-alpha-press.json)
repeats all 20 scenes / 660 states with zero differences in its recorded scope.
The [pixel comparison](screenshots/slider-native-shadow-alpha-pixels.json) still
reports the same 27 light Vega coincident-thumb shadow samples out of 4,356.
Preserving authored alpha does not resolve that separate raster difference. The
two-level RGB tolerance and independent source captures stay intact. The workspace
passes 725 Release tests (three existing ignores), formatting and strict
workspace/all-target Release Clippy. All 64 components / 387 source exports remain
intact. Slider remains in progress and is not eligible for source installation.


## Field and invalid-submission source oracle — 2026-11-04

`reference/capture-slider-field.mjs` records 48 actual official Nova/Vega, light/dark
scenes / 432 states. Its pinned Field/Slider page covers direct labels targeting the
non-labelable Root, a wrapping FieldLabel, scalar/range/single/empty templates,
disabled Root versus native disabled fieldset, exact serialized range underflow,
live label text, submit focus and `noValidate`. Labels receive real mouse coordinates:
Playwright's label actionability guard otherwise refuses to click a label with a
disabled associated input, hiding the very native behavior under investigation.

The independent browser evidence shows that a direct label targeting Slider's div
does not label/focus a nested range. A wrapping label associates only the first
physical input, even when the wrapper renders two inputs for a scalar default.
Disabled fieldset inheritance disables the nested HTML inputs without changing the
Root's authored disabled flag. Invalid range submission focuses the first invalid
input; `noValidate` permits submission and leaves focus on its submit button.
These are recorded source facts, not claims that all native Field interactions pass.

A real-pointer follow-up to `fieldset-disabled-wrapped` also clicked Control at 80%
width and half-height. The pinned source changed `[20,70]` to `[20,81]` and emitted
track-press change/commit while its inherited-disabled inputs remained unfocusable
and absent from FormData. The same click with Root disabled emitted no proposal.
The native implementation must preserve these distinct availability sources instead
of merging inherited input disablement into the div Control's disabled state.

The first failed-first native comparison found Root was `Generic` instead of the
source's `Group`. Root now publishes the explicit non-focusable grouping role while
its numeric inputs retain their separate focus and semantics. The regression uses
all 48 source configurations, including disabled and empty sliders; it fixes the
component's missing semantic role, without changing layout or the renderer.
Full native Field association, inherited fieldset availability and the complete
432-state focus/submission matrix remain required acceptance work.

The root-role checkpoint passes 726 workspace Release tests (3 existing ignores),
formatting and strict workspace/all-target Release Clippy. The fresh
[native press report](screenshots/slider-native-field-root-press.json) repeats 20
scenes / 660 states with zero differences in its recorded scope. The pixel rerun
still has the same 27 remaining shadow samples out of 4,356; no tolerance or
expected source image changes. The 432 Field/form source states above remain an
independent oracle awaiting complete native interaction acceptance.


## Native fieldset input propagation — 2026-11-04

A failed-first native comparison showed that disabling a containing FieldSet still
returned both range entries and allowed validation: the old parent interaction gate
affected hit/focus capability but never the input's successful-entry/constraint state.
`SliderSnapshot` now separates authored `disabled` from effective `input_disabled`.
Numeric semantics, focus targets and form projection use the latter; opacity,
pointer proposals and gesture cancellation continue using the Root's own flag.
The caller's SliderState is never rewritten to impersonate inherited HTML state.

A window-local fieldset scope reuses the existing nonvisual provider machinery.
Only FieldSet content provides its combined own/outer disability. Its first legend
inherits an outer fieldset, but skips its own FieldSet's content scope. Live source
changes propagate to range snapshots immediately, including submission before the
next frame. Topology refresh remains keyed to structure/context revisions, and all
memberships/subscriptions retire with their native owner/window.

The native projection test now compares all 48 official Field scenes / 432 states
for entries, validity, validation participation and effective input disablement.
Separate regressions cover first-legend exceptions under nested disabled fieldsets,
source replacement, repeated disable/enable, immediate reads and preservation of
raw values and authored flags. The Field source oracle joins the hash-integrity
regression alongside the existing source matrices.


Two additional failed-first regressions caught public disability notifications being
emitted before descendant input state and the legacy gate were updated. A callback
could read the previous FormData or re-enable its source only to have an older outer
callback disable it again. FieldSet now updates internal capabilities/input state
before publishing its public context signal, with no writes after that notification.
This fixes publication ordering and reentrancy rather than delaying a form read.
Descendant notifications are application callbacks too: separate
failed-first tests reverse the ancestor or replace its source while propagation is
running. Before final publication the emitter now checks both its binding lifetime
and current combined value, so a superseded callback cannot restore its old state.

This completes the range-input propagation seam, not the complete Field UI gate.
The old whole-subtree interaction gates in FieldSet/Field/FieldLabel still need to
be replaced with participation by native controls; they must not be silently removed
before all native input kinds have their own participation. Input, Textarea and Button
now do (see the native FieldSet checkpoint in forms.md). The remaining native
control kinds, label association, physical track/label interactions, detached portal boundaries and the full 432-state native
window sequence remain required work. No registry entry is promoted by this slice.

The fieldset propagation checkpoint passes 733 workspace Release tests (3 existing
ignores, 68 suites), formatting and strict workspace/all-target Release Clippy.
The fresh [native form report](screenshots/slider-native-fieldset-forms.json) repeats
all 34 ordinary form scenes / 374 states with zero differences in its recorded
scope. The 48-scene / 432-state new fieldset projection is a native semantic test;
it does not replace the still-required physical Field/label/track window sequence.


## Label association

The Root remains a nonlabelable group. An implicit Label focuses the first
nested range input in source order, without proposing a value change.
[Specialized native controls](label.md#specialized-native-controls)

## Public Root native platform follow-up

[Platform names and descriptions](slider-platform.md) binds the common SDK correction,
actual Windows UIA observations and the separate raw-metadata window matrix. It retains
repeated HTML IDREF differences and does not close the complete Slider parity gate.


## Initial-hidden recovery in the full candidate

[Integrated visibility recovery](slider-visibility-integration.md) reconciles the
App-accepted invalid-cache correction with the newer alignment and Root metadata
APIs. Original source defect captures and separate measured references remain
independent; finite caches and controlled values retain their original contracts.


## Direction scope for composed parts

Base UI 1.6.0 resolves pointer direction at Slider Control. Each Thumb independently
uses its nearest direction for horizontal keyboard steps and its half-width centering
translation. CSS inline direction chooses the positioning edge separately. The pinned
shadcn wrapper creates these parts under one provider by default.

A failed-first geometry test found a 12-pixel displacement in Nova when Control was
RTL and the first Thumb was LTR. The Slider was reusing the Control reading for both
thumbs. Each native Thumb now owns a retained direction reading, with the Control
reading reserved for pointer mapping. Live updates preserve the numeric input owner,
focused element and current values.

For custom composition, add a mounted physical Thumb to a normal DirectionScope with
Slider::thumb_direction_target and DirectionScope::add_target. The target belongs to
one window and one mounted thumb. It survives value changes, can be removed from the
scope to restore inheritance and expires when its corresponding thumb is removed.
A later part at the same ordinal receives a different target.

Run node reference/capture-slider-direction.mjs to replay the installed Base UI parts
with the pinned shadcn recipes in Chromium. The 12 profiles cover horizontal LTR and
RTL layout and vertical layout in Nova/Vega Light/Dark. The native geometry regression
replays the source states. The slider_direction example checks physical input, bounds
and focus in the same profiles. The native click sequence resets the starting values
between the LTR and RTL passes to keep the click point clear of the thumbs.

[Chromium Nova capture](screenshots/slider-direction/browser-slider-direction-nova-light-ltr-horizontal-initial.png)
and [native Nova capture](screenshots/slider-direction/native-slider-direction-nova-light-ltr-horizontal-initial.png)
show the first Thumb with its local LTR value and the second with inherited RTL.
### Inherited inline direction

The earlier reference put dir on the containing main element. The native fixture
injected that same value directly into the Slider, so it missed inherited RTL.
With a real native LayoutDirectionProvider, the first Nova thumb initially landed at
97px while Chromium placed it at 199px.

Slider now reads the nearest source layout declaration. SliderState::css_direction
is a StateCell<Option<Direction>>. None inherits the current layout declaration and
falls back to LTR at the document default. Some(Direction::Ltr) explicitly overrides
an RTL ancestor. SliderSnapshot::css_direction still reports the effective direction.
A live ancestor publication is visible in the snapshot before the next frame. The
logical DirectionProvider still supplies the Control pointer direction and each
Thumb's keyboard direction and centering translation.

All 156 source and DX12 states across the 12 profiles match their measured boxes to
within 0.03 logical pixels. They cover a live ancestor flip, local override, removal
of that override, restoration and a subsequent keyboard step. Native focus, values
and thumb IDs remain stable through the direction-only phases. The lifetime
regression also exercises replacement of a provider's live input.

The earlier Vega Dark horizontal RTL capture exposed stale hover after an ancestor
flip moved the second thumb away from the stationary pointer. The native hover halo
followed the moved thumb until another pointer event. At the affected pixel, the
old native frame read RGB (63, 63, 63) against background (10, 10, 10).

Renderer 74bb827b65615bd1510fac684845bd6b991824ca now queues its existing hover reconciliation
when a committed geometry change affects the last hit path or reaches the pointer.
The Slider uses the normal exit event to clear its halo. The native acceptance
checks the region above that thumb after the flip, with the pointer held still,
and the revised capture reads RGB (10, 10, 10), matching Chromium. Broader
composition, form, platform and raster acceptance remains in progress.

| Ancestor flip | Chromium | DX12 |
| --- | --- | --- |
| Nova Light | [Browser](screenshots/slider-direction/browser-slider-direction-nova-light-ltr-horizontal-ancestor-flip.png) | [Native](screenshots/slider-direction/native-slider-direction-nova-light-ltr-horizontal-ancestor-flip.png) |
| Vega Dark | [Browser](screenshots/slider-direction/browser-slider-direction-vega-dark-rtl-horizontal-ancestor-flip.png) | [Native before fix](screenshots/slider-direction/native-slider-direction-vega-dark-rtl-horizontal-ancestor-flip.png) · [Native after fix](screenshots/slider-direction/native-slider-direction-vega-dark-rtl-horizontal-hover-reconciled.png) |
