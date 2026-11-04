# Slider: native parts, controller and source oracles

The pinned official Slider exports one wrapper. It uses Base UI Root/Control/Track/Indicator/Thumb
with edge-aligned thumbs and the installed Nova/Vega recipes. The port is in_progress, with no
native_module entry and no source-install eligibility. Numeric semantics and retained
native Root/Control/Track/Indicator/Thumb parts are implemented. Full native window interaction,
form and raster acceptance are still required. The registry deliberately remains gated.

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
must not mark the component verified or unlock source installation.

The Base UI attribution is preserved in `upstream/LICENSE.base-ui`; its relevant numeric source
headers also identify that origin. Source installation must preserve this license when the
completed Slider becomes eligible. No legacy gfx_components implementation is used.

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
In the pinned source, the initial effect observes an unset parent ref and registers no
ResizeObserver; the post-mount microtask measures once, then only the particular thumb's changed
value percentage refreshes its measurement. Pure size/orientation changes preserve that cache.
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
