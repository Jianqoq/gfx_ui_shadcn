# Slider: source oracle and numeric foundation

The pinned official Slider exports one wrapper. It uses Base UI Root/Control/Track/Indicator/Thumb
with edge-aligned thumbs and the installed Nova/Vega recipes. The port is in_progress, with no
native_module entry and no source-install eligibility. Numeric semantics are implemented; a working
native Slider widget and actual native interaction/raster evidence are still required.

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

Implement retained parts, edge geometry from actual thumb/control boxes, live state, independent
CSS/behavior direction, captured pointer transactions, keyboard/focus and semantic numeric actions.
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
