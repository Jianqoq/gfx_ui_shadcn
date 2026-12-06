# Radio Group native input scope

## Native parts and state

`RadioGroup<T>` retains typed selection, membership, document ordering and a
cancelable change boundary. `RadioGroupItem<T>` is the pinned source's default
span root with a sibling hidden radio input. Explicit `native_button` composition
also gives the root a native button's disabled behavior. No old component-library
implementation participates.

`RadioGroupItem::context()` returns a weak retained input/root reference. Its
snapshot distinguishes:

- `disabled`: Base/application disabled state, combining group and item flags;
- `input_disabled`: that state plus this item's physical HTML FieldSet scope;
- `native_disabled`: whether an explicit native button root matches native
  disabled behavior;
- `checked`: current rendered root selection, with typed value, required,
  read-only and invalid state.

The default span does not become native-disabled merely because its hidden input
is disabled. Inherited state never writes the caller's `RadioGroupState.disabled`
or `RadioGroupItemState.disabled` cells. Native button roots apply inherited
availability to both the semantic root and its actual Core interaction handle.

## FieldSet scope belongs to each input

One group can place its options inside different nested FieldSets. Reading only
the group root cannot determine whether a selected item is successful. Each item
therefore owns a window-scoped `fieldset::Reading`, using the same topology cache
as the other native form controls. Snapshot/entry reads use retained scope state;
they do not scan all ancestors or wait for a display frame to filter form entries.

The existing content-only FieldSet provider gives the first legend its HTML
exception. A legend skips its own FieldSet's disabling and still inherits an
outer disabled FieldSet. Form entries, named typed submission and native-button
availability all use the same per-input flag. An input's disabled checkedness
still satisfies its named radio group's required condition, although that input
is omitted from successful entries.

The form reader rechecks live participation after user serialization. Required
validation additionally follows the independent pinned browser: native readOnly
radios are barred from validation, and unnamed/empty-name radios do not form a
required native radio group. The previous read-only adapter assumption and its
old regression expectation were incorrect; the new browser matrix establishes
both cases. The corrected adapter is not a form-only display filter.

## Transactions and lifetime

Availability guards dispatch before a value-change callback. It is not rechecked
as cancellation after an accepted callback: Base UI commits a choice even when
the callback disables or makes its group read-only. A real native click regression
failed first with the old value still selected despite the correct callback log.
Lifetime/generation, explicit cancellation and reentrant authored publications
continue to protect the commit.

Item contexts are weak. Native Core unmount callbacks may be delayed relative to
Rust widget drop, so widget drop retires membership and typed values immediately;
the eventual Core unmount callback is idempotent. The regression first reproduced
a retained context that still returned an old snapshot after widget drop.

Every reconfiguration validates the item's own window/scope before dropping
handlers or copied sources, even when the radio is standalone. The existing group
validation alone missed standalone radios and allowed a foreign window to replace
an unrelated live item's state. A failed-first regression covers colliding native
window allocations, the rejected configuration and continued original bindings.
The shared scoped reader exposes its existing ownership validator; no duplicate
window registry or component-specific ownership workaround was added.

## Label association

Default items associate with their generated input and use its disabled scope.
Native-button items use native label naming and activation. The comparison
includes caption focus on read-only items, one change on selection, and
author names reached through a wrapping group.
[Specialized native controls](label.md#specialized-native-controls)

## Evidence and remaining gates

The independent browser host uses untouched pinned generated RadioGroup,
RadioGroupItem, FieldSet and FieldLegend wrappers. Its source hashes include the
official wrapper and Base Radio/RadioGroup implementations, host and capture.
Across Nova/Vega and light/dark there are 80 property/scope scenes (1200 states)
and eight trusted-pointer callback scenes (24 states).

Seven semantic/edge regressions include all 1200 property/scope states and check
FormData, constraints, typed submission, authored/inherited availability,
first-legend/outer behavior, retained contexts and foreign-window rejection.
The trusted-pointer cases are exercised by the actual-window driver, rather than
being passed off as modeled mouse events.

The real-window driver runs all 88 scenes / 1224 states, compares current native
item snapshots, actual root enablement, callback logs and FormData/validity with
the browser, and independently checks that Core checked semantics follow the
current native selection. It explicitly reads current models through a command:
a property-only change need not run a layout-prepare hook, so a cached demo label
would otherwise report stale diagnostics. All three actual semantic roots must
exist before capture. Binary/source hashes are recorded in
[`screenshots/radio-fieldset.json`](screenshots/radio-fieldset.json).

This is scope, form and callback acceptance, not full Radio Group conformance.
The old whole-subtree FieldSet/Field/FieldLabel gates still need the remaining
native participants migrated before removal. Physical pointer/keyboard behavior
under those gates, portal/native ancestry boundaries, native hidden-input reset,
whole-root opacity/ring overlap, full raster fidelity and Motion fidelity remain
open. No registry entry is promoted by this checkpoint.

```shell
node reference/capture-radio-fieldset.mjs
cargo test --release --locked --features dx12 --test radio_fieldset --test radio_group --test forms
cargo build --release --locked --features dx12 --example radio_fieldset
python tools/capture_radio_fieldset.py --exe G:/Code/northstar-trading-app/target/release/examples/radio_fieldset.exe
```

The example path above uses this workspace's shared Cargo target directory; a
standalone checkout should pass its own built Release executable path.

## Validation checkpoint

The locked Release workspace suite passes 757 tests (three existing ignored tests,
73 suites). Formatting and strict workspace/all-target Release Clippy pass. A
freshly built actual-window matrix repeats all 88 scenes / 1224 states with zero
differences and records the final executable hash. The existing Nova and Vega
RadioGroup automation also passes arrow/Space/Enter, disabled-span focus,
controlled, cancelled and reentrant pointer transactions and RTL navigation;
its [separate regression record](screenshots/radio-fieldset-radio-regression.json)
identifies the executable and fresh artifacts. These passes do not close the
remaining full-component gates listed above.
