# Physical portal and native FieldSet scopes

Default Dialog, Popover, HoverCard and Tooltip containers render their actual content
outside the original HTML FieldSet. Native disability is determined by that physical
ancestry, while Base DirectionProvider remains a logical React context. Treating all
native widget-tree ancestors as physical ancestors incorrectly disabled portal inputs.

Each actual default portal now owns the shared FieldSet boundary at its window-level
surface. It resets inherited native disability to false without resetting other
contexts or authored control flags. A FieldSet inside that popup still establishes its
own native scope, including its first-legend exception. Scope membership retains the
existing window ownership, topology cache and retirement rules; viewport/placement
binding replacement must not retire it.

The emulated NativeSelect option/list surfaces are different: the official NativeSelect
is an HTML select with a native OS popup, not a reparented HTML portal. Its options retain
the select's native disability. Those rendering surfaces therefore do not reset native
FieldSet ancestry. SelectContent already had an actual HTML-portal boundary; it remains
covered by its separate source/native matrix.

## Remove the incorrect FieldSet subtree gate

The root cause of another mismatch was disabling the entire FieldSet content widget.
HTML FieldSet only disables affected native controls. Ordinary span/div controls remain
focusable and interactive; Base Checkbox's span root can still update while its native
hidden input is barred from validation and submission. The old whole-subtree gate hid
missing per-native-control resolution, and also incorrectly disabled actual portals.

FieldSet now publishes only its native descendant scope and explicit context value.
It never disables its generic content widget. The input/button/select/range/radio and
hidden-input adapters resolve their actual native scope themselves. Existing reentrant
publication guards remain: a descendant observer can reverse/rebind the parent without
publishing an obsolete context value. No authored control flag is overwritten.

This removes FieldSet's obsolete generic gate. The subsequent [Field metadata](field-metadata.md)
checkpoint also removes Field's incorrect root gate: its data-disabled flag is styling
metadata, not native disability. Label/FieldLabel group pointer suppression is a separate
source CSS rule and still requires pointer-only/focus acceptance. These checkpoints do
not claim that the full Field/Label parts are verified.

## Dialog viewport carrier hit boundary

The actual-window test exposed a separate root cause: DialogPortal's transparent
full-window positioning Rect intercepted clicks outside its real content. That carrier
is a coordinate/rendering surface, not an implicit backdrop. Both ordinary and portal
hit entry points must exclude that layout-only area while preserving the existing
rendering/transform boundary.

DialogPortal now keeps the original rendering and transform hierarchy and restricts
portal pointer targeting to actual content. Nested portals precede ordinary content.
Only a real content hit adds the carrier ancestry; explicit backdrops remain ordinary
content and can cover the window. The facade adds no layout node and preserves direct
access to root/surface/content. Explicitly hidden, disabled or ignored carriers cannot
expose stale child hits. Reconfiguration preserves node identity and native input scope.

Regressions exercise both ordinary and portal hit entry points, real content hits,
carrier ancestry, nested-portal priority, hidden/disabled transitions and viewport binding replacement. This is
a root-cause hit-boundary fix, not a transparent-color or hard-coded geometry workaround.

## Independent evidence

The official browser fixture uses the pinned wrappers unchanged, actual HTML FieldSets
and each actual default portal. Nova/Vega and light/dark yield 16 scenes, 160 property
states and 64 trusted pointer/Space-key actions. It records own versus inherited native
disability, an inner FieldSet and first legend, logical RTL/LTR updates, hidden checkbox
input disability, and span/checkbox/portal-button action results.

The shared native fixture reads actual interaction handles independently of generic
ancestor gates, then checks semantic focus/disabled flags. Real-window capture repeats
all property states and all trusted input steps: 2,240 control readings. The comparator
checks complete scene/phase/action coverage, source hashes and fresh binary identity;
full raster/geometry equality and custom portal target containers remain outside this
gate. The report is [portal-fieldset.json](screenshots/portal-fieldset.json).

Existing native input, NativeSelect, Select, RadioGroup, Slider and Field regressions
also run after gate removal. Component statuses are not promoted by this checkpoint.
The existing generic Field/Label pointer rules, complete visual and interaction gates,
remaining registry parts, App migration and old-library retirement remain unfinished.

Final acceptance passes all 16 actual windows, 160 property states, 64 trusted
actions and 2,240 control readings with no recorded differences. The source oracle
SHA-256 is `74809689c80d646be92baaf97eee2ff31111e004e995211a1e426a3d5c8e33f5`;
the final native binary is `3cf19ab337ad8932a904f35f08a3671bd18aef64e46af0642faa9f24c4c81f7b`.
All 773 workspace Release tests pass (three existing ignores across 76 suites),
with formatting and strict workspace/all-target Release Clippy. The final helper
type-alias cleanup and invariant-only test rename were retested with the six new
portal regressions and eight Field layout tests. Existing Nova/light and Vega/dark
modal, nonmodal and AlertDialog native scenarios also pass; their exact binaries
are retained in [the dialog regression record](screenshots/portal-dialog-regression.json).


## Shared source/native boundary

The Card/Portal review replaces the original FieldSet-only adapter with one
physical boundary shared by all actual Portal surface implementations. Combobox,
the shared DropdownMenu/ContextMenu/Menubar surface and NavigationMenu had separate
implementations that omitted the native reset. Their failed-first public-constructor
regressions reproduce both inherited CSS RTL and disabled native Inputs. These
surfaces now use the same source projection and native reset, preserving logical
DirectionProvider context. [Card Portal scopes](card-portals.md) records the
algorithm, lifetime/cache invariants and limits; NativeSelect remains separate.
