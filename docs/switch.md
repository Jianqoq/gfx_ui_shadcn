# Switch surface and form

The former Switch used the painted track for pointer hits. The official
pseudo-element extends from the track's padding edge. The one-pixel border
makes the measured extension 11 logical px on each horizontal side and
7 px on each vertical side. An absolute, half-open hit area now participates
in native hit traversal and ancestor clips. The same Switch root owns
activation and focus. The visual and accessibility bounds stay at 32 × 18.4
px or 24 × 14 px. The disabled surface reports the forbidden cursor and
blocks pointer input. A disabled or read-only click leaves the value intact.

The track, thumb position and opacity use native Motion with the installed
recipe's 150 ms cubic-bezier(0.4, 0, 0.2, 1) timing. The thumb foreground
changes immediately, matching the thumb's transform-only transition. Vega
adds its 5% black shadow with 1 px vertical offset and 2 px CSS blur.
The native Switch contract is verified across both styles and color modes.

## Validation

Real Chrome and DX12 windows ran the same nine steps in Nova and Vega,
both light and dark. The 36 states agree on activation, focus, required
validity, submitted entries and the split between live Switch state and
the checkbox input after reset. The next Space restores the hidden input
without emitting a root change. Enter then emits one change and unchecks
the root. Both Switch sizes also have focused tests for hit bounds and
actual midpoint travel through native Motion.

The [comparison report](screenshots/switch-surface/summary.json) records 20
settled frame pairs and 100 control regions. The largest mean RGB error across a
region is 1.22 on a 255-level scale, and the greatest single-channel error
is 33 at the antialiased edges. Maximum measured geometry difference is
0.01 logical px.

- [Vega light browser](screenshots/switch-surface/browser-vega-light-focus.png) · [Vega light native](screenshots/switch-surface/native-vega-light-focus.png)
- [Vega dark browser](screenshots/switch-surface/browser-vega-dark-focus.png) · [Vega dark native](screenshots/switch-surface/native-vega-dark-focus.png)

The [FieldLabel comparison](field-label.md#descendant-focus-and-layout)
verifies the pinned focus cascade with a wrapped Field, a bare Label and an
unrelated native button. Both the wrapped label and a keyboard-focused
Switch draw their own rings. Invalid Switches retain their destructive
ring throughout the sequence.

The size selector on Switch takes precedence over the general child width
on Field. Treating the track width as a fallback let a vertical Field stretch
the track, focus ring and hit area across the row. The Switch now declares
its size directly. This fixes the width at its source without clipping the
ring or changing Field sizing for other controls. A caller can still set a
custom width after configuration. The regression in `tests/switch_surface.rs`
checks both sizes across all three Field orientations and an explicit width.

## Inline direction

The former thumb always began at the left inset and translated toward the
physical right. The nearest authored layout direction now chooses the
flex row's inline start. The installed RTL utility independently changes
the sign of the checked translation. Only the translate property
transitions, using the same native Motion track as an ordinary toggle.
A Base UI DirectionProvider supplies context without setting a visual
direction. Native Switches read authored direction through
`LayoutDirectionProvider`.

The pinned [shadcn RTL transformer](https://github.com/shadcn-ui/ui/blob/24a16429815cc4d691f38b49d0f4ffc11a9daef4/packages/registry/src/transformers/transform-rtl.ts)
adds the negative RTL variant for both sizes. Its Tailwind selector can
match an outer RTL declaration through an explicit inner LTR override.
That inner control keeps its left inline start and can paint its checked
thumb outside the track, matching the observed browser recipe.

The [direction comparison](screenshots/switch-direction/summary.json)
covers 28 settled states in four Nova/Vega light/dark browser and DX12
window pairs. It verifies the context-only change, a live RTL change with
the control focused and checked, Space, a click in the expanded hit area,
the disabled small Switch and return to LTR. Maximum geometry difference
is 0.013 logical px. A focused regression checks inline reanchoring and
compares both native thumb positions at 75 ms with Chromium samples. The
settled paint comparison samples 70,392 pixels with a maximum single-channel
difference of 23.

- [Nova light browser](screenshots/switch-direction/browser-nova-light-layout-rtl.png) · [Nova light native](screenshots/switch-direction/native-nova-light-layout-rtl.png)
- [Vega dark browser](screenshots/switch-direction/browser-vega-dark-rtl-space.png) · [Vega dark native](screenshots/switch-direction/native-vega-dark-rtl-space.png)

## Authored roots

Use `SwitchRender::<MyWidget>::build(ctx)` with `configure_render` to use a native
widget as the Switch root. Its widget ID owns focus, semantics, labels and the
change action throughout reconfiguration. The built-in `Switch::configure` uses
the same recipe with a Rect root. Both use `CheckableState` and `CheckableEvents`.

Set `SwitchRenderProps.native_button` when the authored root represents a
button. A disabled native button cannot receive focus. A disabled nonnative
root leaves the tab order and accepts programmatic focus without toggling.
A disabled ancestor FieldSet gates the native button and hidden input. A
nonnative root in that FieldSet still toggles through Base's synthetic input
click and contributes no successful form entries until the FieldSet is enabled.

The former convenience Switch always built a Rect and replaced its widget
handlers during configuration. The retained root keeps its authored handlers
and owns a separately scoped component action. Pointer activation runs the
authored click before the Switch change. Enter/Space on a native button and
Enter on an anchor use that same click route. The custom-root keyboard
fallback and anchor Space run the component action directly. The expanded hit area continues to participate in normal paint and
hit order, so a higher painted child can receive the pointer and bubble its
click to the root. Live recipe data attributes are available to structural
selectors and can be overridden through `SwitchRenderProps.attributes`.

A disabled nonnative root can retain focus and its focus ring. The Switch's
opacity transition now fades the whole retained root as one paint group.
The group includes the track, thumb, exterior ring, and caller-owned
children that paint outside the layout box.

The [authored root comparison](screenshots/switch-render-root/summary.json)
checks both root policies in Chrome and DX12 for Nova and Vega in both modes.
The same steps cover Enter, Space, authored child clicks, the extended hit
area, cancellation, read-only, directly disabled and FieldSet-disabled
states, retained identity, and actual form entries.

- [Nova light browser](screenshots/switch-render-root/browser-nova-light-native-enter.png) · [Nova light native](screenshots/switch-render-root/native-nova-light-native-enter.png)
- [Vega dark browser](screenshots/switch-render-root/browser-vega-dark-disabled-custom.png) · [Vega dark native](screenshots/switch-render-root/native-vega-dark-disabled-custom.png)

## Authored default actions

Supply a `SwitchRenderLink::new(href, navigate)` through `SwitchRenderProps.link`
to describe an authored anchor. The widget keeps its Switch role and exposes
the anchor's URL. The destination callback represents the anchor's native
default. Use `SwitchRenderProps.form` on a native button root to choose submit
or reset, an explicit form owner, submitter name/value, and validation policy.
The regular native button has an inert default.

A writable Switch consumes the native default before making its change
proposal. Read-only Switches leave that default available. Cancelling a checked
proposal never resumes the default. An authored activation callback can call
`event.prevent_component_action()` to skip the Switch action or
`event.prevent_default()` to skip navigation/submission/reset. Both flags can be
set on the same activation. This fixes the original conflation of the two
actions when the Switch change was installed as the native default. A native
disabled button suppresses the click entirely. An aria-disabled anchor can
still deliver an authored click and its Base handler cancels navigation.

The [default-action comparison](screenshots/switch-authored-defaults/summary.json)
compares 96 real Chrome/DX12 states across Nova and Vega in both modes.
It verifies event order, cancellation, navigation, explicit and implicit
submission, disabled FieldSet behavior, reset, and native FormData. The native
fixture registers its authored listener after Switch configuration to verify
its precedence. A regression also checks that rejection of a foreign form
owner leaves a previously committed anchor intact.

- [Nova light browser](screenshots/switch-authored-defaults/browser-nova-light-anchor-enter.png) · [Nova light native](screenshots/switch-authored-defaults/native-nova-light-anchor-enter.png)
- [Vega dark browser](screenshots/switch-authored-defaults/browser-vega-dark-readonly-submit.png) · [Vega dark native](screenshots/switch-authored-defaults/native-vega-dark-readonly-submit.png)

## Whole-root opacity and native labels

The former Switch faded its track separately and emulated the ring opacity
by reducing the ring color's alpha. Authored overflow stayed opaque and
the antialiased track/ring overlap blended twice. Bind the existing native
Motion output to the real widget's `bind_subtree_opacity` scope. The one
composite includes authored native children, the track and the exterior
ring. The exterior ring now uses the track's native outside-only paint,
sharing its rounded geometry and retained paint bounds. The surface paints
below ordinary authored foreground content.
The group stays inside explicit ancestor clips, preserves the layout and hit
bounds, and leaves siblings and portals in their own paint scopes. Re-enabling
the root retires the retained layer when the opacity reaches one.

The [opacity and label comparison](screenshots/switch-opacity/summary.json)
exercises both themes in Nova and Vega. It samples two opaque authored
children that overlap outside the Switch box. The authored-root comparison
checks the four solid sides of each focus ring within one RGB step. Rounded
edge pixels can differ by up to 33 steps from Chromium's coverage. The original native frame
leaves them undimmed. The new frame applies half opacity to the final
overlap, and a separate sibling remains fully opaque. Twenty frame pairs
capture the unfocused, focused, disabled, and re-enabled cases.

The same matrix exercises an adjacent label for a native button root and a
label wrapping the actual authored button. It compares checked state, disabled
state, and the label target. Browser role queries check both names. Native
snapshots verify labelled-by relations to the real Label nodes. Direct
activation of the wrapped Switch changes the value once, and disabled labels
leave their switches unchanged.

- [Nova light browser](screenshots/switch-opacity/browser-nova-light-disabled.png) · [Nova light native](screenshots/switch-opacity/native-nova-light-disabled.png)
- [Vega dark browser](screenshots/switch-opacity/browser-vega-dark-disabled.png) · [Vega dark native](screenshots/switch-opacity/native-vega-dark-disabled.png)

## Windows accessibility

An HTML button's associated Label provides a fallback after its authored name and
explicit label references. The same Label on a nonnative Switch is exposed through
Base UI's generated label reference. Previously both forms wrote the same native
relationship and the visible label replaced the native button's explicit name.
Publish component-managed associations separately from authored references. The
Switch sets fallback priority for its native-button root. Removing the explicit
name restores the linked Label without replacing the Switch or its activation route.
See the [HTML accessible-name rules for buttons](https://www.w3.org/TR/html-aam-1.0/#button-element-accessible-name-computation).

The [platform receipt](screenshots/switch-accessibility/summary.json) compares
Windows UI Automation with Chromium AX. Its four phases exercise an explicit
name, a sibling Label before and after removal of the explicit name, wrapping
and adjacent labels, and readonly and disabled states. Real UIA Toggle operates
on writable switches. A readonly Switch retains its value and enabled state,
while UIA rejects a disabled Switch's Toggle call. The receipt verifies
`IsRequiredForForm` against the installed Switch's authored `aria-required`
declaration, including a readonly root and a live native-button update. It
records Chromium's omitted AX `required` field separately. Runtime IDs
remain stable. Headed Chrome also publishes the required property for the
readonly Switch through UIA.
[UIA property mapping](https://www.w3.org/TR/core-aam-1.2/#ariaRequiredTrue)

The Windows provider audit has one open read-only property difference. Query
`UIA_AriaPropertiesPropertyId` on the fixture's “Send receipts” Switch.
Chrome's Windows provider includes `readonly=true`. The fresh capture records
the difference directly in all four phases. AccessKit 0.35.2 has no branch for
this property in its UIA serializer, and the upstream main serializer also
omits it. The native semantic tree publishes read-only metadata and UIA Toggle
leaves the value intact. This missing projection remains an acceptance gap.
The remaining 36 platform state comparisons pass on the new renderer, and
the separate Label fixture also retains its eight matched names and four
editable values.
[UIA read-only mapping](https://www.w3.org/TR/core-aam-1.2/#ariaReadonlyTrue) ·
[Locked AccessKit serializer](https://github.com/AccessKit/accesskit/blob/f3026222559c7f5f46d8f25cb7404de68eb149f0/adapters/windows/src/node.rs#L437-L529) ·
[Current platform receipt](screenshots/switch-generated-label-uia.json).

Label and FieldLabel publish their visible text as the first piece of their
semantic content. A generated Switch reference can then read the enclosed control
and any following semantic text in authored order. When traversal reaches the
Switch, its own name contributes without reopening the outer Label reference.
An explicit name on the Label takes precedence. Native-button Label fallback
reads the surrounding content and excludes the button's subtree. This preserves
both kinds of wrapping label while the renderer publishes one resolved name.

For a nonnative Switch, the generated reference selects the direct wrapping
Label first, then an explicit Label immediately following the generated input,
then the first association in authored order. The input is a source sibling of
the Switch root. Native layout hosts inside Label and FieldLabel preserve the
authored parent and sibling topology. Native buttons still combine their
ordered fallback labels. Every associated Label keeps its activation route.

The renderer now carries the selected association policy through native text
resolution. A generated reference reads the wrapped Switch's own authored name
in source order, including the adjacent caption text. The former shared
fallback exclusion dropped that authored name even though it was present in
the semantic snapshot. Native-button fallback still excludes the enclosed
control's subtree, and authored references retain their existing precedence.
The renderer regression compares generated, authored and native fallback
routes on the same retained nodes.

An authored label reference suppresses the generated reference on nonnative
roots. The explicit targets contribute text in declaration order. An empty
declaration or one with only missing targets leaves the authored fallback
name available. Clearing the declaration restores generated-label selection.
The previous snapshot selected the generated label after filtering the
explicit references. At that point it could no longer distinguish an empty
declaration from an absent one. The renderer now selects the applicable rule
before filtering targets. The platform receipt also verifies that changing
the reference preserves checked state and runtime identity.

The Windows matrix covers all three generated-reference branches with multiple
labels, native-button fallback, and activation of both competing adjacent
labels. The semantic regressions also reorder retained siblings, remove a
blocking source element, toggle native-button mode and add an authored wrapper
over a native layout host.

The same platform receipt covers hiding and restoring a selected Label. An
explicit reference to the hidden Label reads its text and its hidden child's
text without exposing the Label as a UI Automation node. Showing the Label
restores the name from visible content. The native button's HTML-style Label
fallback includes only visible associated Labels. The visibility changes
preserve the Switch value and runtime identity.

```powershell
cargo build --release --locked --features dx12 --example switch_accessibility
node reference/capture-switch-accessibility.mjs artifacts/switch-accessibility target/release/examples/switch_accessibility.exe
```

```powershell
cargo build --release --locked --features dx12 --example switch_opacity
python tools/capture_switch_opacity.py --exe target/release/examples/switch_opacity.exe
```

```powershell
cargo build --release --locked --features dx12 --example switch_authored_defaults
python tools/capture_switch_authored_defaults.py --exe target/release/examples/switch_authored_defaults.exe
```

```powershell
cargo build --release --locked --features dx12 --example switch_render_root
python tools/capture_switch_render_root.py --exe target/release/examples/switch_render_root.exe
```

```powershell
cargo test --release --locked --features dx12 --test switch_surface
cargo build --release --locked --features dx12 --example switch_surface
python tools/capture_switch_surface.py --exe target/release/examples/switch_surface.exe
```

```powershell
cargo test --release --locked --features dx12 --test switch_direction
cargo build --release --locked --features dx12 --example switch_direction
python tools/capture_switch_direction.py --exe target/release/examples/switch_direction.exe
```

## Display-scale comparison

The existing browser and DX12 scene also compares the initial and checked
states at 100%, 125%, 150% and 200% across Nova and Vega in both color modes.
The native captures use independent physical targets with the same logical
layout. The real-window sequence covers the keyboard focus ring, activation,
disabled/read-only behavior and form reset. The explicit-scale surfaces cover
painted track, thumb and validation ring.

Run with `SHADCN_SWITCH_SCALES=1` and use the same
`tools/capture_switch_surface.py` command above. The receipt records solid
samples, the destructive border's edge and the full-region RGB differences
for each frame.

The previous renderer fitted the already-scaled Switch directly to device
pixels. At 150% the Nova light validation border began at physical row 218
instead of the browser's partially covered row 217, and the nominal 1px
stroke filled two whole rows. A Chromium probe with fractional layout
origins confirmed that CSS snaps layout edges before applying the device
scale. The track and thumb opt into the renderer's layout grid, with
the original transform applied after fitting. The same fitted box owns
the paint, border and clip. Pill corners follow the fitted size, while
flex geometry, the pointer area and accessibility retain their exact
logical coordinates. The thumb keeps continuous fractional motion.

All 32 frame pairs now pass the edge check and the regional paint limits.
The largest regional mean RGB difference falls from 10.20 to 1.02 channel
levels, and the maximum deviation across 448 solid samples is 1. The
formerly offset border now begins at row 217 in both engines. Rounded
antialiasing and shadows account for residual edge variation (peak 28).

[Scale receipt](screenshots/switch-display-scales.json) ·
[Nova native 150%](screenshots/native-switch-scale-nova-light-initial-1.5.png) ·
[Nova Chromium 150%](screenshots/browser-switch-scale-nova-light-initial-1.5.png) ·
[Vega native 200%](screenshots/native-switch-scale-vega-dark-expanded-2.png) ·
[Vega Chromium 200%](screenshots/browser-switch-scale-vega-dark-expanded-2.png).
