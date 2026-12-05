# Select physical native scopes

## Separate Root input and Trigger availability

The pinned Base Root renders native inputs beside its children. Trigger is a
separate native button by default. Their physical HTML FieldSet ancestors can be
different: a trigger can be disabled while Root still submits a value, or remain
available while Root's hidden input is barred. Root's authored disabled state is
not a substitute for either physical scope.

The retained Root model now owns an input `fieldset::Reading`, prepared before the
collection cache can return early. `SelectContext::input_disabled()` exposes that
native availability independently of `context().state()?.disabled`. Form entries
and native constraints use it without overwriting the caller's state. This fixes
the former successful entry from an inherited-disabled Root input and does not
change Popup/controller availability.

The form retry guard includes the input-scope revision. A user serializer can
change a FieldSet without publishing a new selected value or configuration; the
reader must not return the pre-callback entry. A focused edge regression arms
that callback after mount and checks immediate FormData and the unchanged caller
flag.

## Trigger composition

`SelectTriggerProps` now exposes its own optional disabled source and explicit
`native_button` composition (true by default). Trigger availability combines
Root and Trigger-owned flags, and adds its own FieldSet ancestry for a native
button. Root's authored state and the hidden input's physical scope stay separate.

The old Trigger passed the effective disabled flag to the native input handle.
That removed focus and pointer hits from an aria-disabled custom span. Trigger now
uses the same availability policy as Button. A disabled span keeps programmatic
focus, focus-visible and hover paint. It skips Tab, preserves the previous focus
on a pointer press and blocks keyboard, pointer and accessibility activation.
The trigger's logical disabled state is exposed to custom paint. Only native
`:disabled` dims the surface or removes programmatic focus. This fixes the input
routing at the shared interaction boundary.

CSS `:disabled` opacity belongs to the complete Trigger root. The previous
surface-only group excluded its overflowing invalid ring. Trigger now records
one complete opacity scope around its text, icon, surface, shadow and ring;
custom nonnative roots retain the source's opacity rather than applying a native
pseudo-class to aria-disabled alone. A real-window regression restores the old
surface-only grouping, observes a failing outside-ring contrast ratio, and then
passes with the complete group. It uses the already published Core recording
semantics, without per-part alpha compensation or a dependency override.

## Portal boundary

SelectContent's Popup is an actual physical portal, even when its native parts
retain logical ancestry under the Root. `fieldset::Portal` publishes a false
native-disabled boundary at that Popup. It preserves logical Direction and other
contexts while severing physical HTML FieldSet inheritance. An ordinary Checkbox
inside the real lazy SelectContent therefore does not inherit the Root owner's
FieldSet. Its source/native scope is tested independently of the menu controller.

This boundary is applied to SelectContent here. Other actual portal families
and native pressables still require their own migration/audit. The existing
whole-subtree FieldSet/Field/FieldLabel hit/focus gates remain; they cannot stand
in for native input or trigger scope, and must be removed once those participants
are ready.

## Independent evidence

The browser host composes untouched pinned official Select, Trigger, Value,
Content, Item, Checkbox, FieldSet and FieldLegend wrappers. It places Root and
Trigger in independently selected physical containers using real React portals.
The first legend and inner/outer FieldSets, single/multiple selections, required
empty values, read-only, own/inherited and trigger-only disabling, nameless inputs,
nonnative triggers and live Popup probes are covered.

There are 96 Nova/Vega, light/dark scenes and 1344 captured states, with hashes of
the host, capture, fixtures and official wrappers/primitives. Six semantic/edge
regressions cover the independent scopes, Portal boundary and reentrant
serialization; every property state is compared with the independent browser.
The original Root, Trigger and Portal errors each have failed-first regressions.

The actual-window driver runs the same 96 scenes / 1344 states. It records
current Root/form snapshots, each real Trigger's own interaction handle and the
Popup Checkbox model. Explicit current-model read commands avoid stale
layout-prepare-only labels. Ancestor hit/focus gates are recorded separately and
are not mistaken for the Trigger's own native availability.

Four raster checks sample the invalid ring outside the actual native/browser
Trigger rectangles. Before/after contrast uses each canvas's measured background
and actual control bounds. The official disabled ratio must remain within 0.08
of the authored 0.5; native/source ratios must agree within that same declared
tolerance. This targeted compositing gate does not claim full raster equality.

The [actual-window report](screenshots/select-fieldset.json) records the source
and executable hashes. Full physical keyboard/pointer behavior under the old
gates, remaining pressables/portals, full accessibility/raster fidelity and Motion
migration remain open. No registry entry is promoted by this checkpoint.

```shell
node reference/capture-select-fieldset.mjs
cargo test --release --locked --features dx12 --test select_fieldset --test select --test forms
cargo build --release --locked --features dx12 --example select_fieldset
python tools/capture_select_fieldset.py --exe G:/Code/northstar-trading-app/target/release/examples/select_fieldset.exe
```

The example path uses this workspace's shared Cargo target directory. Other
checkouts should pass their own built Release executable path.

## Validation checkpoint

The full locked Release workspace suite passes 763 tests (three existing ignored
tests across 74 suites). Formatting and strict workspace/all-target Release
Clippy pass. The actual-window matrix has 96 complete scenes / 1344 states and
four outside-ring compositing checks, with no differences. The final capture
records its executable and source hashes; no component is promoted to verified
by this scope/compositing checkpoint.

The existing closed Select baseline was also rebuilt and repeated in Nova/Vega:
144 native/browser rectangles and 16 representative ring/shadow samples agree.
Its [separate regression record](screenshots/select-fieldset-baseline.json)
identifies the executable and artifacts; it does not replace Popup/interaction or
full raster acceptance.

The disabled custom Trigger regression adds programmatic focusability and semantic
disability assertions to all 1,344 FieldSet states. A separate Chromium and DX12
comparison covers Nova and Vega in both color modes, including Tab, programmatic
focus and its painted ring, hover fill, disabled input, and keyboard and mouse
opening after live re-enable.

```shell
node reference/capture-select-trigger-availability.mjs
cargo build --release --locked --features dx12 --example select_trigger_availability
```

Run the built example with `SHADCN_STYLE=nova|vega` and `SHADCN_MODE=light|dark`.
The four official outcomes and source hashes are in
[the Chromium fixture](../tests/fixtures/select-trigger-availability-browser.json).

The subsequent [portal/FieldSet checkpoint](portal-fieldset.md) extends physical
boundaries to the other existing default popup containers and removes the generic
FieldSet content gate. Field/Label pointer-only rules and the remaining visual
acceptance are still open; this does not promote Select to fully verified.
