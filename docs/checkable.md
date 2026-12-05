# Checkbox and Switch — root and hidden-input semantics in progress

Both wrappers are native gfx_ui parts. The shared `checkable` module owns their
root state, native hidden input state, proposals and form participation; it does
not run React or a browser. Neither component is verified or source-install
eligible yet. The remaining FieldSet interaction and visual gates below still
apply.

## Root state versus native input state

`CheckableState::new(checked)` is locally managed; `controlled(cell)` sends proposals
without writing the application-owned cell. Required, disabled, read-only, invalid,
checked value and optional unchecked value remain reactive. The default checkbox
value is `on`; `Some("")` for the unchecked value is distinct from no fallback.

The pinned Base roots render a span followed by a hidden native checkbox. FormData
and required validity belong to that input; displayed checked/mixed state belongs
to the span. An optional unchecked hidden input is rendered according to ROOT
checkedness and precedes the checkbox entry. A disabled FieldSet affects native
inputs and both successful entries, including its first-legend exception, while
the nonnative root's authored disabled flag and activation state stay separate.
Read-only roots reject user changes but their required checkbox still validates.

An independent source sequence caught why one boolean was insufficient: native
form reset restores the checkbox's initial default checkedness without changing
Base's displayed checked state, its native change tracker, or indeterminate bit.
It can temporarily leave a checked root with no successful input, or an unchecked
root with both unchecked and checked entries. A subsequent native toggle which
merely returns to the tracker's value produces no Base change callback. The model
retains these states separately rather than rewriting the root or filtering out
that valid HTML state.

Every actual root-property render reasserts native checkedness and its tracker.
The Checkbox indeterminate effect runs only when root checked/mixed dependencies
change, matching the pinned source. A source stamp makes immediate reads current
even from an observer registered before the model, while preserving reset-only
native state if root properties did not change. This is a state-ownership root
cause fix, not a delayed form read or a special case for a particular fixture.

## Proposals and ownership

Native activation toggles hidden checkedness before the checked-change callback,
so a callback may observe the proposed native input while the root still has its
previous checked state. Explicit cancellation or an error restores controlled
input checkedness. An accepted uncontrolled proposal writes root state; a controlled
proposal follows external state. Disabling or making the root read-only inside an
accepted callback is not cancellation: a failed-first regression proved the old
post-callback availability check incorrectly suppressed the source's accepted
value. Availability is checked before dispatch; replacement generation and lifetime
are checked before any later write.

Models and source subscriptions retire on node/window teardown and widget drop,
including when public contexts are retained. A replacement during a callback wins
over its old transaction. Unconfigured native controls are rejected before Form
commits their reader; a failed-first candidate regression caught the previous
delayed-read error. Foreign-window configurations are rejected before events/models are retired. Existing Form bindings read the current
model after reconfiguration. Checkbox and Switch now implement `FormControl`;
constraint focus targets their visible native roots, matching hidden-input focus
forwarding. Reset delegates to the native input and does not fabricate a root change.

## Evidence and remaining gates

`reference/checkable-form.tsx` composes untouched pinned official wrappers in an
HTML form. Its capture uses trusted mouse/Space events, native reset and live prop
changes for 36 cases across Nova/Vega and light/dark: 144 scenes / 2160 states.
It includes controlled/following/cancelled values, mixed state, empty/absent names,
empty/explicit values, required/read-only/disabled states, unchecked fallbacks,
disabled FieldSets and callbacks changing availability. Source hashes cover both
official wrapper and Base primitive implementation files.

The native differential model test compares every recorded input/root state,
callback and successful entry. Separate regressions cover callback cancellation,
errors, retirement/replacement, first-read ordering and reset duplicate entries.
Public-interface tests construct real Checkbox/Switch/Form/FieldSet parts and check
semantics, first legends, form entry order/constraints, reconfiguration, rejected
foreign configurations and retained retired contexts.

These 2160 action traces are native MODEL acceptance, not a claim of 2160 physical
native-window runs. The old whole-subtree FieldSet/Field/FieldLabel interaction
gates still block nonnative roots and await migration of the remaining native
participants. Removing those gates, complete label/track and portal behavior,
actual-window form/reset sequences, visual opacity/invalid-ring fidelity and
motion fidelity remain required. In particular, the source default Checkbox span
does not match `:disabled`; existing component demo opacity assertions are not a
complete official-source visual gate. No registry component is promoted here.

```shell
node reference/capture-checkable-form.mjs
cargo test --release --locked --features dx12 --lib checkable
cargo test --release --locked --features dx12 --test checkable --test checkable_form
```

## Validation checkpoint

The full locked Release workspace suite passes: 750 tests, with three existing
ignored tests. Formatting and strict Release Clippy pass. The independent source
oracle covers 144 scenes / 2160 states; all native model projections match.

The existing actual-window controls scenario also passes its pointer/keyboard
assertions after this integration. Its binary and frame hashes are recorded in
[`screenshots/checkable-controls-regression.json`](screenshots/checkable-controls-regression.json).
The retained frames are `checkable-controls.png` and
`checkable-controls-interaction.png`. This is an interaction regression checkpoint,
not official-source visual parity or the pending physical form/reset matrix.

## Optional explicit names and Label composition

CheckboxProps.accessible_name and SwitchProps.accessible_name are optional explicit declarations.
The official roots allow naming through Label. The former mandatory-name check rejected this normal
composition before it could connect; it is removed rather than inventing a name or wrapping the
control. Empty/whitespace names clear a retired declaration. Explicit names remain authored names;
Label relationships survive configuration replacement. Shared checkable installation owns this
rule for both controls. Real foreign-window rejection still occurs before model/event replacement.

Three semantic regressions in tests/checkable_label_names.rs fail against the old restriction.
The Card form window/source comparison additionally verifies actual Label click forwarding,
Checkbox Space and Switch Enter across both installed styles and modes, with retained checked
state through live palette/size changes. See card.md and the saved comparison report. These
records verify native declared-name/label relations and behavior, not platform-computed names.

## Switch surface checkpoint

The [Switch comparison](switch.md) adds actual Form reset and subsequent
Space/Enter behavior for both styles and modes. It also verifies the
expanded pointer target, focus/invalid paint and the Motion travel at
both sizes. The [authored root comparison](switch.md#authored-roots) additionally
verifies that FieldSet disables the hidden input while a nonnative Switch
still accepts a synthetic toggle. With the native button root policy, the
same FieldSet also gates the root's focus and activation.
