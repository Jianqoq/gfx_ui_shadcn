# Checkbox pointer surface

The pinned recipe paints a 16 × 16 px Checkbox. Its absolutely positioned
after pseudo-element extends beyond the padding edge by 12 px horizontally
and 8 px vertically. The one-pixel border leaves 11 px of extra hit geometry
on the left and right and 7 px above and below the painted box.

The previous native route only hit the rounded artwork and lost pointer
interaction in the extension. Checkbox and Switch now share the half-open,
transform-aware hit rectangle. The native root owns focus and dispatches a
single activation. The extension inherits pointer-events policy and ancestor
clips and stays outside layout measurement and the accessibility tree.

Base renders the default Checkbox as an aria-disabled span. Its expanded
surface remains present when disabled. A pointer press preserves previous
focus. Tab skips the disabled Checkbox, programmatic focus is available,
and Space leaves the value unchanged. The previous native availability
policy removed the disabled surface and cleared the current focus. Checkbox
now uses the shared nonnative availability policy and publishes semantic
disabled state.

The [comparison receipt](screenshots/checkbox-surface/summary.json) compares
real Windows DX12 and Chromium in Nova and Vega, light and dark. It checks
semantic bounds, the inside and outside of all four edges, the corner,
ancestor clipping, disabled and readonly clicks, focused keyboard activation
and actual change callbacks. The disabled span also receives programmatic
focus and ignores a subsequent Space. The shared Switch geometry has its
own release and actual-window regression.

## Windows desktop acceptance

Windows DX12 acceptance covers the authored and default roots, checked and
mixed group selection, form/field validation, and native motion in Nova and
Vega light and dark. The current renderer passed the four-profile comparison
again with 80 mouse and keyboard states and 72 group states. All 440 sampled
solid colors match. The maximum edge-channel delta across 120 group crops is
45. The CLI also installs the Checkbox and CheckboxGroup sources into an
independent project, which compiles and exercises controlled mixed state.

The [touch and UI Automation receipt](checkbox-touch.json) records 52 matching
states across eight Windows and Chromium scenes. A native touch activates the
expanded hit area once, respects ancestor clipping, and preserves disabled
and readonly values. Windows UI Automation exposes the effective names,
enabled state and TogglePattern for all controls in the matrix. Invoking
TogglePattern on the mixed parent selects all enabled members. Subsequent
taps clear and select them with the disabled member preserved.

Four observations capture one platform difference. A touch centered 2 px
outside the expanded area toggles in Chromium, while Windows keeps the
previous value. This is consistent with Chromium's contact-area adjustment.
The native Checkbox uses the delivered center and its existing half-open
geometry. [Chromium touch adjustment](https://chromium.googlesource.com/chromium/src/%2B/af3159f6b882f925733a6dae791cd2f075937e80/third_party/blink/renderer/core/page/touch_adjustment.cc)

The native evidence covers injected single-contact touch through the Win32
input route, mouse, keyboard and Windows UI Automation. Other operating
systems, hardware gesture recognition and browser contact adjustment are
outside this desktop receipt.

```powershell
cargo build --release --locked --features dx12 --example checkbox_surface --example checkbox_group
node reference/capture-checkbox-touch.mjs
pwsh -NoProfile -File tools/capture_checkbox_touch.ps1 -SurfaceExecutable target/release/examples/checkbox_surface.exe -GroupExecutable target/release/examples/checkbox_group.exe
python tools/compare_checkbox_touch.py
```

## Disabled fill in a Field

The pinned Checkbox renders a span beside a native checkbox input. A
disabled standalone span keeps full opacity. Inside a Field, a native
disabled descendant makes every Checkbox in that Field half opaque,
including enabled siblings. An authored Field data attribute and an
aria-disabled span alone do not select that rule.

The previous surface always applied half opacity when its own Checkbox
was disabled. Checkbox now composites the whole root, including its ring
and indicator, from the Field's source state. Native and virtual form
inputs publish their effective disability separately from ARIA. Disabled
sources contribute to each authored ancestor Field. The projection caches
the result by native structure, source presence and disability revisions,
so ordinary render frames do not walk descendants. CSS-hidden inputs
continue to participate. Removed source nodes and portals follow their
own physical source topology.

The [Field opacity comparison](screenshots/checkbox-field-opacity/summary.json)
samples the checked fill across 28 Nova/Vega light/dark states. It covers
the independent disabled Checkbox, a disabled Checkbox or Switch input,
a disabled native Button or Input, the body of a disabled FieldSet, its
first Legend exemption and restoration. An enabled sibling fades for each
of the four disabled sources. Release regressions also check nested Fields,
source removal and reparenting, independent contributors and Portal boundaries.

```powershell
cargo test --release --locked --features dx12 --test checkbox_surface --test switch_surface
cargo build --release --locked --features dx12 --example checkbox_surface --example switch_surface
node reference/capture-checkbox-surface.mjs artifacts/checkbox-surface target/release/examples/checkbox_surface.exe
python tools/capture_switch_surface.py --exe target/release/examples/switch_surface.exe
```

## Checked and focus transitions

Nova animates background, border and inherited checkmark color for 150 ms with
the pinned Tailwind curve. Its focus ring applies immediately. Vega applies
the colors immediately and animates the box shadow, including the focus ring
and its always-present shadow-xs layer. Previously, Checkbox wrote all paint
at the endpoint and Vega never created its resting shadow.

Each CSS property uses an owner-scoped binding on the existing native Motion
clock. An interrupted property reverses from its displayed value. Checking
a focused control leaves unrelated shadow timing intact. The focus decoration
is now a border-box shadow on the retained surface. It stays inside the Field
opacity scope and updates without changing layout or the pointer target.

The [Chromium and DX12 frames](screenshots/checkbox-motion/summary.json)
capture checked and keyboard-focused paint at 0, 75 and 150 ms in both styles
and modes. Across 24 frames the 96 samples of fill, border, opaque checkmark
ink and focus ring differ by at most one 8-bit color value per channel.
A separate sample on the antialiased checkmark edge differs by up to 14.
Release regressions cover reversal, independent targets, and instant policy
settling.

```powershell
cargo build --release --locked --features dx12 --example checkbox_motion
node reference/capture-checkbox-motion.mjs artifacts/checkbox-motion target/release/examples/checkbox_motion.exe
python tools/compare_checkbox_motion.py artifacts/checkbox-motion
```

## Authored roots

`CheckboxRender::<MyWidget>::build(ctx)` keeps the caller's widget as the control
root. Configure it through `CheckboxRenderProps` for a native button, an anchor
with `CheckboxRenderLink`, or an ordinary widget. The built-in `Checkbox` uses
the same recipe on its own Rect. The root retains its identity, authored event
handlers, label relations and child hit routing through configuration changes.
Authored data overrides apply to the live checked, unchecked and indeterminate
markers on the root.

Native button Space runs the authored click path. Space on a nonnative root
runs the Checkbox action directly. Enter clicks the hidden input's associated
form's default submitter. A writable Checkbox consumes its root click default
before it proposes a change. A read-only root can still run its authored
navigation or form default. The native keyboard default runs after the widget's
raw handlers, so an authored handler can cancel Enter independent of when it
was registered.

A native button follows FieldSet availability and the CSS disabled opacity
rule. When the FieldSet alone disables the button, pressing it clears focus.
An explicitly disabled button preserves focus. Both suppress the click. The
hidden input participates in form data through the existing field owner. A
nonnative root remains independently focusable and writable while its hidden
input is disabled by a FieldSet. Both opacity rules resolve to the same 50%
opacity.

The [Chromium and DX12 authored-root comparison](screenshots/checkbox-render-root/summary.json)
matches 108 pointer and keyboard states across both styles and modes. The
matrix includes direct and descendant clicks, the hit extension, Enter,
Space, canceled changes, read-only navigation, disabled controls, mixed
checkedness, and actual form entries. The 64 solid fill and border samples
differ by at most one 8-bit value per channel, including native disabled
paint. Full raster parity remains open.

```powershell
cargo build --release --locked --features dx12 --example checkbox_render_root
node reference/capture-checkbox-render-root.mjs artifacts/checkbox-render-root target/release/examples/checkbox_render_root.exe
python tools/compare_checkbox_render_root.py artifacts/checkbox-render-root
```

## Resolved selection paint

The `CheckboxRenderProps.attributes` overrides for `data-checked` and legacy
`data-state="checked"` drive fills and selected foregrounds. A literal
`data-checked="false"` disables
that matching branch. The hidden input, indicator visibility and accessible
checkedness continue to follow the independent checked and indeterminate state.
Previously these two inputs were conflated, so an authored selector change
updated recorded attributes while the visible control kept its old colors.

The invalid border resolves against `aria-checked` in light mode. The pinned
dark error rule supplies the translucent destructive border even when checked.
The existing FieldLabel override still controls its contained border and ring.
The checkbox root publishes its animated default foreground through the
native text cascade so currentColor and authored children receive it.
Unselected paint inherits the surrounding color when declared.

The [paint comparison](screenshots/checkbox-paint/summary.json) covers resting,
live author updates and keyboard focus in both styles and modes. Geometry and
semantic checkedness agree across all 180 cases. The 672 solid samples differ
by at most one 8-bit channel value. The full 24×24 crops retain a maximum
difference of 45, which includes antialiasing at the checkmark edge.
The measured stroke area is 16.29 square logical pixels for native at 1×,
15.23 for Chromium at 1× and 16.59 for Chromium at 4×. Its analytic round
outline covers 16.40 square logical pixels. The SVG path and stroke width
remain the published asset geometry.

```powershell
cargo build --release --locked --features dx12 --example checkbox_paint
node reference/capture-checkbox-paint.mjs artifacts/checkbox-paint target/release/examples/checkbox_paint.exe
python tools/compare_checkbox_paint.py artifacts/checkbox-paint
```

## Checkbox groups

The pinned shadcn wrapper forwards the Base Checkbox props. Its group
composition previously had no native owner, so member callbacks could only
toggle standalone checkboxes. Mount a `CheckboxGroup`, configure it with
`CheckboxGroupState`, and pass its `context()` to descendant
`CheckboxRender::configure_grouped` calls. Use `CheckboxGroupMember::Item`
with each member's explicit `CheckableState::value`, or
`CheckboxGroupMember::Parent` for the select-all control. The group root is a
native `DynChildren` with a Group role and caller-owned layout. Authored Checkbox
roots use the same group, form and paint path as the built-in root.

- `CheckboxGroupState::new` owns its selection. `controlled` reads a caller's
  `State<Vec<String>>` and proposes changes through `CheckboxGroupEvents`.
  A leaf callback runs first. A veto at either level prevents the group edit.
- `all_values` enables selection across the ordered set. The parent cycles
  through all available items, none of the available items, and the last partial
  child selection. It preserves checked disabled children. The parent control
  publishes relations to its mounted descendant controls in the declared
  order. Membership and layout changes invalidate those relations.
- Bind each child to the existing `FormContext` with its field name. Successful
  entries keep the form's document order. Disabled inputs are excluded, grouped
  checkboxes suppress their standalone unchecked entry, and the parent cannot
  submit an entry. Reset updates native hidden-input checkedness independently
  from published group selection. The selected keys keep caller-defined order.
- For Base Field validation, use [group field validation](#checkbox-group-field-validation).

The [Chromium and DX12 comparison](screenshots/checkbox-group/summary.json)
matches 72 states across Nova and Vega in light and dark mode. It compares
bounds, accessible checkedness and disabled state, focus, control relations,
leaf/group callback order, controlled and uncontrolled values, and actual form
entries and input state. The 440 solid paint points are equal. The 120 full
24 × 24 crops retain a maximum channel difference of 45 at raster edges.

```powershell
cargo build --release --locked --features dx12 --example checkbox_group
node reference/capture-checkbox-group.mjs artifacts/checkbox-group target/release/examples/checkbox_group.exe
python tools/compare_checkbox_group.py artifacts/checkbox-group
```

## Checkbox availability in Base Field.Item

The pinned Checkbox reads a local disabled flag from the nearest Base
Field.Item. Previously it only used its own disabled prop and CheckboxGroup
state. Native controls now resolve Field.Item through the existing logical
context registry. The same flag reaches activation, accessibility, the
retained native input and the member record used by select-all. Disabled
items keep their checked value but contribute no successful Form entries.
Changing an item's flag updates existing controls. An inner Field.Item
supplies its own local flag, while group disablement still applies to
every group member. shadcn's visual Field supplies styling and CSS relationships.

The CheckboxGroup comparison exercises an initially disabled Field.Item,
its effect on a parent toggle, a rejected click and re-enablement. A
release regression also exercises standalone inputs under nested items,
switching the bound state and moving a control across item boundaries.
A moved native input updates the Field opacity in the same preparation pass.
The comparison tests item changes before native reset. A subsequent React
rerender of the entire form reapplies the control props. In the native API,
an item state update affects its own checkboxes, and root reconfiguration
reapplies the authored value.

`FieldItem::configure(ctx, &disabled)` binds the local flag.
`FieldItem::handle()` accepts dynamic native children.
See [standalone field validation](#standalone-checkbox-in-base-fieldroot) for the field lifecycle.
See [automatic labels and descriptions](#automatic-checkbox-labels-and-descriptions) for item association.

## Checkbox group Field validation

`CheckboxGroup::configure_validated` registers the selection once as a named
logical field. Each hidden checkbox still owns its checkedness, required
constraint, custom validity and successful entry. The group field name takes
priority over member names. The parent keeps its unnamed input and never
submits an entry. `FormEvent::field_values` returns the ordered selection as
`Vec<String>` under the field name, alongside the existing native FormData.

The Base validator uses the first enabled invalid input in mount order. If all
enabled inputs are valid it uses the first enabled input. Disabled inputs keep
raw validity but do not participate in native blocking. Error focus targets
the first ordinary checkbox in the group. Pointer submission carries pointer
focus visibility to that target. A keyboard submission keeps visible focus.

`CheckboxGroupFieldOptions` supports synchronous validation on submit, on
blur and on change. Submit mode also revalidates on change after an attempted
submit. The context publishes dirty, touched, filled and focused state.
`CheckboxGroupFieldContext::apply_errors` presents a server response in the
current UI event and preserves first-invalid focus after a previous successful
submission. A selection change clears the displayed server errors. An
identical later response is delivered again.

`CheckboxGroupFieldContext::configure_error` connects the visual FieldError
and publishes the description relation to its members. Base-generated errors
enter the shadcn wrapper as authored children. Multiple messages therefore
use an unmarked, unindented list in their original order. The ordinary
`FieldErrorState::errors` path retains its deduplication, bullets and row gap.

The [Chromium and DX12 receipt](screenshots/checkbox-field-validation/summary.json)
covers the three synchronous validation modes in Nova and Vega, light and dark.
It compares change/blur timing before and after an attempted submit, logical
form values, native entries, disabled and required inputs, multi-message errors,
repeated server responses, focus, accessibility relations and control bounds.
Across 252 matched states, the 828 solid checkbox samples differ by at most
one 8-bit channel value. The 240 full checkbox crops differ by up to 22 at
edges. The 36 error-text regions have a maximum mean channel difference of
7.34. The worst dark scene uses the same solid red and row positions in both
captures. Chromium applies colored subpixel coverage while the native text
edges in these captures use grayscale coverage.

- [Chromium multi-message error](screenshots/checkbox-field-validation/browser-custom.png)
- [DX12 multi-message error](screenshots/checkbox-field-validation/native-custom.png)

General Base Field registration for other control
families remain open.

```powershell
cargo build --release --locked --features dx12 --example checkbox_field_validation
node reference/capture-checkbox-field-validation.mjs artifacts/checkbox-field-validation target/release/examples/checkbox_field_validation.exe
python tools/compare_checkbox_field_validation.py artifacts/checkbox-field-validation
```

## Asynchronous group validation

Use `CheckboxGroupFieldOptions::with_validation` to set a trailing change
debounce, an asynchronous validator, or both. The default options still
commit synchronous validation immediately. The debounce uses the existing
owner-scoped native frame deadline. Explicit validation and submission consume
a queued change deadline and commit immediately. In blur mode, a blur also
commits directly.

`CheckboxGroupAsyncValidator::new` runs its factory on the UI thread so it
can read the current selection and logical `FormFieldValues`. Return a
`Send` future with any required data copied into it. The future returns
`Ok(None)` when valid or `Ok(Some(messages))` when invalid. The renderer's
`AsyncResource` handles the worker task and passes a cancellation token to
the factory. The app registers `CheckboxGroupValidationCompletion` once
with `AppRunner::on_message`. Route each message to the live context for
which `owns_validation` returns true and call `apply_validation`.
The [native example](../examples/checkbox_async_validation.rs) uses that
message path and the ordinary Form submit button.

A new edit invalidates an older request before its replacement starts,
even while the new debounce is pending. Replacement and owner retirement
cancel the resource. Delivery rechecks both the latest request and the
representative input's configuration before changing native custom
validity, group feedback or accessibility relations.

A submit starts validation and reads the last settled logical field
validity. A pending result does not delay the submit. An earlier invalid
result still blocks and focuses the group. FormData continues to use the
successful physical inputs. Those inputs retain their individual validity
for native checks, while only the group drives submission for inputs
owned by the registered logical field in that same form.

The [asynchronous comparison](screenshots/checkbox-async-validation/summary.json)
runs the actual browser Promise and the native resource around the same
burst, stale completion, immediate submit and error recovery sequence.
It matches 64 states across Nova and Vega in light and dark mode, including
native validity, form entries, submission history, focus, accessible error
relations and control bounds. A cancelled debounce issues no duplicate request.
The 84 solid paint points differ by at most one 8-bit channel value. The 24
checkbox crops differ by up to 42 at raster edges. The screenshots use
the same resting paint condition with transitions disabled in both fixtures.

- [Chromium settled error](screenshots/checkbox-async-validation/browser-settled.png)
- [DX12 settled error](screenshots/checkbox-async-validation/native-settled.png)

```powershell
cargo build --release --locked --features dx12 --example checkbox_async_validation
node reference/capture-checkbox-async-validation.mjs artifacts/checkbox-async-validation target/release/examples/checkbox_async_validation.exe
python tools/compare_checkbox_async_validation.py artifacts/checkbox-async-validation
```

## Standalone Checkbox in Base Field.Root

Use `CheckboxRender::configure_validated` with `CheckboxFieldOptions` for a
standalone checkbox with field validation. The option `name` supplies the Field
name, with the control name from `FormContext::bind` as its fallback. Existing
form bindings see subsequent Field configuration. The visible Field wrapper
supplies layout independently.

`FormEvent::field_values().get::<bool>(name)` reads the rendered checked state.
Native FormData keeps the checkbox input's successful value and the optional
unchecked entry. A reset can change the input's checked state independently.
Blur validates the input's current checkedness, while explicit validation and
submission use the field's boolean value. A disabled checkbox is excluded from
the logical registration and successful native entries. An unnamed enabled
checkbox can still block submit through its Field validation.

The standalone and grouped controls share validation timing, native constraint
projection, dirty and touched state, external errors, and async cancellation.
For a missing checkbox with native custom validity, the pinned Base Field uses
the single native validation message on a non-onChange pass. The synchronous
and asynchronous validators read the same logical form values. A pending result
keeps the last settled logical validity for submission. Native input checks
continue to reflect required and custom validity.

Use `CheckboxFieldContext::configure_error` to attach a FieldError to the
control's accessibility description. The context can also apply server errors,
validate imperatively, and route `CheckboxValidationCompletion` from the
application message bus. The existing group completion alias uses the same
message type. Use `owns_validation` to route messages if an app uses both.

The [standalone comparison](screenshots/checkbox-standalone-field/summary.json)
matches 300 states across all three validation modes with Nova and Vega in
light and dark mode. Error-driven focus keeps the committed focus visibility.
The comparison measures pointer and keyboard submissions, 216 solid samples
with a maximum channel delta of 1, and 60 complete checkbox crops with a
maximum edge delta of 42. The scenario uses a horizontal visual Field. The
separate [Field child width comparison](#field-child-widths) covers vertical
and responsive Field layouts. See [automatic labels and descriptions](#automatic-checkbox-labels-and-descriptions)
for label lookup. The recorded difference between React whole-form rerenders
after reset and native local state updates remains open.

```powershell
cargo build --release --locked --features dx12 --example checkbox_standalone_field
node reference/capture-checkbox-standalone-field.mjs artifacts/checkbox-standalone-field/final target/release/examples/checkbox_standalone_field.exe
python tools/compare_checkbox_field_validation.py artifacts/checkbox-standalone-field/final --controls 1
```

## Automatic Checkbox labels and descriptions

Place native controls within `FieldRoot` to share a Base labelable scope.
`FieldItem` establishes a local scope for each group entry. Configure the
label and description with `FieldLabel::configure_base` and
`FieldDescription::configure_base`. The CheckboxGroup receives the outer
name and description, while each Checkbox can have its own label and a
description that includes the enclosing scope's messages. The ordinary
FieldLabel and FieldDescription configuration methods remain available
for authored visual composition.

The native label activates the registered checkbox. An explicit activation
target can still be supplied with `FieldLabelProps::target`. A disabled
checkbox keeps its label and accessible name, and its scoped native label
does not activate or focus it. An authored `semantic_labelled_by` reference
takes precedence over the scoped label. Use
`set_field_description_targets` on the Checkbox or CheckboxGroup to declare
description IDs that precede inherited descriptions. The same target is
published only once. Visible validation messages participate in their
own scope and keep the existing explicit FieldError connection.

The previous item scope supplied availability only. The labelable
projection resolves live membership at the renderer's committed layout
boundary. It caches the tree, registration and source-presence revisions.
Unmounted participants and old associations are retired, and a replacement
label can activate the retained control without reconnecting it manually.
Form and Checkbox validation continue through their respective configure APIs.

The [Field associations comparison](screenshots/checkbox-field-labels/summary.json)
matches 52 stand-alone and grouped states across Nova and Vega in light and
dark mode. Chromium accessibility and Windows UI Automation agree on the
effective names and descriptions. The comparison also covers local label
activation, authored references, nested descriptions, removal and remount,
and a disabled item. The 120 solid checkbox color samples match exactly.
The 36 full checkbox crops retain a maximum channel delta of 42.

```powershell
cargo build --release --locked --features dx12 --example checkbox_field_labels
node reference/capture-checkbox-field-labels.mjs artifacts/checkbox-field-labels/final target/release/examples/checkbox_field_labels.exe
python tools/compare_checkbox_field_labels.py artifacts/checkbox-field-labels/final
```

## Focus-only Field labels

Pass `FieldLabelMode::FocusOnly` to `FieldLabel::configure_base_with_mode` to opt
into Base UI's non-native label behavior. The label remains the registered
accessible name source. A pointer press holds the current focus, and release
on the label moves focus to the available target without toggling its value.
Use the target's keyboard actions to change its value. A disabled or missing
target leaves focus with its current owner.

A native button asks for a visible focus ring on a new focus transfer.
Checkbox's default hidden input redirects to its visible control, so that
path inherits the current focus's visibility. An already focused target
keeps that visibility. The implementation uses the renderer's committed
focus state during the existing click transaction and performs no synthetic
pointer or key input.

The [focus comparison](screenshots/field-label-focus/summary.json) matches
152 interaction states across both root kinds and the light and dark Nova
and Vega themes. It covers pointer down and release, keyboard focus transfer,
Space, disabled and orphan labels, mode changes, and a nested button that
keeps its own click without moving focus to the labeled checkbox. Chromium
and Windows UI Automation match on the accessible name at 32 checkpoints.
The 512 focus ring and border samples have a maximum channel delta of 1.
The maximum channel delta across the 32 full checkbox crops is 42.

```powershell
cargo build --release --locked --features dx12 --example field_label_focus
node reference/capture-field-label-focus.mjs artifacts/field-label-focus/final target/release/examples/field_label_focus.exe
python tools/compare_field_label_focus.py artifacts/field-label-focus/final
```

## Field child widths

A vertical Field gives each immediate source child a full-width declaration.
A responsive Field uses that declaration below the nearest FieldGroup's 448 px
content-box breakpoint. The row uses automatic widths. Horizontal Field uses
its children's regular width declarations. Explicit widget widths take
precedence and remain live across both responsive layouts.

Component widths are native defaults. The layout tree applies the Field rule
to the same child identities after source-tree resolution and restores their
current defaults on reparenting. The checkpoint corrects the former reliance
on per-control styling, which missed arbitrary immediate children and replaced
the source responsive auto width with a fixed checkbox width. The checkbox's
border and mounted indicator contribute its intrinsic width.

The [Chromium and DX12 field comparison](screenshots/field-child-width/summary.json)
matches 20 layouts and 200 component states across Nova and Vega in light and
dark mode. The matrix crosses the 448 px content-box breakpoint in both
directions, updates explicitly sized children, and exercises both intrinsic
checkbox widths. The 560 paint samples differ by at most two channel levels.
The 80 checkbox crops retain a maximum channel difference of 42 on edges.

```powershell
cargo build --release --locked --features dx12 --example field_child_width
node reference/capture-field-child-width.mjs artifacts/field-responsive-width/final target/release/examples/field_child_width.exe
python tools/compare_field_child_width.py artifacts/field-responsive-width/final
```
