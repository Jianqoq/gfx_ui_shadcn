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

HTML form reset restores each hidden radio's original checkedness. The Base selection and the
checked styling remain tied to the application's current value. The native form adapter
previously read that rendered selection directly, so reset could leave the wrong submitted
value and required state. The radio group now retains each mounted input's default and
publishes the reset choice to both the form and typed submission. Keyboard activation of the
already rendered selection re-establishes its native checkedness without another change
callback. The comparison includes an initially empty required group, where reset clears the
submitted entry and makes the group invalid again.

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

## Retained source parts

Native selectors can now match `radio-group`, `radio-group-item` and
`radio-group-indicator` at their corresponding source boundaries. The internal
paint surface, focus ring, hit target and group content host are transparent to
source-child traversal. The indicator is a distinct native surface, available as
`RadioGroupItem::indicator`. The stock indicator takes up to 16 px of the
radio's inner width. Its 8 px dot stays centered on the radio when the indicator
and radio sizes differ.

Checked and unchecked markers track live selection. Disabled, required and
read-only markers follow the Base state on the matching parts. The native input's
FieldSet availability and directly authored ARIA validity are distinct from
these data markers. An unselected indicator is absent from source traversal and
attribute matching. The renderer retains its local allocation and reuses it
when selected again. Caller-authored data attributes still override slot defaults.

The fixed-source Chromium check covered checked and unchecked items, live
selection transfer, standalone ARIA validity, and resized indicators in Nova and
Vega light and dark. Two native regressions first reproduced the missing slots
and separately verify live lookup and geometry.

## Arrow-key modifiers

Base marks the group as touched in the arrow-key capture handler. In the
composite navigation handler, Shift is explicitly ignored when the other
shortcut modifiers are checked. The native implementation previously rejected
Shift and moved selection on Ctrl, Alt and Meta arrows. Its keyboard handler now
uses the same modifier rule at the navigation boundary.

The pinned Chromium component confirms focus, checked state and callback count
for these combinations in Nova and Vega. The actual Windows Radio Group scenario
exercises Shift+Down, the reserved modifiers (including Ctrl+Shift), and
Shift+Right in RTL. With the old handler, Shift+Down left focus on the original
radio and the new regression failed.

## Pointer bounds and custom sizes

The source adds a rectangular `::after` target 12 px past the horizontal padding edges and
8 px past the vertical ones. With the stock 1 px border that adds 11 px per side and 7 px
above and below the border box. As in Chromium, the leading edges count and the trailing
edges are exclusive. The radio's semantic bounds still match its visible size. In the
overlap between adjacent controls the later item in paint order receives the click.

The old fixed 38 × 30 px child matched the default dimensions only. It could miss the right
or bottom of an enlarged item, capture clicks past a reduced item, and include a trailing
edge through shape-based hit testing. Radio now uses the same four-inset, transform-aware
pointer box as Checkbox and Switch. The radio face and focus ring also follow the source's
`rounded-full` at every size. A fixed 8 px corner had turned larger circles into rounded squares.

A disabled native button keeps its root interaction handle disabled. It retains pointer
geometry and the forbidden cursor so pressing its expanded area leaves focus on the previous
control. Removing that geometry previously treated the press as a click on the background.
The default disabled span keeps the ordinary cursor. Neither route changes the selection.

The [pointer comparison](screenshots/radio-targets/summary.json) covers 22 states per style
and color mode. It checks the six item rectangles, focus, checked items and callback sequence.
Three captures per profile compare the selected shape and center dot at a one-pixel edge
tolerance. The unit regression also resizes one retained item through five layouts.

[Large radio in Chrome](screenshots/radio-targets/nova-light/browser-large-right-in.png) ·
[Large native radio](screenshots/radio-targets/nova-light/native-large-right-in.png) ·
[Wide radio in Chrome](screenshots/radio-targets/vega-dark/browser-wide-right-in.png) ·
[Wide native radio](screenshots/radio-targets/vega-dark/native-wide-right-in.png)

Run from the repository root, adjusting the executable location if using a shared target directory.

```powershell
cargo build --release --locked --features dx12 --example radio_targets
node reference/capture-radio-groups.mjs --targets target/release/examples/radio_targets.exe
```

## Label association

Default items associate with their generated input and use its disabled scope.
Native-button items use native label naming and activation. The comparison
includes caption focus on read-only items, one change on selection, and
author names reached through a wrapping group.
[Specialized native controls](label.md#specialized-native-controls)

## Earlier FieldSet verification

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

At this checkpoint, the capture covered scoped form participation and pointer
callbacks. It predated the hidden-input reset regression and the current
Windows desktop verification.

```shell
node reference/capture-radio-fieldset.mjs
cargo test --release --locked --features dx12 --test radio_fieldset --test radio_group --test forms
cargo build --release --locked --features dx12 --example radio_fieldset
python tools/capture_radio_fieldset.py --exe G:/Code/northstar-trading-app/target/release/examples/radio_fieldset.exe
```

The example path above uses this workspace's shared Cargo target directory; a
standalone checkout should pass its own built Release executable path.

## Earlier validation checkpoint

The locked Release workspace suite passes 757 tests (three existing ignored tests,
73 suites). Formatting and strict workspace/all-target Release Clippy pass. A
freshly built actual-window matrix repeats all 88 scenes / 1224 states with zero
differences and records the final executable hash. The existing Nova and Vega
RadioGroup automation also passes arrow/Space/Enter, disabled-span focus,
controlled, cancelled and reentrant pointer transactions and RTL navigation;
its [separate regression record](screenshots/radio-fieldset-radio-regression.json)
identifies the executable and fresh artifacts from that checkpoint.

## Windows desktop acceptance

- The current DX12 run repeated 88 FieldSet windows and matched all 1,224 input
  scope, selection, validity, callback and FormData states.
- Four reset windows matched 20 states across Nova and Vega, including the
  default and initially empty required groups. The native test checks the typed
  submission alongside the bound form and verifies rendered checkedness through
  the actual radio semantic nodes.
- Two ordinary component windows passed keyboard navigation, RTL, controlled
  and vetoed pointer changes, and native disabled and read-only behavior. All
  124 radio rectangles match within 0.011 logical px. The pointer driver clicks
  the actual window coordinates so the expanded hit child can forward activation
  to the owning radio. The strict semantic click helper checks exact hit IDs.

[Current Windows and Chromium evidence](screenshots/radio-group-windows/evidence.json)

Reproduce the reset path with `node reference/capture-radio-groups.mjs`, the
Release DX12 `radio_reset` example, and
`python tools/compare_radio_reset.py --exe <compiled executable>`.

### Remaining platform and composition differences

Broader overlapping Field/FieldSet pointer and focus cases, portal ancestry,
arbitrary rendered roots, touch, other operating systems, and full raster and
per-frame motion comparisons retain separate verification needs.
