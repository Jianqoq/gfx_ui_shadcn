# Full registry parity

The pinned inventory has 64 native components and 387 public exports. Each entry in the inventory
below has Windows desktop acceptance evidence. The registry audit checks these references against
the pinned source, and the individual component notes describe their tested interactions and
platform differences. The architecture, milestones and older counts below describe earlier
checkpoints. Use the inventory table or `python tools/audit.py --complete` for current status.

The last desktop acceptance covered Scroll Area. Its locked DX12 run compared 1,428 interaction
states across 160 windows, including the stationary pointer cases. The acceptance used Nova and
Vega in light and dark mode and backed-surface scales from 100% to 200%.
[Scroll Area acceptance and platform scope](scroll-area.md#windows-desktop-acceptance)

## Current native foundation

The independent crate resolves gfx_ui from its private Git repository and Tileink from a pinned
Git version. It has no gfx_components dependency. Nova/Neutral/Inter matches DEFAULT_CONFIG;
Vega has separate size recipes. Release tests and native acceptance scenarios cover the implemented foundation, including separate Nova/Vega Field, Label and ButtonGroup runs.
The screenshot below is native gfx_ui rendering, not an HTML view.

![Native foundation](screenshots/native-foundation.png)

Remaining foundation work includes transition cases, shared text rendering and
full form composition.
Standalone [Separator](separator.md) and [Label](label.md#native-acceptance) passed
layout, paint and accessibility review.
Other component families retain their own parity gates.

## Native checkable controls and progress

Checkbox, Switch and every exported Progress part now have native implementations, release
semantic/edge tests and a real light/dark window acceptance scene. Checkbox passed
[Windows desktop acceptance](checkbox.md#windows-desktop-acceptance). Switch and Progress remain
`in_progress`. The native scenario checks pointer/Space/Enter activation, disabled Tab skipping,
read-only state, mixed semantics, progress independence, group opacity and the uncropped outer
validation ring. The [Checkbox pointer surface](checkbox.md) covers the expansion from the
padding edge, clipping, disabled focus preservation and a single change notification.
The standalone [Switch comparison](switch.md) covers the extended pointer surface,
native Motion, Vega shadow and actual Form reset in Nova and Vega across light and dark modes.
The [FieldLabel comparison](field-label.md#descendant-focus-and-layout) covers keyboard focus across
wrapped and bare labels, unassociated descendants, and the Switch validation ring.
The [Switch direction comparison](switch.md#inline-direction) covers live LTR and RTL scope
changes, keyboard and pointer input, and retained thumb animation.
The [authored Switch root comparison](switch.md#authored-roots) covers native-button and
nonnative availability, scoped event cancellation, retained composition and successful form
entries in Nova and Vega. The [Switch default-action comparison](switch.md#authored-default-actions)
covers anchor navigation, native submit/reset, implicit Enter and independent cancellation in
96 Chromium/DX12 state pairs. The [root opacity and native-label comparison](switch.md#whole-root-opacity-and-native-labels)
covers collective alpha over authored overflow, native button label forwarding, and a separate
painted sibling in 36 state pairs and 20 frame pairs. The remaining gates are tracked in each
component's documentation.

The [Switch Windows accessibility comparison](switch.md#windows-accessibility)
checks UIA names, Toggle actions, enabled and focusable state. It compares UIA's
required property with the installed recipe's declaration. The capture covers
a wrapping Label's child name, text order, live renaming,
native-button subtree exclusion, multiple-label selection, and text reached by
direct references to hidden Labels. It also checks authored label-reference
order, missing and empty declarations, and restoration of generated naming.

![Native control states](screenshots/native-controls.png)

## Carousel

The Windows DX12 comparison covers Nova and Vega in light and dark, with 76 standard
interaction states across grouped and vertical layout, RTL looping, resize, and short-content
fallback. An additional 28 touch states cover single-axis, cross-first, multi-contact, and
editor-started gestures, including role descriptions from Windows UI Automation. Custom DOM
observer timing, the browser installer's optional RTL rewrite, and other native platforms
remain outside the acceptance scope. [Carousel acceptance details](carousel.md)

## Code Block

Native preformatted text shares one selection buffer across plain and styled lines. The
Nova/Vega comparison covers wrap, scrolling, copied text, numbered diff lines and RTL chrome.
Thin scrollbar presses ease and repeat through native Motion. Shift-click centers and
captures the thumb.
[Code Block checkpoint](code-block.md)

## Trace

The eight Trace parts compose static lines, native actions and links, and retained
disclosures. See [Trace](trace.md) for the running gradient and height transition invariants
and the browser comparison.

## Drawer

The Windows DX12 acceptance covers all four swipe directions, modal and nonmodal focus,
measured snap points, nested surfaces and Motion settlement. The comparison covers 196
desktop states and 96 raw-touch states across Nova and Vega. Windows also tests cancellation
when a second contact arrives. [Drawer acceptance and remaining differences](drawer.md)

## Sidebar

Sidebar uses independent desktop and mobile disclosure state, native menu parts, and a
real modal Sheet on narrow windows. The pinned Nova and Vega fixtures run the same
navigation, tooltip, scrolling, and viewport changes in both environments.
[Sidebar checkpoint](sidebar.md)

## Sonner

The native Toaster renders Sonner 2.0.7's stacking, placement, rich colors, keyboard
collapse and pointer dismissal on gfx_ui. The pinned browser fixture and DX12 windows
cover wide and mobile Nova/Vega scenes. See [Sonner](sonner.md) for measured evidence
and the remaining custom presentation, RTL text and assistive announcement gates.

## Chart

The six native Chart parts share a typed configuration and retained Canvas plot. The Windows
DX12 acceptance covers grouped and stacked bars, lines, stacked areas, pies, radar, and radial
bars with 112 screenshot pairs, 336 keyboard states, and 56 real touch states. Windows UI
Automation exposes the corresponding tooltip text as a read-only value. See [Chart](chart.md)
for reproduction and scope differences.

## Independent official browser reference

`reference/` compiles the pinned upstream component files and their exact Nova/Vega CSS, using
Base UI 1.6.0, React 19.2.3 and Lucide 0.474.0 from the official package manifest. It is a development
acceptance harness, excluded from the Rust package; no browser/React runtime is linked into gfx_ui.
It records real computed sizes/colors and runs the same pointer/Space/Enter/read-only checks as
the native controls scene. Reference snapshots include the official base resets and radius variables.

The baseline confirms 16px checkboxes, both switch sizes, and the default 4px Nova progress track.
The [Checkbox Field opacity comparison](checkbox.md#disabled-fill-in-a-field) covers standalone
fill and the shared native disability rule in a Field, with live Checkbox, Switch, native Button,
Input and FieldSet changes. Card ring/footer geometry now matches the source layout semantics.
The [Checkbox motion comparison](checkbox.md#checked-and-focus-transitions) covers intermediate
Nova color and Vega shadow samples using the same native Motion driver as Toggle.
The [authored-root comparison](checkbox.md#authored-roots) adds native button, anchor and
custom-root keyboard, focus and associated-form contracts.
The [selector paint comparison](checkbox.md#resolved-selection-paint) covers authored data,
invalid border precedence and inherited ink with direct crop and stroke coverage measurements.
The [Checkbox group comparison](checkbox.md#checkbox-groups) covers select-all and mixed
restoration, disabled children, callback vetoes, controlled values, focus and native form reset.
The [Checkbox group Field comparison](checkbox.md#checkbox-group-field-validation) covers
three validation modes, independent native constraints, logical form values and error content.
The [asynchronous Checkbox comparison](checkbox.md#asynchronous-group-validation)
covers native debounce, stale completions and submission during pending validation.
Native font metrics and the remaining component/transition cases still require comparison.
These observations are recorded differences, not silently accepted completion claims.

![Official browser control states](screenshots/browser-controls.png)

![Official browser foundation](screenshots/browser-foundation.png)

## Button state and motion reference

Button now includes reactive expanded/invalid state, Link hover underlines, disabled opacity,
inline/icon-only sizes and retargetable color/opacity/pressed transitions. Real native and pinned
browser tests assert pointer hold outside, Space vs Enter pressed visuals and popup suppression.
The browser matrix caught dark Outline/Ghost selector precedence errors; regression tests now
cover the actual computed styles. Failed SVG reconfiguration is atomic and covered by regression.
Instance-local styles can override the resolved color and layout values through ButtonStyle.
Application geometry sources now refresh padding, font/icon metrics and square sizing through a
separate metrics dependency list; paint changes do not reshape the button. Invalid live geometry
retains the last valid layout and recovers, and teardown retires both dependency sets.
The native example and source-installed test exercise the public interface. [Custom Button styles](button-style.md)
ButtonContent adds caller-owned native children as direct flex items and preserves their
identity through reconfiguration. The Nova/Vega light/dark oracle compares nested icon
markers, live padding changes, explicit SVG sizes, ink, RTL and Space activation. A nonnative
Button also reports its authored source identity to source-sensitive selectors.
The same recipe can style a native link with application-owned navigation. The
Chromium anchor and native link share Tab, Enter, Space and pointer expectations.
[Authored Button content](button-style.md#authored-button-content)
[Styling a native link](button-style.md#styling-a-native-link)

ButtonRender applies the recipe to the caller's native surface and keeps that surface's
identity, children and activation callbacks through a recipe update. The authored-root
comparison covers submit buttons, custom elements, and anchors. It checks independent
cancellation of the component action and native default, restores the authored default when
a submitter retires, and verifies anchor keyboard, pointer, and disabled behavior.
The [native scene](../examples/button_render_root.rs) compares the four Nova/Vega and theme
combinations against the pinned [Chromium capture](../tests/fixtures/button-render-root-browser.json).
The [Button font raster matrix](button-font-raster.md) measures 192 labels across
stock, grayscale and raw Chromium output and three native DX12 profiles. Root and label
geometry agree within 0.012 logical px. The renderer now keeps the horizontal
glyph phase, reducing median grayscale ink-centroid movement error from 0.499px
to 0.037px. Raw glyph coverage agrees within 1.1% after platform text corrections
are disabled. The remaining grayscale weight difference follows the measured
browser luminance bins and native continuous coverage policy.

Authored plain text supplies a Button name when an explicit name is absent.
Earlier validation rejected the unnamed properties before considering visible
children. Applying the shared renderer's name fallback closes the gap for
ButtonContent, rendered roots and styled links. Windows UI Automation and
Chromium agree on 12 name and role readings in the four supported profiles.
The source-install consumer verifies the copied component's fallback as well.
[Native platform names](screenshots/button-uia-names.json)

![Native button states](screenshots/native-buttons.png)

![Official browser button states](screenshots/browser-buttons.png)

## Badge render roots

The Badge recipe applies directly to a caller's native root and retains the
convenience label and SVG API. The Nova and Vega comparison covers six variants,
passive, anchor and button roots, raw and aliased SVGs, both icon edges, RTL, invalid
state, unwrapped clipping, in-flow Link decoration with originating color, anonymous literal
whitespace and icon-only layout, actual focus outlines and live padding and radius transitions.
Badge is verified on Windows. Source installation, platform accessibility, four display scales,
and authored selection paint are covered. [Badge contract and evidence](badge.md)
The root-owned native document resolves inherited host policy, fences Input pseudo-content,
and preserves command ownership during cross-buffer drags and Shift-click. Source cases
exercise atomic All, Portal order, and active and inactive selection paint.
[Document selection](document-selection.md)

## Ratio containers and keyboard hints

AspectRatio keeps arbitrary content and overflow on a single root. It supports automatic sizing
for degenerate ratios, either dimension driving the other, both authored sizing boxes and a
caller-overridable slot marker. The 70-case matrix agrees exactly with the stock Taffy tree. It
contains 38 Chromium matches and 32 documented, accepted Taffy differences. AspectRatio is
verified with those exceptions. [Source contract and matrix](aspect-ratio.md)

Kbd and KbdGroup now use the actual source roots for arbitrary composition, inherited text/SVG
styling, live ancestor Tooltip selectors, slot attributes and RTL layout. Pointer-inert hints keep
keyboard activation and allow explicit Auto children. Four native/browser interaction scenes,
seven regression tests and the independent source-install consumer verify the supported
Nova/Vega contract. The 88-box difference is at most 0.019531px; 24 background samples differ by
at most one channel step. Kbd is verified. [Source contract and captures](kbd.md)

![Native layout parts](screenshots/native-layout-parts.png)

![Official browser layout parts](screenshots/browser-layout-parts.png)

## Native loading indicators

Skeleton's DynChildren is the surface and direct layout root. Use `skeleton.root.handle()` for
runtime children or declare static children under Skeleton. Style the layout via `root` and
the paint via `root.surface_mut()` after configuring the theme. Both child forms share the
same opacity group, including ordinary content beyond the box. An authored Button remains
a separate Tab stop and responds to Space and click during the pulse. The default slot marker
can be overridden, removed and restored through DataAttributes on that same root.

Spinner's SVG and Status semantics occupy the same root. Use `spinner.root.current_color`
for explicit paint. The default reads the nearest text color when it is solid and uses theme
foreground as the fallback. The narrow-row test resolves a 10 × 16px box with an authored zero
minimum width. The actual center stays fixed under rotation. The icon source is retained
across themes and SVG paint stays cached across rotation frames.

The native window lifecycle test verifies idle after hiding or explicitly setting Instant
motion, and animation resumes after showing with motion enabled. The pinned CSS retains its
decorative animation under Chromium's reduced-motion emulation. Instant is an explicit native
application policy.

The Nova and Vega light/dark comparison covers four sampled animation frames, direct child
layout, an overlap, overflow and live inherited color. Across 112 layout boxes the largest
difference was 0.000011px. Across 144 Skeleton surface and child samples the largest RGB delta
was one. The manual review covered the actual shape, opacity and overflow.

Spinner uses the pinned Lucide vector unchanged. The old native 0.25px flattening tolerance
reduced its 10px stroke from 16.25px² to 15.04px² before rasterization. The renderer now
limits SVG curve tolerance to 0.05px. The native pixel coverage is within 0.4% of the source
outline across the sampled frames. Chromium's pixel coverage still differs by up to 7.3%,
with at most a 0.127px shift in the stroke centroid. The remaining difference is in the
rasterized edges. The reviewed shape, rotation center, stroke width, color and layout match
the source. The renderer's GPU regression covers 10px, 16px and 32px across three DPI scales
and three rotations on the retained and immediate paths.

Chromium exposes a named, polite, atomic status with a one-second animation. Windows UI
Automation reports `StatusBar`, `Loading` and `LiveSetting=Polite` with no focus or invoke
action. The native accessibility mapping separately verifies the atomic flag. Skeleton and
Spinner are verified for the supported Nova/Vega profiles.

Run `node reference/capture-loading-composition.mjs`, then the release `loading_composition`
example with `SHADCN_CAPTURE=1`, `SHADCN_STYLE=nova|vega` and `SHADCN_MODE=light|dark`.
Compare with `python tools/compare_loading_composition.py`.

![Native Nova light at half opacity](screenshots/native-loading-composition-nova-light-1000.png)

![Official Nova light at half opacity](screenshots/browser-loading-composition-nova-light-1000.png)

![Native Vega dark at half opacity](screenshots/native-loading-composition-vega-dark-1000.png)

![Official Vega dark at half opacity](screenshots/browser-loading-composition-vega-dark-1000.png)

![Native loading indicators](screenshots/native-loading.png)

![Official browser loading indicators](screenshots/browser-loading.png)

## Native editable surfaces

The pinned renderer now exposes a shared TextEditHandle for independent input controls. Core
regressions cover buffer identity, first/later property application, original line endings,
UTF-8 editing, stale cursors and selection-only movement without layout invalidation. No legacy
component implementation is used. The matching official Input/Textarea browser scene establishes
sizes, disabled/readonly/invalid visuals and real Windows Chrome editing behavior, with executable
assertions for emoji/combining-character deletion and multi-line text insertion into an input.
Input and Textarea now have retained native skins/controllers, semantic and transaction edge
regressions, and real native acceptance for Unicode deletion, undo, IME, disabled Tab skipping,
read-only input, long-text caret scrolling and textarea resizing. The light/dark native baseline
matches the reference geometry. Callback cancellation, reentrant changes, retired sources and
failed reconfiguration are covered independently of the rendered fixture.

The [password checkpoint](password-input.md) adds protected native presentation, live concealment,
source/form values, Unicode selection and reset privacy. Independent Input/Textarea value-assignment
and grouped-undo sequences exercise the same shared editor. Default optical-sizing differences
remain explicitly unmatched; the separate optical-none comparison does not hide that boundary.

The [editor viewport comparison](screenshots/text-field-sizing-comparison.json) uses both themes
in Nova and Vega at 640 and 920 px. Textarea's wrapped placeholder now contributes its measured
height only while the value is empty. An explicit or user-resized height limits the viewport
without shrinking the text. Both editors use committed content coordinates to reveal the caret
after editing. Position updates can move the caret with a wheel-scrolled view without scrolling
it back into view or moving the selection. A shorter value clamps the retained offset to its new
range. The underlying fixes put the placeholder in the sizing grid and keep the editable content
independent of the scrollport's height. The old absolute placeholder and expanding viewport
could not model these browser cases.

Run `node reference/capture-text-field-sizing.mjs` and build the `inputs` example in Release with
`dx12`. Run it with `SHADCN_FIELD_SIZING=640` and `920` for each `SHADCN_STYLE=nova` and `vega`,
then run `python tools/compare_text_field_sizing.py`. The comparison checks both scroll extrema,
the constrained boxes and the single-line offset. All 56 box and scroll-range comparisons match
and the largest Input end offset difference is 1.53 logical px. The Textarea End position differs
by 10 px of scroll inside the same measured range. The native scrollbar appearance and additional
constrained/wrapped inputs remain open.

The [Windows File Input checkpoint](input-file.md) adds the source file chooser variant.
The official wrapper and native fixture match 44 states and 88 layout boxes, including
required field focus, disabled traversal, the accessible label, filename values and reset.
Eight Windows cancellation sequences preserve the selection.

Input passed Windows desktop acceptance. The text, password and file scopes share the source
styles and native form plumbing. The typed forms add 188 source assignments and 23 keyboard
states. Two URL validation differences are recorded separately.
[Input desktop scope and browser differences](input.md)

Textarea passed the Windows desktop editing, constrained sizing and selection
paint matrices. Its caret scrolling positions and remaining platform cases
are documented separately. [Textarea desktop scope](textarea.md)

![Native editable baseline](screenshots/native-inputs.png)

![Native editing state](screenshots/native-inputs-editing.png)

![Official browser editable baseline](screenshots/browser-inputs.png)

## Native Field validation feedback

FieldError now has native text, deduplicated list and retained arbitrary-content paths, with the
same optional-message and child-precedence rules as the official memo. Default text/list rendering
has matching light/dark native and official browser scenes. Tests cover dynamic errors, source
replacement, hidden feedback, retained custom nodes and list identity through theme changes. The
browser comparison exposed a four-pixel list-marker gutter mismatch; a layout regression verifies
the corrected outside marker position.

The [FieldError row comparison](screenshots/field-error-rows/summary.json) matches 52 states
and 68 presented rows across Nova and Vega in light and dark mode. Chromium DOM identity
and native accessibility identity agree when messages are deduplicated, replaced, reordered
or filtered. A missing or empty message keeps its position in the deduplicated sequence
even though it produces no row. Changing to scalar, custom or hidden feedback retires the
generated list. A focused native regression also covers replacing the source bindings while
retaining the same rows and switching to authored feedback.

```powershell
cargo build --release --locked --features dx12 --example field_error_rows
node reference/capture-field-error-rows.mjs artifacts/field-error-retained-rows/final target/release/examples/field_error_rows.exe
```

Native Input/Textarea now publish live read-only/multiline semantics. Field feedback uses the
renderer relationships for labels, descriptions and errors; hidden feedback drops its relationship
without implicitly changing validation. Disabled ancestors now suppress all descendant semantic
actions, matching actual pointer/focus routing. Renderer regressions also cover modal/hidden and
missing/duplicate relationship targets.

All ten Field exports now have native implementations. Structural parts compose directly in an
external native hierarchy. Release tests cover the real container breakpoint, inherited disabled
and invalid cells, source replacement, first-legend availability, text/control geometry and atomic
failed label reconfiguration. Checkbox and Switch now publish live read-only metadata as well.
The native window and official browser scenes cover scalar and wrapped labels, nested-control
clicks, focus-before-activation, disabled scopes, responsive resizing and both Nova/Vega styles.
A real-window regression also verifies that removing a focused wrapped control retires its link.

Horizontal Field layout resolves its direct FieldContent from the committed source tree. It
previously depended on callers supplying `has_content`, which centered controls in ordinary
composition. The same cached traversal publishes child widths and cross-axis alignment before
layout. Only immediate source children set the content-alignment state. Callers can also opt in
for a custom body with `has_content`.

The native screenshot exposed an underlying renderer root-alias position bug; the pinned renderer
now fixes the actual coordinate propagation, with a multi-level hierarchy regression. Browser
comparison also establishes the exact label/title line heights, fieldset legend/content geometry
and the pinned FieldSeparator selector quirk described in architecture.md. No upstream source is
changed to make the reference match the native implementation.

The [Field typography comparison](screenshots/field-part-typography/summary.json) covers
16 live states across Nova and Vega in light and dark mode. All 112 text readings match
browser line height and sampled ink, including authored child metrics, live invalid
color, disabled title opacity and a live theme change. The first native capture exposed
both a fully opaque title subtree and a gap from an empty internal host. The regression
checks title origin and spacing, checks that the correct child subtree is faded, and
covers mounting and removing title content after the layout has settled.

```powershell
cargo build --release --locked --features dx12 --example field_part_typography
node reference/capture-field-part-typography.mjs artifacts/field-inherited-typography/final target/release/examples/field_part_typography.exe
python tools/compare_field_part_typography.py artifacts/field-inherited-typography/final
```

The Windows desktop acceptance includes 220 layout readings across 20 responsive, direct-content
and explicit-width states for Nova and Vega. The 560 sampled checkbox paint points differ by at
most two channel levels. The fresh typography fixture covers 112 text readings across 16 states.
[Field layout and color evidence](screenshots/field-child-width/summary.json)

Advanced RTL and selector composition, arbitrary-child overflow, rich inline selection and links,
and additional themes and platforms remain outside the measured scope. Glyph edge rasterization
can differ across the Windows and browser pipelines.

![Native Field feedback](screenshots/native-field-feedback.png)

![Official Field feedback](screenshots/browser-field-feedback.png)

![Native composed Fields](screenshots/native-fields.png)

![Official composed Fields](screenshots/browser-fields.png)

![Native responsive Fields](screenshots/native-fields-narrow.png)

![Official responsive Fields](screenshots/browser-fields-narrow.png)

![Native Vega Fields](screenshots/native-fields-vega.png)

![Official Vega Fields](screenshots/browser-fields-vega.png)


## Measured typography correction

The original native/browser Field captures were not pixel-identical. Core text measurement
was prematurely rounding both dimensions up before flex layout, expanding buttons and accumulating
vertical offsets. Both public measurement and intrinsic layout now preserve the same shaped values.
The later installed-source audit separately corrected FieldTitle's recipe from 19.25px to 20px;
FieldLabel still uses 19.25px. Fractional measurement must preserve either recipe accurately.

The bundled-Inter regression checks the actual selected font file and the 106.06640625px browser
Canvas advance for “Toggle disabled” at 14px/500. Browser DOM width includes 22px of padding/border
and its 1/64px layout quantization. This verifies a real font/measurement contract, without changing
weights to compensate for rendering differences. The native capture set is refreshed after the fix.
Baseline/edge rasterization and optical sizing at other sizes still need broader fidelity review;
passing functional acceptance is not a pixel-parity completion claim.

## Native standalone Label and shared association policy

Label is now a retained native container with scalar text and arbitrary custom-content paths,
matching the official 14px/500/14px text recipe. It shares LabelLink with FieldLabel. Explicit target
changes update both controls' accessible relationships in place. Without an explicit target, the
first live connected descendant in current authored order is associated; the native/browser scene verifies that a
second checkbox neither steals the label nor prevents its own independent click.

Five integration regressions cover theme/layout identity, reassignment/removal of associations,
peer-vs-group availability, source replacement and atomic failure, and rejected-candidate rollback.
The shared native scenarios verify pointer focus, unassociated/unavailable target blur, keyboard
focus-visible on a second descendant, disabled-state changes and first-label selection. Parent
reconfiguration no longer removes events from caller-owned custom controls. These fixes address
association and event ownership at their source, rather than altering the acceptance fixture.

Host typography now covers the convenience label and arbitrary native Text descendants, including
late content. Family and parent ink inherit, root-level live declarations reach both paths, explicit
child metrics survive reconfiguration, and the dynamic FieldLabel content preserves its 8px gap.
Four actual windows and source captures verify 168 controlled boxes and 312 ink samples; the
untouched default still has 16 optical-axis width mismatches. [Label evidence](label.md).

Implicit targets now follow live committed authored order after retained reordering, insertion,
removal and reparenting. The root cause was mount-event membership: an event could precede
attachment and never ran again for topology changes. One native safe preparation hook now projects
registered candidates after commit/rollback and caches structure, membership and presence revisions.
Ten new regressions cover Label/FieldLabel ordering and owner/presence edges. Four actual native
windows match 24 pinned browser association and pointer/Tab focus states; original controls retain
their identities. This establishes the covered topology/interaction cases, not complete form or
portal parity. [Association evidence](label.md#current-implicit-association).

Multiple Label/FieldLabel contributions now compose on one control in current authored order;
reassignment, removal, repeated connection and window isolation no longer erase other labels.
Nine native regressions and four actual windows cover the shared aggregate and focus policy.
Input/textarea also accept omitted explicit names, and initial narrow viewports apply the real
16px rule before text measurement. [Composition evidence](label.md#composed-label-relationships).

Label remains `in_progress`. Full arbitrary-content geometry and overflow, platform-derived
naming, and additional portal and pointer combinations remain part of the review. Covered
native-caption presses and release focus sequences now match Chromium, including a disabled
target and keyboard focus moving during a mouse hold. The stationary-pointer cursor comparison
is recorded in [Label pointer targeting](label-pointer.md). The normal caption whitespace,
wrap, and overflow comparison measures 72 actual Label/Checkbox boxes across both directions.
[Layout evidence](label.md#convenience-caption-whitespace). Explicit
ordered multi-label relationships remain available through the renderer API; they are not a claim
that the complete HTML label/form association behavior has been ported. The common LabelLink mount
now publishes the source Label's select-none recipe for both Label and FieldLabel, while retaining
explicit caller overrides through reconfiguration. Three document regressions include 48 actual
source programmatic ranges. The same native and Chromium Label scene covers a selectable caption's
range, routed activation count and focus after dragging and release. Font rasterization remains
part of the full native/browser parity review.

![Native labels](screenshots/native-labels.png)

![Official labels](screenshots/browser-labels.png)

![Native enabled labels](screenshots/native-labels-enabled.png)

![Official enabled labels](screenshots/browser-labels-enabled.png)

![Native Vega labels](screenshots/native-labels-vega.png)

![Official Vega labels](screenshots/browser-labels-vega.png)

## Next work and final gate

1. Finish the foundation contracts and create matching upstream/native reference scenes.
2. Complete editable input/textarea/Field contracts; implement grouped/OTP inputs and native selection.
3. Implement selection controllers, accessible composites, popovers/menus, dialogs and their focus rules.
4. Complete calendar, chart, table, navigation, drag/resize and messaging components from the full list.
5. Verify every exported part/variant and real interactions against the pinned official source.
6. Complete the replacement/retirement review and verify the whole manifest with tools/audit.py --complete.

The following current inventory mirrors `upstream/manifest.json`; detailed gaps below remain
part of the full completion target. Test references identify Rust test functions or files
containing semantic/edge regressions; evidence counts include image and metric/interaction files.
The inventory regression checks also compare the real module paths and this table to the
manifest: previously five implemented entries had no module reference and Attachment remained
listed as pending here. This fixes missing bookkeeping validation, without promoting any
component to verified parity.

| Component | Native status | Native module | Test references | Evidence files |
| --- | --- | --- | --- | --- |
| accordion | verified | src/accordion.rs | 14 | 46 |
| alert-dialog | verified | src/alert_dialog.rs | 7 | 69 |
| alert | verified | src/alert.rs | 2 | 16 |
| aspect-ratio | verified | src/aspect_ratio.rs | 5 | 2 |
| attachment | verified | src/attachment.rs | 11 | 18 |
| avatar | verified | src/avatar.rs | 10 | 10 |
| badge | verified | src/badge.rs | 17 | 57 |
| breadcrumb | verified | src/breadcrumb.rs | 29 | 152 |
| bubble | verified | src/bubble.rs | 18 | 19 |
| button-group | verified | src/button_group.rs | 55 | 79 |
| button | verified | src/button.rs | 22 | 59 |
| calendar | verified | src/calendar.rs | 37 | 11 |
| card | verified | src/card.rs | 43 | 294 |
| carousel | verified | src/carousel.rs | 5 | 8 |
| chart | verified | src/chart.rs | 11 | 7 |
| checkbox | verified | src/checkbox.rs | 40 | 50 |
| code-block | verified | src/code_block.rs | 24 | 9 |
| collapsible | verified | src/collapsible.rs | 73 | 17 |
| combobox | verified | src/combobox.rs | 22 | 74 |
| command | verified | src/command.rs | 8 | 65 |
| context-menu | verified | src/context_menu.rs | 8 | 18 |
| dialog | verified | src/dialog.rs | 14 | 25 |
| direction | verified | src/direction.rs | 5 | 48 |
| drawer | verified | src/drawer.rs | 9 | 6 |
| dropdown-menu | verified | src/dropdown_menu.rs | 11 | 10 |
| empty | verified | src/empty.rs | 12 | 16 |
| field | verified | src/field.rs | 33 | 88 |
| hover-card | verified | src/hover_card.rs | 7 | 8 |
| input-group | verified | src/input_group.rs | 18 | 10 |
| input-otp | verified | src/input_otp.rs | 6 | 13 |
| input | verified | src/input.rs | 28 | 97 |
| item | verified | src/item.rs | 25 | 33 |
| kbd | verified | src/kbd.rs | 5 | 26 |
| label | verified | src/label.rs | 32 | 320 |
| marker | verified | src/marker.rs | 4 | 12 |
| menubar | verified | src/menubar.rs | 8 | 50 |
| message-scroller | verified | src/message_scroller.rs | 9 | 10 |
| message | verified | src/message.rs | 7 | 13 |
| native-select | verified | src/native_select.rs | 26 | 52 |
| navigation-menu | verified | src/navigation_menu.rs | 11 | 19 |
| pagination | verified | src/pagination.rs | 5 | 12 |
| popover | verified | src/popover.rs | 22 | 19 |
| progress | verified | src/progress.rs | 102 | 403 |
| questionnaire | verified | src/questionnaire.rs | 9 | 17 |
| radio-group | verified | src/radio_group.rs | 15 | 17 |
| resizable | verified | src/resizable.rs | 8 | 34 |
| scroll-area | verified | src/scroll_area.rs | 20 | 38 |
| select | verified | src/select.rs | 30 | 196 |
| separator | verified | src/separator.rs | 7 | 4 |
| sheet | verified | src/sheet.rs | 8 | 100 |
| sidebar | verified | src/sidebar.rs | 6 | 14 |
| skeleton | verified | src/skeleton.rs | 5 | 6 |
| slider | verified | src/slider.rs | 17 | 29 |
| sonner | verified | src/sonner.rs | 14 | 59 |
| spinner | verified | src/spinner.rs | 6 | 6 |
| switch | verified | src/switch.rs | 16 | 70 |
| table | verified | src/table.rs | 92 | 75 |
| tabs | verified | src/tabs.rs | 6 | 24 |
| textarea | verified | src/textarea.rs | 6 | 8 |
| toast | verified | src/toast.rs | 4 | 14 |
| toggle-group | verified | src/toggle_group.rs | 11 | 49 |
| toggle | verified | src/toggle.rs | 14 | 30 |
| tooltip | verified | src/tooltip.rs | 11 | 43 |
| trace | verified | src/trace.rs | 4 | 11 |

## Installed-source browser reference correction

The browser harness previously compiled cn-* recipes into unlayered scoped CSS. The official
installer instead expands those recipes into the TSX utility classes. The wrong cascade concealed
ButtonGroup connecting corners and duplicated borders and could suppress caller className.
The reference now executes the same pinned upstream AST style transformer. Browser acceptance
checks the actual first/middle/last corners and borders, nested gap, small-button group radius,
ordinary Tab/arrow behavior and focus z-order. With the required official global state variants,
ButtonGroupSeparator is one pixel wide with one-pixel vertical margins. Nova and Vega captures below are reference evidence;
The later ButtonGroup implementation adds native parts below; no new component is declared verified.
The correction also exposed FieldLabel's real 19.25px line height: native FieldLabel now matches
that override instead of retaining standalone Label's 14px leading-none. Composed email and
responsive stacked-field regressions failed before the fix and now match the installed browser.

All browser captures were regenerated with the corrected pipeline. Previous approximate native
comparisons must be rechecked against these installed-source results; 1:1 parity remains unproven.

![Official installed Nova ButtonGroup](screenshots/browser-groups.png)

![Official installed keyboard focus](screenshots/browser-groups-focus.png)

![Official installed Vega ButtonGroup](screenshots/browser-groups-vega.png)

## Native ButtonGroup and connected parts

All three parts are native: ButtonGroup, ButtonGroupText and ButtonGroupSeparator. Horizontal and
vertical membership owns joined corners and single shared borders, including live reordering,
insert/replace/remove, hidden slots, mixed plain content, nested groups and the source's small-button
radii. Buttons, Input and Textarea implement native membership; custom native members can observe
read-only geometry. Text supports an optional SVG and retained custom content. Bad SVG replacement
keeps the original content. Separator's default vertical orientation, one-pixel width and inset
geometry match the complete pinned installed source. No gfx_components implementation or browser runtime is involved.

Nine new release tests cover real native bounds, 400px and 100px URL input composition, source
replacement, atomic candidate failure, reentrant observation and unmount. A separate failing-first
watcher regression covers already-copied callbacks publishing after their scope was replaced.
The real window checks ring pixels in front of siblings, unchanged bounds/IDs and no membership
geometry recomputation from focus, ordinary Tab/Shift+Tab/arrows, disabled skipping, orientation
changes and stable-ID reordering. Both Nova and Vega run the same interaction acceptance.

The paint-order listener originally used native focus-registration methods, which also
made passive Text, Separator and caller-authored children sequential focus targets. The
group now observes actual focus and blur without creating focus or activation capability.
This leaves the authored member's own focus policy in control and still raises a keyboard-
focused member above its siblings.

The failed-first semantic regression checks passive text, separator and plain content beside
an authored focusable action. `node reference/check-button-group-focus.mjs --capture` and the
`button_group_focus` example drive real Tab and Shift+Tab over the same source composition.
Eight Nova/Vega light/dark horizontal/vertical native windows match all 72 browser transfers,
including the authored button, an unavailable control and focus before and after the group.
The original Nova/Vega painter-order scenarios also pass, including focused-ring visibility.

Visual layout now follows the nearest authored direction. Changing the direction reverses
horizontal placement while keeping authored input traversal and the source's physical joined
edges. Nested LTR resets visual flow independently. Vertical member order remains unchanged.
The failing-first differential compares 144 member states, including restored and nested LTR,
for both palettes, themes and orientations. Eight native windows check 48 live boxes and Tab
transfers against Chromium; paired captures preserve the measured appearance.

The source's exported orientation recipe has a native typed counterpart,
`button_group_variants`. The actual group projects flex direction, connected
radii and structural spacing from this recipe. A single committed recipe update
publishes the new joins together and authored clients can resolve the same geometry.

Built-in and authored ButtonGroupText roots share the text and SVG cascade. The
failing-first native test exposed a late text child's 32px inherited line height;
the installed source uses 20px. The fix also preserves nested inherited family
and live currentColor, plus explicit SVG dimensions and same-root text overrides.
The authored root keeps the existing native identity and action.

The authored caption originally measured 53.21631px in native at 17px, compared
with 52.6875px in Chromium. Turning off only the browser's optical sizing yielded
53.21875px and isolated the cause. [Prepared optical Inter](cosmic-text-optical-sizing.md)
brings the native glyph metrics onto the browser's default path, including
fractional sizes and both ends of the optical axis. The acceptance compares the
unchanged browser setting for every phase. The optical-none measurement remains
an independent control.

The browser and DX12 scenes also paint the neighboring Outline Button against a
changing inherited color. The shared Button recipe now resolves inherited ink on
resting Outline and Ghost surfaces, with the existing hover and expanded colors.
A rendered native Label keeps its own role, input focus behavior and name
association while taking ButtonGroupText's geometry, foreground and 20px line
height. The installed Chromium Label and Input composition supplies the reference.

A direct SelectTrigger joins the same committed slots as buttons and inputs. It uses Select's
existing owner, native keyboard target, popup anchor and form value projection. The installed
Base UI emits an aria-hidden input after the trigger. The input takes no space and has no
data-slot. The style's select[aria-hidden=true] guard matches select elements only.

The trigger's default width is fit-content even when a vertical group's wider sibling sets the
group width. Caller width overrides still win. Joining removes only the leading border on the
group axis, and the focus ring follows the resolved trigger corners. In Nova, the small trigger's
data-size rule outranks the ordinary trailing corner reset. The leading sibling selector and
the last-slot important rule still take precedence. Vega uses the standard group join.

The pinned browser oracle covers 40 groups in eight Nova/Vega, light/dark and horizontal/vertical
profiles, including named form fields, fixed/automatic widths and keyboard selection. Eight
native windows match the browser boxes for all 80 controls to within 0.04px and exercise
authored Tab order, selection and focus return. The offscreen regression covers changing
orientation and reordering existing trigger nodes while preserving the form value.

[Browser Nova horizontal](screenshots/browser-button-group-select-nova-light-horizontal.png)
and [native Nova horizontal](screenshots/native-button-group-select-nova-light-horizontal.png)
show the smaller middle trigger. [Browser Vega vertical](screenshots/browser-button-group-select-vega-dark-vertical.png)
and [native Vega vertical](screenshots/native-button-group-select-vega-dark-vertical.png)
show the fit-sized trigger next to a wider group member.

### Authored divider roots

The pinned ButtonGroupSeparator forwards Separator's render and orientation properties.
The former native divider constructed a dedicated Rect and assigned dimensions from the
configured orientation. It had no source slot or reactive selector for caller-authored
data attributes.

ButtonGroupSeparatorRender now uses the same source metadata, semantic orientation and
selector lifecycle as Separator. It keeps the caller's widget as the actual direct
ButtonGroup child. Its default slot is button-group-separator, its default orientation
is vertical and the group recipe uses the input color and one-pixel inset. A caller can
set the preferred orientation, override the accessible orientation and publish a
different visual marker through DataAttributes. Explicit width and height on the
authored widget keep their precedence while the orientation changes.

The browser reference covers Nova and Vega, light and dark, both group orientations
and four live states. It measures the default divider, the reactive divider and the
authored focusable divider. Semantic tests verify the join, sibling placement, actual
parent of the authored label, retained identities and cleanup after unmount. The native
window compares the same bounds and Tab order.

- [Browser Nova horizontal divider](screenshots/browser-button-group-separator-nova-light-horizontal-0.png)
  and [native Nova horizontal divider](screenshots/native-button-group-separator-nova-light-horizontal-0.png).
- [Browser Vega vertical divider](screenshots/browser-button-group-separator-vega-dark-vertical-1.png)
  and [native Vega vertical divider](screenshots/native-button-group-separator-vega-dark-vertical-1.png).

### Live data-slot declarations

The native join previously classified a child only when it was queued. The browser resolves
data-slot on the actual child element. The parent now reuses the retained data provider's
effective declaration, including an explicit removal, an empty string and a nested group
marker. The ordinary typed member style still applies when a custom native member supplies
its own surface. Plain widgets keep their authored paint and participate in the neighboring
joins when their root declares a slot.

The source fixture adds and removes the markers while the first button retains focus.
Eight layouts compare side borders, physical corner radii, the nested-group gap, authored
bounds and the final restored state. Native semantic and window tests use the original
children through the full sequence. Slot-specific invalidation avoids recalculating joins
on unrelated attributes.

- [Browser Nova restored edge](screenshots/browser-button-group-slots-nova-light-horizontal-1.png)
  and [native Nova restored edge](screenshots/native-button-group-slots-nova-light-horizontal-1.png).
- [Browser Vega stacked gap](screenshots/browser-button-group-slots-vega-dark-vertical-3.png)
  and [native Vega stacked gap](screenshots/native-button-group-slots-vega-dark-vertical-3.png).
### Input and popup composition
InputGroup joins through its own surface. Its retained editor keeps the original Tab and
addon focus targets. See [InputGroup composition](input-group.md#buttongroup-composition-and-sequential-keyboard-focus)
for the automatic-width and focus evidence.

PopoverTrigger and DropdownMenuTrigger use their caller-authored action as the direct
ButtonGroup member. The popup aliases pass the committed slot to that action and preserve
its paint order, activation, accessible name and native element identity. The unstyled
DialogButton keeps its zero-width border and applies the group's end corner and focus
order through its existing surface.

The previous has-popup flag controlled the pressed transform, while the action exposed
only its expanded state. DialogTrigger now declares a dialog on that same
root. DropdownMenuTrigger declares a menu on the root after configuring its shared action.

The pinned browser fixture covers 32 groups in eight Nova/Vega, light/dark and
horizontal/vertical profiles. It checks the actual button tags, trigger slots, popup
semantics, seam geometry, disabled Tab skipping, focus return and menu selection.
Anchor measurements settle the official entry animation first. Browser placement rounds
to device pixels while the group retains fractional layout widths. Eight native window
runs compare nine control boxes and two open anchors per profile. They also move an open
popover's trigger to the start, verify the same panel follows it, restore the order, and
check Escape or item activation returns focus. The headless harness captures the pre-mount
presentation, so its reorder regression compares movement at a fixed animation phase.

[Browser Nova focus](screenshots/browser-button-group-popup-nova-light-horizontal-focus.png)
and [native Nova focus](screenshots/native-button-group-popup-nova-light-horizontal-focus.png)
show paint order at the two joined seams. [Browser Vega menu](screenshots/browser-button-group-popup-vega-dark-vertical-open.png)
and [native Vega menu](screenshots/native-button-group-popup-vega-dark-vertical-open.png)
show the opened menu and the selected item.

The [official ButtonGroup compositions](https://ui.shadcn.com/docs/components/base/button-group)
are covered by the native Button, nested group, separator, input, InputGroup,
DropdownMenu, Select, Popover and authored Label scenarios. All three native
parts and the exported orientation recipe run in a standalone source consumer.
The default-source caption comparison exercises seven retained phases across
Nova and Vega in both modes. The glyph widths and line heights stay within
0.08 logical px, and real clicks on the Label focus the associated editor.

The Windows acceptance matrix covers 62 native DX12 runs across the eight
scenarios and the two painter-order demonstrations. The isolated narrow
fit-content grid-in-flex discrepancy remains a documented Taffy 0.15.1 case.
It is recorded in the [layout regression](../tests/button_group_input_group.rs),
alongside the supported natural-width and fixed-width input compositions.

[Browser Nova authored caption](screenshots/browser-button-group-text-nova-light-authored.png)
and [native Nova authored caption](screenshots/native-button-group-text-nova-light-authored.png)
show the rendered Label and the inherited Outline ink. [Browser Vega fractional caption](screenshots/browser-button-group-text-vega-dark-fractional.png)
and [native Vega fractional caption](screenshots/native-button-group-text-vega-dark-fractional.png)
show the same composition with authored fractional typography.

![Native Nova ButtonGroup](screenshots/native-groups.png)

![Native keyboard focus above the next sibling](screenshots/native-groups-focus.png)

![Native retained reordering](screenshots/native-groups-reordered.png)

![Native Vega ButtonGroup](screenshots/native-groups-vega.png)

## Native Alert parts

Alert, AlertTitle, AlertDescription and AlertAction are implemented directly with native Rect,
SVG, Text and caller-owned dynamic content. The source's default/destructive palettes, direct
muted/destructive description colors, 16px SVG, two-row icon span, 14px/20px text, 500 title weight,
border/radius, optional name and Alert live-region role are retained. Nova and Vega use their real
padding, gaps and action insets.

The old action padding followed a configured AlertAction instance. The source uses an actual
descendant selector. Alert now observes effective `data-slot="alert-action"` values, including
caller-authored DataAttributes and overrides on a typed AlertAction. Display-hidden descendants
keep the 72px physical right padding. A slot change, detachment or real removal releases it.
A Portal's separate physical source surface cannot reserve padding on the logical Alert owner.
Rejected construction never becomes a source match. The native window rechecks committed selector
facts against the values consumed during preparation, so a later slot commit cannot expose an
intermediate frame with stale padding.

The authored LayoutDirectionProvider supplies the visual direction of the grid and action row.
RTL mirrors logical grid columns, preserves physical left text alignment and keeps the action
at its physical top-right inset. The Alert root accepts an explicit native direction override.
Direction changes keep the icon, title and action owners live.

The old grid predicate read only the convenience icon prop, so it missed caller-authored SVGs.
The Alert now detects actual direct SVG children, including SVGs in typed aliases. It rechecks
membership when the native hierarchy or source presence changes. A display-hidden SVG
keeps the selector active. Detaching it or nesting it inside an authored container removes its
direct membership. The convenience icon uses the same 16px size defaults, two-row span, inherited
currentColor and 2px painted translation as a caller-authored SVG. Explicit SVG dimensions take
precedence and the paint offset leaves layout coordinates and row heights unchanged. Native Text
without explicit typography can inherit the Alert's foreground and 14px/20px defaults.
An AlertTitle uses grid column two whenever any physical Alert ancestor contains a direct
SVG. A nearer iconless Alert still owns the nested title's grid and its presence does not
mask the outer icon group. Adding or removing the outer icon preserves the title owner.

Twenty-one integration tests and a Portal regression cover external composition, actual grid
geometry, responsive word
wrapping, live text and source replacement, invalid SVG/size atomicity, hidden actions, queued
removal and rollback, coherent palette delivery, stable nodes, context isolation and the absence of
implicit Tab focus. Nova and Vega native windows and Chromium assert the default SVG box, authored
resize and title movement. The native scenarios also check identity and action-title widths before
and after Undo. Chromium records the pinned source bounds, tracks, padding, text and action positions.

Part typography used to target only the convenience Text leaf. The actual title now supplies
inheritable 500 weight, and the description supplies its 14px/20px typography and muted foreground.
The destructive tint follows any actual direct source child with the effective
`alert-description` slot, including an ordinary authored element. Typed descriptions retain
their own muted default. An ordinary element returns to its inherited foreground when it loses
the match. Renaming, removing or restoring the marker and reparenting the same element update
the tint without replacing any widgets. The Alert supplies a color-only recipe through the
renderer cascade. Explicit authored color and existing font metrics keep their priority.
Slot and source topology revisions cache the matching children. Attribute changes after
preparation reconcile in the same committed frame.

Authored Paragraph, TextLink and InlineText use the nearest Alert prose rule. Non-last paragraph
siblings in a description receive 16px bottom spacing. Literal text and assembly-only hosts
preserve source element order. Title and description links gain the 3px underline offset and hover
foreground through the existing text painter and input owners. Hover and variant changes preserve
the measured boxes, and the application callback handles both keyboard and pointer navigation.

The browser and DX12 scenes cover both styles and modes. The 32 measured boxes match within
0.013px, and all 12 sampled underline rows agree in position with RGB deltas at most 2. Run the
`alert_prose` example with `SHADCN_CAPTURE=1`, `SHADCN_STYLE=nova|vega` and
`SHADCN_MODE=light|dark`, then use `tools/compare_alert_prose.py` with the Chromium captures.
The reference `capture-alerts.mjs` checks direct and nested description colors and link
activation on the installed official component. It also checks the live nested title column,
description attribute overrides on typed and generic elements, and action padding before
and after a marker moves out of the physical Alert subtree.

The `alert_layout` example and installed browser scene exercise a live RTL switch, action clicks,
hidden and overridden markers, and a queued custom action marker in Nova and Vega light and dark.
The 104 measured boxes match within 0.014px and the rendered RTL text starts at the same physical
left edge within 1px. The active direction provider supplies the paragraph base direction, so the
English description's sentence-ending period also appears at the leading edge in all four RTL
pairs. Use the same capture environment as the prose example and compare with
`tools/compare_alert_layout.py`.

AlertDescription changes its inherited wrapping policy at the installed viewport breakpoint.
Widths below 768 logical px use Balance. Widths from 768 up use Pretty, which avoids a short
unbreakable final fragment when legal breaks are available. The responsive policy follows the
window width, even when the description's own width, position and identity stay fixed. Its
descendants share the layout used for drawing, hit testing and selection. An explicit authored
text wrap style remains authoritative.

`node reference/capture-alert-wrap.mjs` checks the installed CSS and exact visual line splits
during 767 → 768 → 767 px resizing. The `alert_wrap` DX12 example exercises the same sequence
with `SHADCN_STYLE=nova|vega` and `SHADCN_MODE=light|dark`. Run
`python tools/compare_alert_wrap.py` to compare 48 text line bounds across 12 states. The
captured edges differ by at most 1 px and both implementations restore the original frame.

Run the `alerts` native example with `SHADCN_CAPTURE=1`, once with the default Nova style
and once with `SHADCN_VEGA=1`, after capturing the installed browser scenes. At 1× scale,
`python tools/compare_alert_surfaces.py` checks 28 painted surfaces across light and dark modes.
Border and fill samples match exactly. Rounded-corner RGB values differ by at most 5 per
channel. All 16 matched SVGs have identical solid ink colors and at least 95.7% overlap of
the high-contrast painted pixels.

The browser matrix checks both sides of the 768px breakpoint with four prose samples at
23 content widths from 120 to 296 logical px. A longer sample adds six smaller widths to
check the six-row boundary. Together the Nova and Vega light and dark profiles cover
760 states. Ordinary greedy line breaks matched throughout the first 736 states. The old
balance algorithm searched for one narrower width and still filled intermediate rows greedily,
which differed from Chromium in 84 of those states. Balance now scores legal breaks across
the full paragraph and preserves its row count and host width. It keeps the ordinary breaks
when a paragraph spans more than six rows. Reproduce the browser result with
`node reference/check-alert-wrap-matrix.mjs` and the native result with
`cargo test --release --test alert alert_description_wraps_like_the_browser_across_widths_and_themes`.

All four Alert parts pass component-level acceptance. The locked native build matches the 760
prepared line results and the measured layout, color, icon and text captures. The renderer's
Alert accessibility mapping supplies the assertive atomic live region, and the component
retains its action and link interaction checks with the expected native focus order.

![Native Nova RTL Alert](screenshots/native-alert-layout-nova-light-rtl.png)
![Official Nova RTL Alert](screenshots/browser-alert-layout-nova-light-rtl.png)
![Native Vega RTL Alert](screenshots/native-alert-layout-vega-dark-rtl.png)
![Official Vega RTL Alert](screenshots/browser-alert-layout-vega-dark-rtl.png)

![Native Nova Alert with prose](screenshots/native-alert-prose-nova-light.png)
![Official Nova Alert with prose](screenshots/browser-alert-prose-nova-light.png)
![Native Vega Alert prose hover](screenshots/native-alert-prose-vega-dark-hover.png)
![Official Vega Alert prose hover](screenshots/browser-alert-prose-vega-dark-hover.png)

![Native Nova Alert](screenshots/native-alerts.png)

![Official Nova Alert](screenshots/browser-alerts.png)

![Native Vega Alert](screenshots/native-alerts-vega.png)


## Native Toggle

Toggle and the exported toggle recipe have native implementations with default/outline, all three
sizes, optional marked/unmarked SVG, pressed, invalid, disabled, pointer and keyboard activation.
Ten release tests cover actual native intrinsic dimensions against installed-browser measurements,
font sizing, palettes, source replacement, atomic malformed-SVG replacement and accepted/canceled/
failed/disabled/retired/controlled change transactions. Native window acceptance in Nova and Vega
checks pointer/Space/Enter, cancellation, keyboard focus rings and caller-owned content event
retention through parent reconfiguration. Its pressed automation property matches aria-pressed.

Button and Toggle expose the pinned `nativeButton` choice through `native_button`.
Disabled custom roots keep hover paint and programmatic focus, suppress pointer focus and
activation, and skip sequential focus. Button also supports `focusable_when_disabled`,
which keeps sequential focus when the browser applies aria-disabled. Native FieldSet
inheritance applies to native buttons independently of those options. The former shared
native disabled path removed all focus and hover and applied native opacity to custom roots.

The shared Space policy now distinguishes three source behaviors. Native standalone buttons
take ownership on Space down and activate on release. A repeated down can start a new press
after focus moves. Custom standalone roots activate the eligible focus owner on release.
ToggleGroup items and Toolbar buttons activate on down, including repeats, and suppress native
keyboard pressed paint. Previously standalone controls shared the renderer's default capture
rule and Toolbar activated on release. SelectTrigger also uses the shared focused-release
policy. The window keyboard observer clears pressed paint on input cancellation. Pointer presses
keep their own cleanup path.

The [rendered-button oracle](../tests/fixtures/rendered-button-availability-browser.json)
covers transfer, repeat, held Space, blur and return, disabling, and re-enabling in 28 Nova/Vega
light/dark scenes. The [Toolbar oracle](../tests/fixtures/toggle-group-toolbar-browser.json)
checks press, repeat and release separately for the toolbar Button.

Custom content uses the renderer's opt-in primary-click routing. The native press owner
receives the release cleanup and the Toggle receives pointer focus. A press and release
within the same Toggle dispatch their click from the lowest common ancestor of the hit leaves.
Handlers from that ancestor to the Toggle run before the existing pressed-change transaction.
A child can call `event.stop_propagation()` to stop reaching outer handlers. Standalone and
grouped Toggle use the same route.

[The custom-content browser oracle](../tests/fixtures/toggle-content-browser.json) covers
48 steps across Nova and Vega in both modes. Native automation checks the two control boxes
against each recorded browser state within one logical pixel. The route from an ordinary child
to the stopped child starts at the Toggle in both directions. A gesture between a clickable child and a
passive sibling under one wrapper starts at that wrapper. Release outside the containing
control and release over an independent Toggle cancel the original click. The oracle also
covers focus, Space, explicit propagation stop, right click and the item/group transaction.
Toggle resolves visual inline direction from its nearest layout declaration. The renderer's
flex direction moves leading and trailing content using the same physical padding markers as
the official classes. A local LTR declaration restores its own flow inside RTL. The earlier
native surface always used LTR, so the icon stayed on its original side after the scope changed.

[The direction browser oracle](../tests/fixtures/toggle-direction-browser.json) records 28 states
across Nova and Vega in both modes. DX12 compares the root, label and icon boxes within one
logical pixel alongside keyboard focus, pressed state and node identity. The CSS capture also
records the 150ms transition properties and keeps the box stationary during a primary press.
The [mixed-script Chromium oracle](../tests/fixtures/toggle-bidi-browser.json) records
32 layouts across Nova, Vega, both themes and both base directions with Arabic, Hebrew,
Chinese and emoji fallback. It captures browser font families, visual grapheme ordering,
individual cluster positions, button and label widths, and the inline-start icon offset.
Toggle labels inherit a native paragraph direction from the same scoped value as their
flex layout. The renderer repairs Cosmic Text's incomplete inline advance for an
unellipsized no-wrap row with an opposite-direction first word, using the shared shaped
glyphs and preserving the logical source. Live direction changes retain control and icon
identity. The motion comparison below records the independent paint and geometry transitions.

### Standalone Toggle ownership and platform names

Use `Toggle::configure_controlled` when the application owns pressed state. Click,
Space, Enter and UI Automation propose the inverse of the current published value.
Only publishing to `ToggleState::pressed` changes it. The shared transaction still
honors cancellation, disability and retained owner lifetime. Existing
`Toggle::configure` commits accepted changes locally and grouped Toggles use their
group's owner. This fixes the standalone callback path that always committed accepted
proposals. It requires no second event or paint path.

The [comparison receipt](screenshots/toggle-standalone/summary.json) covers 40 phases
and 200 Windows UI Automation nodes against pinned Chromium across Nova/Vega in both
modes. It covers accepted and vetoed proposals, independent application publication,
disabled action rejection, and stable platform IDs. A native window runs real pointer,
Space and Enter inputs separately as well.

The default custom Toggle fixture nests ordinary Text without a semantic name or role.
The pinned renderer now projects that visible text as a native label for the unnamed
root. Previously the visible text had no semantic record and Windows returned an empty
control name. The name updates with retained text. The renderer tests cover explicit
name precedence and omission of hidden, excluded, obscured and out-of-scope text.

The copied-source consumer configures a standalone controlled Toggle, resolves the
plain caption, and publishes the controlled pressed state. Together with the existing
visual, motion, direction and retained-content scenes, this closes standalone Toggle.

### Toggle focus shadow motion

Nova and Vega grow the outer focus shadow from zero to three logical pixels while fading it
in over 150 ms. The previous native overlay had a fixed-width border. The renderer now paints
the border-box shadow directly in the Toggle surface's opacity scope, including joined items.
The CSS box-shadow property owns the focus and outline layers together. Fill, border, text
color and opacity have independent targets, so activation can change the palette while the
in-flight focus shadow keeps its playhead. Vega continues to switch fill, border and opacity
immediately. Animation uses the existing native Motion driver and preserves layout.

[The Chromium motion oracle](../tests/fixtures/toggle-motion-browser.json) records 120 states
for standalone default, standalone outline and joined outline Toggles in Nova/Vega and
Light/Dark. Standalone focus-shadow geometry, alpha and shortened reversal timing
are checked against the native Motion clock. Twelve DX12 windows sample the real ring after 37.5 ms, verify that
same-frame disable/enable writes and Space leave its painted pixels unchanged, and
check that blur removes the ring. Chromium retains both the animation identity and its
37.5 ms playhead across the availability batch.

Base Button and both Toggle forms activate on the first Enter down and each repeated
down. They opt into the renderer's normal keyboard repeat dispatch. The former renderer
default filtered repeated downs before the widget received semantic activation. The
browser and DX12 examples compare callback counts for Button, pressed state for Toggle
and ToggleGroup, the keyboard source, and the Space sequences in the same windows.

A retained Toggle keeps its property motion tracks when `configure` replaces its theme,
state, handlers, or recipe. The former rebind recreated every track at its final value,
causing an in-flight focus shadow and Nova geometry to jump. The widget now reacts to one
configuration snapshot through its existing tracks. Nova animates changed geometry and
Vega applies it immediately. The browser oracle samples 32 size-change frames across both
styles, modes and standalone variants, with the same shadow playhead held throughout.

[Native Nova outline at 37.5 ms](screenshots/toggle-motion/native-toggle-motion-nova-light-outline-quarter.png)
and [the Chromium capture](screenshots/toggle-motion/browser-toggle-motion-nova-light-outline-quarter.png).

[Native Vega joined at 37.5 ms](screenshots/toggle-motion/native-toggle-motion-vega-dark-joined-quarter.png)
and [the Chromium capture](screenshots/toggle-motion/browser-toggle-motion-vega-dark-joined-quarter.png).

[Native Nova direction comparison](screenshots/toggle-direction/native-toggle-direction-nova-light.png)
and [the Chromium capture](screenshots/toggle-direction/browser-toggle-direction-nova-light.png).

[Native Vega direction comparison](screenshots/toggle-direction/native-toggle-direction-vega-dark.png)
and [the Chromium capture](screenshots/toggle-direction/browser-toggle-direction-vega-dark.png).

Toggle and ToggleGroupItem apply a live text recipe and SVG defaults to authored content.
Previously the recipe styled the built-in label and icons alone, so an unconfigured nested
SVG laid out at 24px even in the Nova 14px small-icon recipe. Authored content inherits
500 weight, the size-specific font and line height, no wrap, and the active foreground
through the render root. Current-color icons follow the nearest text color. Explicit
descendant typography, color, SVG dimensions, shrink, and pointer policy take precedence.
The inherited text color follows the enclosing scope at rest and the recipe changes it
on hover. The default SVG hit policy lets a click reach the containing authored content.

Source descendants with `data-icon=inline-start` and `data-icon=inline-end` control physical
left and right padding. The structural index tracks live marker edits, and retained hidden
custom content does not contribute. SVG layout defaults are published only when the effective
icon size changes.

[The inheritance browser oracle](../tests/fixtures/toggle-inheritance-browser.json) records
28 settled states across Nova/Vega and Light/Dark with transitions frozen in both fixtures.
The DX12 comparison checks retained identity, pressed state, ordinary and stopped SVG
clicks, live marker changes, and authored font/icon sizes with geometry within one logical
pixel. The native captures contain the measured Chromium foreground colors in the
label and icon regions for the initial, hover and pressed states.

[Native Nova hover](screenshots/toggle-inheritance/native-toggle-inheritance-nova-light-hover.png)
and [the Chromium capture](screenshots/toggle-inheritance/browser-toggle-inheritance-nova-light-hover.png).

[Native Vega dark](screenshots/toggle-inheritance/native-toggle-inheritance-vega-dark-initial.png)
and [the Chromium capture](screenshots/toggle-inheritance/browser-toggle-inheritance-vega-dark-initial.png).

![Native Nova Toggle](screenshots/native-toggles.png)

![Official Nova Toggle](screenshots/browser-toggles.png)

![Native Vega keyboard focus](screenshots/native-toggles-focus-vega.png)

[Native custom content in Nova Light](screenshots/toggle-content/native-toggle-content-nova-light.png)
and [the Chromium capture](screenshots/toggle-content/browser-toggle-content-nova-light.png).

[Native custom content in Vega Dark](screenshots/toggle-content/native-toggle-content-vega-dark.png)
and [the Chromium capture](screenshots/toggle-content/browser-toggle-content-vega-dark.png).


## Native ToggleGroup

ToggleGroup and ToggleGroupItem have working native parts. The typed queue supplies context to the
same Toggle root before setup; values and membership come from the retained parent. Single/multiple
selection, deselection, optional group recipe overrides, one-entry Tab traversal, pointer and keyboard
focus, RTL, loop policy, Home/End, hidden/disabled skipping and painter promotion do not rebuild
children. Item callbacks precede group callbacks; either can veto or fail, and explicit controlled
publications win over an in-flight proposal. Rebind/unmount/failed-candidate lifetimes retire ownership.

Eighteen release tests cover actual bounds and installed Inter widths in both styles, source replacement,
invalid spacing atomicity, shared pressed/disabled semantics, live Tab policy, committed reorder,
failed factory rollback, transaction ordering/cancellation/errors/controlled updates/retirement,
and navigation edge cases. Real native and official installed windows run matching pointer, Space,
Tab/Shift+Tab, arrows, RTL, Home/End, cancellation, controlled publication, hidden/disabled and retained
reorder cases, with matching Nova/Vega baseline/focus/updated captures.

The wrapper consumes requested orientation without passing it to the Base primitive, so its
keyboard navigation remains horizontal. The complete official global stylesheet nevertheless
maps data-vertical/horizontal to data-orientation for styling: vertical groups stack/stretch,
joined items share one border, and endpoint caps use 10px Nova / 8px Vega rounding. The earlier
row/square/all-borders conclusion came from missing global styles in the reference, not upstream
behavior. Native code and failed-first regressions now follow the corrected reference.

The pinned Base composite activates a ToggleGroup item on Space down, including repeat.
Standalone Toggle follows the button release transaction. Native composite items opt into
the renderer's press activation policy, which keeps the callback's keyboard source and the
ordinary item-before-group transaction. The former shared release policy delayed the first
state change and suppressed subsequent repeat activations. The motion oracle checks 60
separate Space phases across both styles, modes and standalone or joined variants.

Joined corner caps and the first outline border follow the committed direct child order,
matching the browser's `:first-child` and `:last-child` selectors. Plain children at either
end take that position. The old native layout used the filtered toggle membership for the
selectors and rounded interior items. Insert, move, and removal recompute the caps while
roving focus and selection continue to use the toggle members.


The pinned Toggle passes omitted and empty item values through Base UI's generated-identity
path. The native queue resolves `ToggleGroupItemValue::Automatic` and empty strings once per
reservation. A retained item keeps that value across reconfiguration and reorder. Replacing an
item creates a fresh value, while the selected value associated with the removed item stays in
the group's value array until a selection change updates it. The former native queue used the
empty string itself, aliasing every empty-valued item's selection.

[The ToggleGroup value oracle](../tests/fixtures/toggle-group-values-browser.json) captures
52 states across Nova and Vega, in both modes. It compares generated value identity and order,
pressed state, retained nodes during reorder, fresh identity on replacement, and the switch
from multiple to single selection. Explicit values are checked verbatim.

[Native Nova value lifecycle](screenshots/toggle-group-values/native-toggle-group-values-nova-light.png)
and [the Chromium capture](screenshots/toggle-group-values/browser-toggle-group-values-nova-light.png).

[Native Vega value lifecycle](screenshots/toggle-group-values/native-toggle-group-values-vega-dark.png)
and [the Chromium capture](screenshots/toggle-group-values/browser-toggle-group-values-vega-dark.png).

A ToggleGroup resolves the visual layout declaration for the group and for its retained
items. The group state supplies a fallback outside a layout-direction scope. Base UI's
DirectionProvider independently governs keyboard order. The direction capture above covers
horizontal and vertical joined outlines, physical border and corner selectors, a local LTR
override, and focus movement under mismatched visual and keyboard directions.

The first nonempty composite map sets the highlighted position to the first enabled item.
An initially all-disabled group keeps position zero. The native queue initializes after the
whole batch of descendants has committed, since selecting during individual insert notifications
can observe an incomplete group. After initialization, reorder, removal, availability changes,
and clearing/repopulating the group preserve its positional highlight. A disabled or missing
position makes Tab skip the group. Focusing an enabled member updates the highlight and the
focus paint order independently. Modified arrows do not move roving focus.

When a focused member becomes unavailable, the renderer runs its ordinary blur before recording
the next frame. The former input-only check left a disabled button focused in automation until
another key or IME event arrived.

When an attached control loses focus through availability, the enabled neighbors remain reachable
in either direction. The renderer
keeps the attached control's sequential-navigation position separately from focus ownership and
projects it through the current portal and scope order. A hidden or disabled ancestor stands
for the whole pruned subtree. Re-enabling the former owner before the next Tab preserves the
starting position. This fixes focus jumping to the window's first or last control after a blur.

Removing the focused owner or moving its detached subtree leaves the Tab starting position at
the former sibling boundary. A rejected dynamic child batch leaves that position unchanged.
The renderer publishes the updated position with the committed layout and keeps the projected
scope order for a former portal anchor that still occupies a node.

[The availability browser oracle](../tests/fixtures/toggle-group-availability-browser.json)
records 228 states across empty, initially all-disabled, live availability, and structural
changes in Nova/Vega and Light/Dark. DX12 automation compares Tab and Shift+Tab, modified
and unmodified arrows, focus loss, reenabling, removing the focused item, moving the former
owner, committed order, native pressed/disabled semantics and retained identity. The control
boxes match within one logical pixel.

[Native Nova after disabling the highlighted item](screenshots/toggle-group-availability/native-toggle-group-availability-nova-light-skip-disabled.png)
and [the Chromium capture](screenshots/toggle-group-availability/browser-toggle-group-availability-nova-light-skip-disabled.png).

[Native Vega after repopulating an emptied group](screenshots/toggle-group-availability/native-toggle-group-availability-vega-dark-retained-index-entry.png)
and [the Chromium capture](screenshots/toggle-group-availability/browser-toggle-group-availability-vega-dark-retained-index-entry.png).

[Native Nova with forward Tab after blur](screenshots/toggle-group-availability/native-toggle-group-availability-nova-light-resume-tab-forward.png)
and [the Chromium capture](screenshots/toggle-group-availability/browser-toggle-group-availability-nova-light-resume-tab-forward.png).

[Native Vega with reverse Tab after blur](screenshots/toggle-group-availability/native-toggle-group-availability-vega-dark-resume-tab-reverse.png)
and [the Chromium capture](screenshots/toggle-group-availability/browser-toggle-group-availability-vega-dark-resume-tab-reverse.png).

[Native Nova with forward Tab after removing the focused item](screenshots/toggle-group-availability/native-toggle-group-availability-nova-light-tab-after-remove-forward.png)
and [the Chromium capture](screenshots/toggle-group-availability/browser-toggle-group-availability-nova-light-tab-after-remove-forward.png).

[Native Vega with forward Tab after moving the former owner](screenshots/toggle-group-availability/native-toggle-group-availability-vega-dark-tab-after-move-forward.png)
and [the Chromium capture](screenshots/toggle-group-availability/browser-toggle-group-availability-vega-dark-tab-after-move-forward.png).

### ToggleGroup inside Toolbar

A ToggleGroup nested in a native Toolbar retains its own values and pressed state. Toolbar
buttons and group items share one sequential entry and one directional sequence. The Toolbar
sets the keyboard orientation, direction and looping independently of each ToggleGroup's
layout. Focusable disabled Toolbar buttons remain in the sequence and suppress activation.
Natively disabled ToggleGroup items are skipped. Only natively disabled buttons receive
the source Button's :disabled opacity.

The window projects live registered parts through committed authored layout order. An inner
Toolbar owns its own sequence. The nearest authored Toolbar.Group supplies its disabled
state, including across a nested Toolbar root. Leaving a Toolbar restores a control's local
Tab policy. Structural and scope-availability changes invalidate the projection. Arrow and
Tab traversal use retained membership between those changes.

[The Chromium Toolbar oracle](../tests/fixtures/toggle-group-toolbar-browser.json) records
156 states across horizontal, vertical and RTL profiles, Nova/Vega and Light/Dark.
Native DX12 automation checks keyboard focus, activation, semantics and control boxes
within one logical pixel. A raster check verifies that a focusable aria-disabled button
retains the enabled button's text contrast.

[Native Nova horizontal Toolbar](screenshots/toggle-group-toolbar/native-toggle-group-toolbar-nova-light-horizontal.png)
and [the Chromium capture](screenshots/toggle-group-toolbar/browser-toggle-group-toolbar-nova-light-horizontal.png).

[Native Vega vertical Toolbar](screenshots/toggle-group-toolbar/native-toggle-group-toolbar-vega-dark-vertical.png)
and [the Chromium capture](screenshots/toggle-group-toolbar/browser-toggle-group-toolbar-vega-dark-vertical.png).

Joined ToggleGroup items share the [Toggle focus-shadow transition](#toggle-focus-shadow-motion).
The [live-layout browser fixture](../tests/fixtures/toggle-group-layout-browser.json) verifies
that both items start in their committed visual state, then changes React group props while
retaining them. Nova follows the captured geometry at the start,
37.5 ms, 75 ms, completion and a shortened reversal. Vega applies the changed geometry immediately.
The native regression compares actual item and group bounds, gap, per-side padding and borders,
corner radii, label font size, icon dimensions and retained pressed state. The DX12 scene exercises
the same reconfiguration with the selected item focused.

ToggleGroup passed the Windows desktop value, availability, layout and Toolbar
matrices. Wider custom children, additional transitions, RTL raster and other
Toolbar parts retain separate verification needs. [Toggle Group desktop scope](toggle-group.md)
The shared custom-content route also reaches ToggleGroupItem and preserves item-before-group
callbacks. The custom content checks above cover that path.

![Official Nova ToggleGroup](screenshots/browser-toggle-groups.png)

![Native Nova ToggleGroup](screenshots/native-toggle-groups.png)

![Native focus and retained reorder](screenshots/native-toggle-groups-updated.png)


The ToggleGroup review also exposed an eager binding initialization bug shared by native parts:
a replacement made inside the first notification could be followed by registering the retired
source. A failing-first release regression now verifies old values cannot overwrite that replacement.
Cancellation ownership is installed before initial delivery; the fix is in the shared binding scope,
not a group-only guard or delayed workaround.

## Background clipping and vertical text placement audit

The original attached images are the native capture first and official installed-browser capture
second, both Nova/Neutral/bundled Inter. Button's omitted bg-clip-padding painted its transparent
border; the renderer now clips only its background. A native pixel regression failed before the
fix and passes with unchanged 32px layout/hit bounds. The paired field button's painted box is now
126 x 30px on both paths. This is independent of the earlier fractional-width measurement fix.

Installed FieldTitle uses 20px after class merging, not the raw style's 19.25px. Its failing-first
regression covers Nova and Vega; the composed Nova wrapper is now 65px and its following button
starts at y=476.5 on both paths. Fresh native metrics and browser typography evidence are stored
with the captures. Narrow stills normalize pointer position on both paths; this is capture-state
normalization, not a runtime hover fix.

Tileink's shared line metrics now round font ascent/descent and floor upper half-leading before
placing both raster and outline glyphs. The former Y truncation and old UI hit path are removed.
Core underlines, carets and selection use the same resolved lines; empty-line caret and centered
hit regressions also fail before their fixes. An external native test matches 48 browser-measured
size/weight/line-height pairs, preserving exact line-box heights and glyph advances. [Detailed
evidence and limits](typography.md) distinguish this from complete raster/optical fidelity.
After the shared rule change, all 122 release tests, strict Clippy/formatting and all 19 native
Nova/Vega interaction/capture scenes pass. The 11 paired Nova Field nodes have equal Y positions
and heights, including the 65px wrapper and y=476.5 following button. Fresh native and official
browser screenshots/metrics accompany this audit. These checks do not mark all components verified.


## Native Pagination parts

All seven Pagination exports have native parts and paired Nova/Vega light/dark scenes at wide
and narrow viewport sizes. The source's accessible next/previous names survive hidden text and
the decorative ellipsis is excluded from accessibility. Source slots live on their actual roots.

The [Pagination anchor contract](pagination.md#source-element-identity) covers nonnative FieldSet
availability, native href defaults, cancellation, URL replacement, and href-less placeholders.
The authored root retains arbitrary native children, caller-provided data attributes and a
current-page override. The same Button recipe supplies visual and interactive states.

The physical and logical RTL installations share an 80-state browser/native geometry matrix for
padding, both chevrons and compact labels. Live direction changes retain identity and active
state. `node reference/compare-pagination.mjs` checks 74 paired boxes within 0.009766 logical
pixels, including [centered landmarks and range labels](pagination.md#constrained-width-and-page-labels).
Windows UI Automation matched 28 accessible names and Button roles, including names
derived from authored content. The ellipsis now follows the native currentColor cascade.
The comparison verifies all three painted dots in 24 paired foreground states with stable
bounds and identity. Pagination passes the component-level acceptance gate.

![Native Pagination](screenshots/native-pagination.png)

![Official Pagination](screenshots/browser-pagination.png)

![Native compact Pagination](screenshots/native-pagination-narrow.png)


## Gaussian Vega Button outer shadows

Vega Outline now renders `shadow-xs` with Gaussian sigma 1, offset (0, 1), the source's 5% black,
and unshifted border-box knockout. Nova and the other Button variants have no such shadow. Dark
mode is deliberately presented over a gray canvas in this acceptance scene: a translucent surface
must not expose a black shadow interior. All 24 normal/disabled states in both styles match the
browser's sampled RGBA values within one byte; geometry differs by at most 0.02 logical px.
Ghost → Outline preserves native identity and layout, including the final real shadow pixels.

Five samples of the real browser CSSTransition verify the same offset, blur and color interpolation.
A zero-alpha shadow disables its effect extent, including during disabled opacity grouping; its
regression fails before the fix. Core native acceptance independently checks actual Gaussian/hard
shadow output at 1x, 1.25x and 2x DPI. Complete composition, typography raster fidelity and the
other shadow-using components remain separate work. No component verification status is promoted.

![Native Vega Button shadows](screenshots/native-button-shadows-vega.png)

![Official Vega Button shadows](screenshots/browser-button-shadows-vega.png)

## Native RadioGroup

Both exported parts now have independent native implementations with generic typed selection,
arbitrary descendant composition, weak scoped contexts, managed/controlled transactions and named
native submission. Release tests cover source replacement, cross-window rejection, disabled native
button versus span semantics, dynamic ordering/removal and missing values. Real native Nova/Vega
light/dark windows and the official browser harness exercise arrow wrapping, RTL, disabled/hidden
skipping, Home/End no-op, Space versus Enter, readonly focus, veto and reentrant/controlled values.
The default disabled selected span remains a Tab target and does not receive `:disabled` opacity.

The comparison found and corrected a one-pixel dot bias and an oversized overflow target by using
the actual bordered containing box. Native group order is reconciled after descendants prepare,
with a topology/membership cache rather than a per-paint scan. Core now exposes required/RadioGroup
semantics and permits the Focus action advertised by a semantic-disabled focusable span.

The 76 matched root/group bounds differ by at most 0.01044 logical pixels in each style.
Fractionally positioned circle antialiasing still differs (maximum RGBA-channel delta 87);
these pixels need further renderer/reference review before visual parity is claimed.

The [shared native form host](forms.md) now provides explicit owner association, ordered entries,
required-validation focus and cancellable submission/reset with controlled RadioGroup values.
The real mixed-control Nova/Vega matrix matches 90 official states and 540 control rectangles;
public-interface regressions additionally cover disabled checked items and serializer reentrancy.

RadioGroup remains `in_progress`. Further Field/form/Fieldset and ownership/reset gates listed in
forms.md, full custom render/HTML-attribute equivalents, dynamic default-tab edge cases and surrounding
inherited styling still need review. No component is promoted solely for a close baseline capture.

![Native RadioGroup](screenshots/native-radio-groups-nova.png)

![Official RadioGroup](screenshots/browser-radio-groups-nova.png)

## Complete shared CSS and Dialog reference

The official globals import both tw-animate-css and shadcn/tailwind.css. The reference generator
previously retained base/theme layers but lost those imports. A Dialog regression observed
animation-name:none instead of enter; restored imports now exercise the actual 100ms enter/exit
lifecycle. The exact shadcn 4.23.0 stylesheet is extracted from its integrity-checked npm package,
hash-verified with the snapshot; only the small CSS dependency is retained, not the CLI runtime.

Complete-source browser tests now cover Dialog Nova/Vega light/dark and narrow widths, backdrop
blur, initial focus, Tab wrapping after focus sentinels settle, nested Escape/restoration, cancelled
closing, controlled/reentrant proposals and pointer-dismissal settings. This is authoritative
reference evidence for the pending native Dialog implementation, not a native implementation claim.

Correcting the shared styles exposed the Group separator, FieldSeparator thickness and ToggleGroup layout/edge defects
above. Their native fixes remove the wrong zero-width/horizontal-only visual compatibility paths.
The full port and all existing in-progress component fidelity gates remain open.


## Toggle outer-shadow interior regression

Vega Outline Toggle and joined ToggleGroup now use the same Gaussian outer-shadow knockout as
CSS shadow-xs. The earlier analytic shadow filled the caster, visibly tinting transparent light
interiors to RGB 242/243. Native window regressions fail on both paths before the fix and require
the source's white interior afterward. This fixes the paint model, without opaque backgrounds,
per-control color compensation or layout changes. Nova has no such shadow.


## Native Dialog backdrop prerequisite

The pinned Core now exposes a real Gaussian Rect backdrop, independent of liquid glass. Its
own opacity captures background before surface isolation; the background/filter history cache
never contains foreground or faded output. Real DX12 immediate/retained tests verify 1x/1.25x/2x,
nested effects, independent full-repaint equality, background changes, foreground-only movement
and zero/full opacity. A failed-first pixel test also prevents capturing a surface's own shadow.

Tileink's complete release/Clippy/example validation passed, including all 1,712 SVG PNGs identical
to a clean previous commit under the same DX12 environment. These are rendering prerequisites;
Dialog's native Root, focus policies and factory lifecycle are still pending, and its status
is not promoted by the reference scene or a newly available primitive.


## Native Dialog visual parts

Seven exports now have real native implementations: Content, Portal, Overlay, Header, Footer,
Title and Description. Eight release tests cover source line boxes, accessible Heading level,
backdrop, responsive geometry, source replacement, stable IDs during fading, custom radii, and
Footer insertion/clear without stale layout. All 153 crate release tests and strict Clippy pass.
Eight native Nova/Vega, light/dark, wide/narrow captures match 72 corresponding official boxes
within 0.02 logical pixels. `node reference/compare-dialogs.mjs` validates the retained evidence.

The source's default Nova desktop popup is 384x285 and Vega is 448x290 in this fixture; narrow
popups are both 448px wide with reversed action order. These are real native windows, including
Gaussian backdrop and focused editing. The example fixes the popup open and requests input focus
explicitly. Root, Trigger and Close, automatic transitions, dismissal, controlled transactions,
focus/restoration and factory unmount behavior remain required work. Dialog is in_progress,
not verified; geometry evidence does not prove complete font raster or behavioral fidelity.

![Native Nova Dialog parts](screenshots/native-dialog-parts-nova-light.png)

![Native narrow dark Vega Dialog parts](screenshots/native-dialog-parts-vega-dark-narrow.png)


Dialog's next lifecycle prerequisite has separate real evidence: the official nested-exit case
keeps child animation paused, confirms immediate parent Escape ownership and eventual restoration
to the outer trigger. Core release tests cover suspension, all independent boundary domains,
idempotence, explicit/suppressed final focus, reopening, parent-first removal and rapid close before
automatic entry dispatch. The native parts window also exercises the public prepare/event bridge,
checking released background semantics with retained popup/input identity and committed focus.
Root factory, controlled transactions and automatic enter/exit are still pending native work.


## Native Dialog Root checkpoint

This checkpoint supersedes the earlier pending-Root notes above. All ten named parts now have
real native code, including a typed body factory, managed/controlled proposal transactions,
weak scoped contexts, native Trigger/Close adapters, title/description associations, one source
100ms ease timeline, actual exit teardown and completion callbacks. Static form composition puts
the real first input in the tree before automatic entry; no test-only focus request is installed.

The eight Root windows exercise first input focus, full Tab wrapping, nested closing/restoration,
actual content retirement, edited uncontrolled values resetting on reopening, changed input ID,
and ordered open/close completion. All 72 matching boxes differ by at most 0.01855469 logical px.
A separate held-exit window and official browser case verify a final-focus resolver runs only at
manual unmount, once, with no premature close completion. The programmatic native action uses the
normal scoped command route, matching the reference's direct actionsRef invocation.

Additional failed-first regressions prevent old trigger payload reuse and focus-resolver borrow
panics. Five headless Root tests cover safe-phase factory eligibility, rollback/allocation ownership,
retired/cross-window contexts and retained identity during chrome changes. These are separate from
native focus/paint proof. Full default/render/empty/inheritance, non-modal focus-out/scroll-lock,
mode/focus/outside/controlled window matrices, pre-Root detached handles, haspopup/controls semantics,
touch and broad raster fidelity remain required work. Dialog stays in_progress.

![Native Root Dialog](screenshots/native-dialogs-nova-light.png)

![Native Root narrow dark Dialog](screenshots/native-dialogs-vega-dark-narrow.png)

The Root checkpoint passes all 165 release tests, formatting and strict all-targets Clippy. All
eight native style/mode/width cases also verify physical backdrop dismissal. Reconfiguring an open
Dialog no longer repeats the initial-focus resolver: the resolved entry policy is reused until
a real new entry. The failed-first lifecycle regression prevents this callback replay.


## Dialog state and focus matrix

All 167 release tests, formatting and strict all-targets Clippy pass. Seventeen real native
scenarios now cover modal/nonmodal/trap policies, controlled/reentrant/vetoed proposals,
backdrop opt-out, default/footer/no Close, custom/suppressed initial/final focus, held exits and
forced physical remount with unchanged logical open. The official browser independently verifies
the latter remounts a fresh input and emits [true, false, false] through a later Escape.

Failed-first regressions fixed stale managed trigger ownership and closing deferral state, and
removed the incorrect persistent suppression of remounting while logical open remains true.
Eight style/mode/width windows retained all 72 source geometry matches in that checkpoint.
The latest Dialog scope and evidence are recorded in [Dialog](dialog.md).


## Dialog Portal focus continuation

The official and native scenarios now include seven additional focus/Tab cases (24 native cases
in total). Direct external programmatic focus stays open; forward Tab exits to the control after
the trigger and requests focus-out closing; reverse Tab returns to the trigger and stays open.
Veto, disabled closing and enabling it while open match the pinned browser. A failed-first native
continuation check exposed the old physical-controller ordering. SDK regression coverage verifies
logical anchors, nested traps, programmatic-only owners and invalid anchors, and typed focus origin
prevents confusing programmatic focus visibility with keyboard navigation.

All 167 crate release tests and strict all-targets Clippy pass against published SDK 8ede6263.
The SDK passes 1,181 library tests (one ignored), integration/doc tests and strict release Clippy.
Eight native style/mode/width windows retained the 72 corresponding geometry checks. Later
acceptance added scroll routing and native touch focus. [Current Dialog evidence](dialog.md)

## Accordion root checkpoint

The original checkpoint covered the Root value controller. The current renderer has desktop
evidence for Root, Item, Trigger, and Content with 20 Release DX12 windows.
See [current Accordion acceptance](accordion.md#current-windows-desktop-acceptance).


## Independent Card composition checkpoint

The fixed template is removed. All seven source parts are independent native containers; caller
content retains its real root, control state and identity. Real ancestry replaces footer/action
flags and copy/body wrappers. A window-local weak structural index covers nested/hidden Footer and
Header selectors, nearest spacing, any-small-ancestor title metrics and direct edge images.
Source replacement/retirement, rejected factories, reparenting, invalid/foreign configuration and
explicit font/padding overrides have separate regressions. Ring and Vega shadow coexist on one
actual native root without layout border compensation; all layout uses official Taffy.

The shared source/native fixture covers both styles/color modes and five composition groups.
The official install transform's unconditional Vega Content column recipe is preserved. Card
remains in_progress: unrestricted static hierarchy overflow, raw inline/render/attribute and broad
raster fidelity are still required. This checkpoint does not mark the registry or App retirement
complete.

Subsequent checkpoints verified external static clipping, authored data attributes, mixed inline
formatting and literal source text. Source edges now skip text and assembly nodes while preserving
native layout. Both native themes match the pinned browser's wrapping and inline anchor bounds
and pass keyboard activation checks. The live spacing source also drives caller-authored
negative margins. A shared Card scene exercises spacing presets, default restoration and
edge-to-edge content in native windows and Chromium. Authored RTL also drives the Card's
logical grid columns, footer order and default text alignment. A nested LTR scope and
real Tab traversal match the installed reference. Header inline-size containment
also follows the installed grid's intrinsic width. The native named width reading
uses the closest ancestor's content box, including when only padding changes.
Committed Footer, image, Action and size changes now settle their selectors in the same frame.
The live browser comparison isolates an automatic optical sizing difference in implicit grid
columns. Direct and Header-nested absolute children now follow the browser's containing-block
overflow policy in all four profiles. Positioning, layout and the rounded hit boundary are checked
as the same Card changes position. Broader composition and raster review remain open.
See [Card details](card.md).

Physical scale captures now exercise Card composition, edge images and fractional boxes at
100%, 125%, 150% and 200% in both palettes and styles. Card's painted surfaces choose the
layout pixel grid, and the renderer applies the same fitted padding edge to positioned overflow.
[Card display scale](card.md#display-scale-and-fractional-edges)


## Native Empty composition

All six Empty exports have independent real native roots, optional/arbitrary authored content,
live media variants and theme bindings. The native/browser acceptance covers both styles and modes,
with retained action interaction. Layout under an explicitly matched optical-size condition is
checked separately from the unmodified default browser appearance; see [Empty evidence](empty.md).
Automatic SVG size/color/shrink/pointer defaults now resolve at the actual native leaves, including
nested children and generated root aliases, while explicit caller declarations retain priority.
Same-window candidate rejection is validated before replacing accepted bindings. EmptyDescription
also supplies automatic direct-child link underline/hover rules, with no manual prose context and
no invented clipping or paragraph spacing. Caller-added border widths now paint the source dashed
style with live theme defaults, while explicit styles/colors remain caller-owned. Four actual native
windows cover zero, uniform/nonuniform, solid override and live-token cases. Renderer a9399db6
also supplies Default-media SVG measurement without fixture-authored dimensions: four fresh native/
official profiles cover 16 phases, 128 identical boxes and 64 identical solid-ink pairs. Balanced
wrapping, live source attributes and RTL direction, inherited leading, automatic link selection
and the four-display-scale matrix complete the stock source contract. Empty is verified.


## Native Collapsible

All three parts have native roots, transactional open state, pointer/keyboard activation,
retained/unmounted content and native beforematch/reveal integration. Real official and native
windows compare 88 visible boxes (maximum 0.014648px), 24 ordered change events and 12 surface/
border samples without font normalization or geometry offsets. Twelve semantic/edge/layout
regressions include a failing-first same-frame factory-close flash test. The entry remains
`in_progress`: unrestricted render/attribute/name composition, source transition/dimension state,
authored motion, additional nested/portal/RTL/form cases and broad raster/focus checks remain.
See [Collapsible](collapsible.md).


## Native Sheet edge presentation

Sheet's eight runtime exports now use the native Base Dialog controller with independent edge
recipes. Actual 32-window acceptance covers four sides, Nova/Vega, Light/Dark and two viewport
widths. 352 popup/part boxes match the official browser exactly; pointer/keyboard, fresh state,
controlled/veto/source replacement and theme/side behavior have focused evidence.
[Sheet](sheet.md) records shadow, rich-content and broader behavior/raster gates; the entry remains
in_progress. Current inventory is 26 native entries and 38 pending; zero fully verified. This
checkpoint is not App migration or retirement of the old component library.


Sheet's shadow-lg now contains both installed CSS layers through Core's native shadow stack.
The new profile regression failed first with the old one-layer capture; 224 actual shadow-edge
samples now match within 2 RGB units, without changing the 352 matching layout boxes. Dialog's
existing eight-window/72-box regression remains intact. This closes the primitive's one-layer
limitation; broader component motion/composition/raster gates remain in_progress.


## Alert Dialog and native clarity

All twelve AlertDialog exports now have native parts using the shared modal controller and a
window-local structural selector cache. The 43-window Windows acceptance includes the source
size/media matrix, text and SVG metrics, composed links, and initial focus after nested body
mounting. See [current Alert Dialog evidence](alert-dialog.md#current-windows-desktop-acceptance).

The reported native text softness had two independently reproduced configuration causes: unfitted
fractional paint and a Windows UI RGB-mask default. Core now provides fitted resting UI paint and
a consistent declared grayscale policy. Actual primitive/window images and GPU regressions pass;
[Text clarity](text-clarity.md) preserves the original comparison and reproduction steps. Neither
this fix nor the current native module count completes the full registry or App migration.


## Direction context and native consumers

DirectionProvider and use_direction now have native window-local context ownership, nested/default
and portal inheritance, alias-aware leases and source replacement. RadioGroup and ToggleGroup
consume it without conflating behavior direction with visual layout direction. Four source and
four native windows cover Nova/Vega and Light/Dark, two direction states, 120 matching boxes
(maximum delta 0.00292969px) and 16 matching keyboard transitions. Eight focused regressions include
a failed-first reentrant-retirement case and the independent CSS-layout contract.
[Direction](direction.md) records the native interfaces and remaining integration gates.
At that initial checkpoint there were 29 native entries in progress and 35 pending, with zero fully verified.
The full 64-component/387-export target, App migration and legacy retirement remain open.


## Anchored Popover

All six pinned Popover exports now have real native parts. The default bottom/center/4px
positioning uses the pinned Floating UI pipeline translated to Rust; 3,888 source-generated
geometry cases cover logical/physical sides, alignment, RTL, overflow, flipping, shifting,
zero/tiny anchors and negative offsets. Invalid geometry returns a frame error.

Four real native and browser windows cover Nova/Vega and Light/Dark, with 64 matching boxes
(raw translation differs by at most 0.432129px because browser positioning rounds to device pixels
and native semantic bounds preserve the affine). Seven complete event sequences match, including
focus-out before intentional outside click, close veto, multiple triggers retaining the popup,
controlled state, Escape, modal background blocking and the modal active-trigger cutout.
Nineteen actual windows also recheck Dialog, Sheet and AlertDialog after the shared surface seam.
Popover hover now preserves rest/close timing, safePolygon cursor intent and quick-click takeover.
Nine actual native/browser cases compare complete events, focus and activation. An independent
2,520-path official oracle verifies corridor geometry and cursor-speed decisions. Live trigger
retirement, disable, hidden geometry and root teardown have focused regression coverage, including
a failed-first teardown case. [Popover](popover.md) records the remaining clipping, nested/touch,
composition and complete presentation gates.
The full target remains 64 components/387 exports, App migration and legacy retirement.


## Native Breadcrumb

All seven source exports now have independent native parts. Sixteen actual native/browser scenes
cover Nova/Vega, Light/Dark, 640/320px windows and inherited default/custom colors, with 240 matching
exposed boxes (maximum delta 0.014648px) and matching native Enter/Space/Tab navigation. Current-page
semantics and visible text use one live source; the failed-first missing-name case is fixed at
that source. Default/custom separators, placeholders, retirement and node identity have focused
tests. Fifty-six independent browser samples verify the inherited color transition; actual
custom-color captures verify separator/ellipsis currentColor paint. The typed Link render adapter
retains the native root and applies the source attribute precedence. [Breadcrumb](breadcrumb.md)
records the RTL geometry, disabled-state and authored typography lifecycles, and 224 paired text
lines across four device scales. The same locked renderer passed the native accessibility and
source-install comparisons. Breadcrumb passes the component-level acceptance gate.


Native typed Tabs, source interaction oracle and real window acceptance: [Tabs](tabs.md).


Bubble is verified on Windows, including all four parts, authored render targets, live
direction, positioned and clipped descendants, and standalone source installation. Native
and Chromium captures cover Nova and Vega in both modes across four display scales.
The official Taffy fit-content difference remains documented. [Bubble contract and evidence](bubble.md)


## Native Tooltip content and shared anchored placement

TooltipContent now has a real native portal, source-derived skin/arrow and retained arbitrary
body. Root/Trigger/Provider remain unimplemented. Sixteen actual native/browser scenes compare
864 boxes (maximum delta 0.007812px) and 288 semantically hidden arrows at their opaque centers.
The shared Popover positioning still passes its seven event sequences and 64 boxes. Independent
Floating UI oracles cover 3,888 zero-arrow and 10,368 visible-arrow cases, including distinct
logical/layout directions and integer client boxes. Failed-first ownership, bordered-arrow
world-coordinate and multiple-child-gap regressions cover the bugs found during this checkpoint.
[Tooltip](tooltip.md) records exact evidence and remaining interaction/composition/raster gates.
The inventory is 33 in progress, 31 pending and zero verified. The complete registry, App
migration and legacy retirement remain the target.


## Native Tooltip interactions and retained anchored roots

All four Tooltip parts now have real native implementations. Root state, weak handles and provider
participation have separate owners; Trigger aliases the actual caller action; Provider shares the
typed logical-scope mechanism with DirectionProvider. The native popup uses source hover/focus,
press, disabled and instant-group policies without acquiring modal focus or document scroll lock.

Failed-first regressions fix queued-open reference presses, focus-open hover closing, actual
non-hoverable portal hits, later controlled-open payload forwarding, exact provider grace lifetime,
closed default trigger retention, missing-reference teardown and mouse compatibility dismissal.
Stable root-owned inputs now update an already mounted Tooltip or Popover on reconfiguration
without invoking its body factory; rejected inputs retain working subscriptions.

Fifty-four real DX12 windows passed; Tooltip matches ten browser input sequences with 87 exact
readings and 28 boxes (maximum delta 0.013672px). Existing Content, Popover and modal-family
baselines still pass. See [Tooltip](tooltip.md) for the capture and root-cause evidence.
The registry remains 33 in_progress, 31 pending and zero verified: cursor/touch/render/handle,
clipping and broader motion/DPR requirements remain, followed by the complete App migration and
legacy retirement. Part implementation is not a claim of full registry completion.


## Native Hover Card

Hover Card passed Windows desktop acceptance for its three public parts. Nine native and
pinned-browser mouse and keyboard sequences match all 76 state readings and 36 exposed boxes,
with a maximum difference of 0.011719 logical px. Four additional touch profiles match 20
records across single tap, held contact, release, keyboard opening and mouse re-entry. Win32
device provenance prevents the source-less refresh after touch release from opening a preview.
[Hover Card acceptance and remaining differences](hover-card.md#windows-desktop-acceptance)


## Table: native document formatting parts

All eight Table exports now have working native parts, shared intrinsic column/colspan formatting,
source collapsed-border allocation, bottom captions, retained row color input and horizontal
content scrolling. Source/body column widths and lifetime/edge behavior are tested independently.
The scrollable grid paints the collapsed rules above row fills, using the same scroll transform
and clip as the table. The native and pinned-browser runs match 860 boxes and 90 paint samples
across standard tables, controls, section order and spans. [Table](table.md) records the remaining
gates. Table remains in progress.

Table's viewport and grid now resolve direction independently. Inherited RTL reverses the grid
and changes the scroll origin, while a grid-only declaration leaves the viewport's direction.
The native and pinned-browser direction scenes match 296 boxes, 44 rule samples and 20 text
positions, including physical-left headers and logical-start body cells.

The Table allocator now resolves explicit grid widths and shared column constraints from each
cell's sizing declaration. The seven native and pinned-browser sizing cases match 456 geometry
measurements and 24 paint samples across clipped boundaries and percentage-sized content.
The native test also checks live source replacement with retained cell identity.

Percentage widths inside cells resolve after column allocation. Seven installed Chromium cases
exercise ordinary, minimum and maximum widths, overflow and nested RTL blocks.
[Percentage widths inside cells](table.md#percentage-widths-inside-cells)

Declared columns and column groups contribute independently of cells. The allocator handles pixel
and percentage preferences, repeated tracks, cell minima, extra tracks and RTL order. Eleven
Nova and Vega scenes match 396 native/browser boxes and 264 solid samples across both palettes.
[Declared columns](table.md#declared-columns)

Collapsed columns preserve the original row-height measurement and the logical cell slots. The
presented cells and caption use the final inline extent, including under group inheritance and RTL.
Chromium and DX12 verify which content paints, which lines remain visible, and pointer activation
in partially and fully collapsed cells. [Collapsed columns](table.md#collapsed-columns)

Column and group backgrounds now use the logical originating column and the presented cell's
clip. A retained Canvas paints solid colors, gradients and image tiles behind the cells and
shares their scrolling plane. Six Chromium and DX12 cases match 288 boxes and 3,084 paint
samples in Nova and Vega in both palettes.
[Column and column-group backgrounds](table.md#column-and-column-group-backgrounds)

Table also resolves authored block sizes through the grid, section and row allocator. In Nova
and Vega, five pinned browser scenes match 208 native geometry measurements and 20 collapsed-rule
samples. The cases cover grid limits, section heights, fixed and percentage rows, captions
outside the grid and an RTL row span. [Table block sizing](table.md#block-size-declarations)

Table resolves descendant percentage heights using the final content box when the grid or cell
provides a basis. Nine Chromium cases cover row stretch, live declarations and overflow.
[Percentage heights inside cells](table.md#percentage-heights-inside-cells)

Caption min-content now contributes to the table's width. The validation covers regular wrap,
unbreakable overflow, width limits, caption-local direction and horizontal wheel movement.
Fitting lines stay centered when another line overflows to the caption's inline start. The two
mixed-line cases add coverage in both directions. Nova and Vega match 244 measured boxes and
68 line paint samples across both palettes.
[Table caption sizing](table.md#caption-width-and-wrapping)

Table cells and headings can wrap with separate minimum and preferred widths measured by the
renderer. The wrapping check includes capped widths, emergency word breaks and a row span.
[Table cell wrapping](table.md#cell-and-heading-wrapping)

The Table semantic snapshot now uses the grid's committed coordinates and header identities.
The native tests cover spanning cells, RTL, section order and live visibility.
[Table semantics](table.md#semantics-state-and-input)

The Windows Table viewport displays a classic scrollbar along each overflowing axis.
Both Nova and Vega compare DX12 with Chromium for coupled gutter space, LTR and RTL
placement, pointer input and retained keyboard focus. Native resize tests cover
clearing both gutters while keeping the document mounted.
[Table scrollbars](table.md#classic-scrollbars)

Nested Tables now reveal focused controls from the inner viewport outwards and keep
independent wheel input on the first viewport that can scroll. The Nova and Vega
fixtures compare both offsets and control activation with Chromium.
[Nested Table scrollports](table.md#nested-scrollports)


## Native Avatar parts

All six source Avatar parts now have independent native composition, shared-cache decoded image
cover, conditional fallback content, weak provider lifetimes and actual mixed border paint.
Avatar is verified in Nova and Vega light and dark. Companion Chromium and DX12 evidence
covers authored roots, image lifecycle, nested paint and hit testing, RTL group layout,
Windows UI Automation and fractional display scales. The component's acceptance scope and
display-scale measurements are recorded in [Avatar](avatar.md).

Select now has all ten native parts, retained popup/scroller ownership, both collision policies, 18 actual native/browser viewport cases and real input/capture evidence. It remains in_progress and unavailable to installation while its interaction/composition/motion/form gates are incomplete. See [Select](select.md).

Global-theme radius review remains required for earlier recipes: the generated CSS uses multiplicative radius families; offset formulas only coincide with them at the default neutral radius. Select now compares actual global-radius browser readings.

## Item and explicit metadata

Item has ten independent native parts, SVG/image helpers and a 132-case Nova/Vega light/dark
matrix with 296 native states. Ready-image frames cover natural/cover sizing, rounded clipping and
dynamic variants. Shared metadata handles explicit attributes, aliases and structural caching.
Resource retirement has focused regression coverage.

A single-paragraph description now uses real shaped two-line ellipsis while preserving source
and copy. The shared upstream shaping pin also fixes a discarded wrap-space shifting its last line.
Explicit InlineText paragraphs share a global visual-line budget, native anchor owners and
direct-child link styling. All 64 initial paragraph boxes and anchor font-content verticals
match the browser; 24 additional measured font cases cover size/weight/nested-font boundaries.
Arbitrary separate children do not yet merge into that inline flow.
Focus scrolling in the explicit description/paragraph composition matches 40 real native Tab
states and retains shaped runs through zoom/rotation and viewport resize. The Windows Hebrew
fallback aligns 40 initial and 72 focused anchor boxes with Chromium within 0.03px.
General ancestor scroll chains and unrestricted host/slot composition remain open. Explicit inline
focus paint now follows the rounded union of expanded fragments. All 252 outline-only
native/browser scenes and 612 states pass the strict font-box and interior contour checks.
Fractional clip edges and full raster and physical monitor-DPI fidelity remain under review. A further
148 actual native/browser input cases separate focus ownership, reveal and ring presence across
hidden/visible programmatic focus, Tab and physical pointer actions. Item passed Windows desktop
acceptance. The official color-transition comparison checks 144 intermediate and settled paint
samples, four Windows link names and 20 real link interaction states. The accepted official Taffy
fit-content difference remains visible in long-title text. See [Item](item.md) for evidence,
remaining differences and root causes.

## Native HTML Select

NativeSelect, NativeSelectOption and NativeSelectOptGroup now have independently authored retained
Rust parts. The browser oracle uses the untouched installed source. The pure selectedness engine
checks 510 actual HTML API/form states; actual native parts check all 34 initial identities, form
readings and intrinsic widths, plus callback-failure, lifetime and owning-Form edge cases. The real
window harness compares both official styles and modes, physical hover/Tab and keyboard sequences.
The native popup follows the window work area. Eight browser and native captures verify the
painted rectangle above and below the owner, with 24 matched keyboard states and eight native
coordinate selections. The evidence is retained in the repository.
[Native Select placement](native-select-placement.json)
Native Select passed Windows desktop acceptance for all three public parts and is available for
source installation. Five long-picker profiles verify the font-relative viewport, committed
scroll position and actual thumb dragging. The final Windows replay covers 541 popup input states
and 83 standard UI Automation states. The inline baseline, Invoke alias and other remaining
platform differences are recorded in [Native Select](native-select.md).

## Combobox native checkpoint

[Combobox](combobox.md) has native counterparts for all sixteen pinned source exports: Root,
Trigger, Input, Content, List, Item, Group, Label, Empty, Separator, Value, Collection, Chips,
Chip, bare ChipsInput and `use_combobox_anchor`. The full form/composition/
assistive/motion/raster gates remain open. The inventory is 44 in_progress, 20 pending and
zero verified; all 64 components, App migration and legacy retirement remain required.

The original single/selected native comparison covers eight Nova/Vega light/dark scenes,
136 states and 320 boxes with zero geometry error. The explicit geometry-anchor matrix adds
eight actual styled/bare-input windows, 32 states and 192 boxes (maximum delta 0.00313px).
Those scoped checks cover value/query/open state, callback order, focus, source popup colors,
painted label ink and moving/resized/fractional anchors. They do not establish full raster
or component parity. Native assistive option selection is still unverified.

The Chips/Chip checkpoint adds eight real native windows, 112 states and 592 measured boxes
(maximum delta 0.015625px). Controlled Source values/query/open callbacks, keyboard and pointer
focus, deletion veto, RTL keys, availability and wrapping agree. Failed-first native checks
exposed first-character loss during deferred focus and unintended opacity on disabled bare
Input. The fixes use the real editor transaction and source style policy, preserving undo.
A regression prevents Root retirement during an application callback from scheduling obsolete
focus. Native Toolbar publication has gfx_ui platform mapping tests. Selected-fragment focus
barriers wait on actual committed native rows instead of guessing a number of frames. Weak
editor ownership cannot retain removed input parts, and dead fragment barriers are pruned.

Collection and function-child Value remain layout-free native fragments; retained rows publish
reactive payloads and indices only after successful native structure commits. Reentrant value
and highlight callbacks cannot overwrite newer selection. Matching Input lifetime also owns
its default focus/geometry reference, including for bare ChipsInput. Root and component scope
are validated before mutation or application serializers run. No gfx_components code is used.

Standalone Trigger adds eight actual Source/native windows, 184 states and 564 boxes with zero
geometry error. Keyboard/pointer opening, input/controls roles, selection, highlighted options,
callback order, availability, live resize, Tab focus-out and typeahead agree. Failed-first tests
cover source-parent selectors, conditional absence, native disabled overrides, search-session
filtering, caller handler lifetime and navigation before current rows have committed. The shared
text key callback receives live BuildContext to settle data before navigation. All four scoped
Combobox matrices were rerun from the final native executables: 32 windows, 464 states and 1,668
boxes. Full component/raster/forms/motion/assistive parity remains open; the entry is in_progress.

## Native Message composition

Message passed Windows desktop acceptance for all six caller-composed parts. The four-profile
baseline covers 72 states and 812 part rectangles, including named ancestor selectors, live slot
attributes, Ghost Bubble composition, inherited direction and Avatar translation. The control
composition checks 72 focus and action states and 824 measured bounds, including independent
alignment and action focus across a physical portal. The enabled
pixel-fitting policy passes the text edge and coverage checks. The two known intrinsic-width cases
and remaining platform coverage are documented in [Message](message.md).

## Message Scroller

Message Scroller passed Windows desktop acceptance for all six parts, commands and subscriptions.
Four native windows compare measured gutters, signed offsets, two-axis visibility, keyboard,
wheel and rail input with the pinned browser. Repeated IDs appear in source order. During a live
subscription, threshold crossings on earlier registrations can change their shared visibility.
A separate Release test exercises steady scroll with up to 2,000 retained rows and a live
visibility reader.
[Message Scroller evidence and remaining differences](message-scroller.md)

## Input OTP

Input OTP passed Windows desktop acceptance for all four parts. Four Nova and Vega light
and dark profiles match 96 editing states and 240 geometry boxes. Twelve Windows UI Automation
readings check the name, value and editing hint through empty, populated and cleared states.
[Input OTP Windows scope and remaining differences](input-otp.md#windows-desktop-acceptance)

Dropdown Menu passed Windows desktop acceptance across the Nova and Vega recipes. The
comparison covers 252 mouse and keyboard states and 72 touch states, including automatic
group naming in Windows UI Automation. See [Dropdown Menu](dropdown-menu.md) for the evidence
and remaining differences.

Context Menu shares the native menu parts with Dropdown Menu. The Windows desktop acceptance
covers right-click, keyboard and long-press entry, focus containment and return, edge placement,
and touch release. See [Context Menu](context-menu.md) for the comparison and scope differences.

Dialog passed the Windows desktop acceptance for modal, nonmodal and focus-trap policies,
portal lifecycle, scroll locking and default focus on touch. The reference checks cover 24
policy and lifecycle scenarios, 144 layout boxes, 25 scrolling offset pairs and 44 paired touch
focus states. See [Dialog](dialog.md) for the accepted scope and remaining differences.

Menubar coordinates sibling popup lifetimes and one roving tab stop. Windows desktop acceptance
matches 784 settled interaction states, 8,524 part rectangles and 40 animated popup boxes.
The comparison covers default, translucent, inverted and inverted translucent palettes.
[Menubar results and remaining differences](menubar.md)

Navigation Menu uses a single anchored popup for typed item values, with retained and lazy
content lifetimes. See [Navigation Menu](navigation-menu.md) for keyboard, pointer, geometry
and Motion acceptance.

## Resizable

The three native parts now support constrained pane weights, explicit or implicit
splitter targets, horizontal and vertical input, collapse, keyboard navigation,
semantic range control, and stable-ID layout restoration. Splitter defaults
respect cancelled key presses and leave paging to the containing viewport. See
[Resizable](resizable.md) for the Windows and browser evidence and open gates.


## Command

All nine pinned Command parts now have retained native implementations. Search scoring,
virtual highlight, action callbacks and the modal focus handoff have dedicated tests.
The Windows DX12 and Chromium matrix covers inline palettes, controlled filters,
long-list navigation and CommandDialog in Nova and Vega, light and dark. The Windows
UI Automation and touch replay verifies option focus, selection, search, modal disclosure
and Escape focus return. See [Command](command.md) for the accepted scope and open parity cases.

## Native Calendar

Calendar and CalendarDayButton use retained civil-date grids, native Button and NativeSelect.
The Windows and Chromium reference runs cover selection modes, keyboard focus, bounded navigation,
responsive month flow, RTL and actual dropdown options. AfterCaption follows the last month
caption in forward and reverse Tab order while spanning the full months row visually.
Static date cells remain square across month changes. The optional month transition matches
the source caption fade and directional week slide, with focus and reduced-motion coverage.
Windows Automation exposes the month and footer as readable, nonfocusable statuses.
Applications can supply a typed date button palette without changing geometry or selection.
Calendar also accepts validated SVG chevrons for navigation and caption dropdowns.
An authored native footer publishes its own live text and can restore the configured text footer.
Authored interactive date contents follow retained slots and preserve the native button owners.
Caption and week-number visuals receive the current month and week through the same typed API.
The focused date publishes native key presses and supports suppressing keyboard activation.
Passive date cells and both kinds of column header accept native visuals with their retained names.
The public grid snapshot exposes the displayed rows and each date instance's native modifiers.
Selection and focus can target an exact displayed instance when dates repeat between months.
Localized number glyphs preserve the date identities and dropdown values of the native calendar.
Optional arithmetic supplies week labels and navigation steps while the civil grid retains its bounds.
The same date rules cover the Calendar's initial month, date bounds, range length, and caption choices.
Windows touch injection exercises date selection, ranges and next-month navigation.
An authored native container can keep its own children, semantic owner and pointer handlers.
Authored month and grid containers retain native roles, date focus, and live period data.
Authored week rows retain their selection and focus behavior and receive live week dates.
Authored navigation and native button labels can use the same live month proposals.
The native caption refreshes authored month choices across years and supports 13-period calendars.
Named date rules drive authored date palettes, and native layout surfaces accept application styles.
The live grid name can be localized separately from the caption.
Native month and year selector visuals retain their popup controls and date choices.
The standalone date button responds to its authored focus modifier on the same native owner.
Calendar and CalendarDayButton are verified against the pinned Base wrapper on Windows.
[Calendar contract and evidence](calendar.md)

Card alignment inheritance now preserves authored Center/Left/Right across both directions,
live source changes, default restoration, nested opposite directions and local/explicit overrides.
Logical Start resolves at the native Text leaf. The cached native style
reader excludes its own declaration. Four real DX12/browser theme profiles cover 24 retained
states, 144 matching part boxes and 96 font/alignment/ink pairs (at most one pixel ink delta).
Card is verified on Windows with the official Cosmic Text mixed-font RTL order
difference recorded in its [acceptance evidence](card.md#windows-acceptance).

Card form composition now has 52 real retained source/native interaction states across both
installed styles and modes. Input editing, Label forwarding, checkable keyboard actions, Save/Reset
and live palette/size changes match, with 572 boxes within 0.009765625px. This removed an invented
explicit-name requirement from Checkbox/Switch; shared install clears retired declarations while
keeping Label relations. Windows UI Automation verifies the names, supported patterns
and provider identities across the form's value, size and reset changes.

Native component/default typography and authored root declarations now have independent
per-field ownership. A family-only override retains local size, line height and weight;
clearing fields restores current defaults, and reconfiguration keeps the original author source.
Four real DX12/browser profiles cover 48 retained states, 288 identical part boxes and
96 matching text-attribute rows per browser condition. CardTitle/Label unitless leading
now follows root/descendant font-size changes and small variants. Exact pixel and native
normal policies remain separate. The unmodified source's optical-auto ink difference is
reported independently; see [text styles](text-style.md).

Generic font selection now preserves valid mappings instead of assigning arbitrary first faces.
The serif window regression replaced Agency FB with the source's actual Times New Roman and
removed a 21px title-width error. Headless and native windows share the same policy.
The expanded text-style profiles verify 18 selected font-family sets and eight matching
retained serif PostScript faces. The separately labelled optical-none condition has at most
two pixels of ink-width delta. Default optical-auto source screenshots remain untouched and
measure up to 14px difference at 28px Inter; that general font-axis contract is still open.
KbdGroup's named UI mono stack separately replaces an unrelated generic choice; two raw +
separators retain source geometry within 0.031250px across 104 boxes. Code Block shares
the source-order selector. No font metric offset, renderer coverage change or dependency
fork is involved. Variable-font optical axes and broader fallback coverage remain open.

## Progress consumer border checkpoint

The five surfaces now retain the official universal border color with zero default widths.
Consumer widths/colors/styles survive rebinding and live theme updates. Four actual native/browser
profiles match 120 boxes and 120 solid border samples exactly. Progress remains in_progress;
[scope and root cause](progress-style.md) distinguish this checkpoint from full style/transition parity.

## Progress live declaration transitions

The Indicator now presents source and caller-owned width, color, border, radius and opacity changes
on the shared native Motion runtime. Four actual native/browser profiles at five times match
180 boxes within 0.010621px and 540 solid/edge samples exactly. Raw values and owner identities
stay immediate and stable. See [native transitions](progress-transition.md) for root causes, tests
and the remaining property, Intl, paint/hit order, platform AT and DPR/raster gates. Progress remains
`in_progress`, and the full registry still has five verified components.

## Progress default locale checkpoint

The source-default percent branch now uses the root's locale and preserves raw readings, null,
negative zero, affix placement and live owner/subscription identity. All 47,863 independent
CLDR expectations pass; the untouched browser helper separately records version-dependent
locale-data differences. Four actual native/browser profiles match 384 boxes, 256 text fields
and 384 solid track samples. See [locale formatting](progress-locale.md). Full explicit Intl
options and the remaining paint, platform AT and raster gates remain open; Progress is still
in_progress and the registry remains 64 components / five verified.

## Progress explicit standard numeric options

[Standard numeric options](number-options.md) distinguish absent/default percent formatting from
an explicit decimal option bag. All 87,030 independent standard/CLDR expectations pass. The 899
browser differences remain recorded and open. Four real native/browser profiles match 384 boxes,
256 text fields and 384 solid samples. A failed-first width regression now retains accepted
CSS declarations across invalid assignments and clears them on null. Full Intl options, remaining
style/paint, platform AT and raster gates remain; the registry stays 64 components / five verified.

## Progress standard currency formats

[Currency formatting](number-currency.md) composes official currency data with the shared exact
precision core. All 91,908 independent standard/CLDR expectations pass; 8,362 browser
numeric/data differences remain recorded and open. Four actual native/browser profiles match
384 boxes, 256 text fields and 384 solid samples. Full resolved identity metadata prevents
sparse code records falling through to parent symbols, and field-wise separator overrides
preserve numbering systems. Unit/notation, locale matcher and full paint/AT/raster gates
remain open. The registry remains 64 components / five verified; App adoption stays on HOLD.

## Progress platform accessibility

[Platform accessibility](progress-accessibility.md) covers ProgressLabel names, finite numeric
ranges and the separate read-only string when the source has no finite value. Four Chromium and
Windows DX12 profiles compare 64 control states and retain UI Automation identities throughout
the updates. Native indeterminate Progress preserves the authored text and omits a numeric range.
The report also records Chromium's 0 value on the Windows range provider for that state.

## Multi-root Direction checkpoint

DirectionScope supports disjoint roots without adding a container or changing native child order.
Explicit nested scopes share physical roots and preserve default resets. Repeated context/forest
changes release memberships without accumulating owner callbacks. Consumer-only teardown defers
unrelated ancestry resolution until preparation. Three shared cleanup regressions and eight forest
tests pass with the existing Direction cases.

The final source-installed Git graph passes 1,342 Release tests in 128 suites, five original ignores,
documentation/formatting/strict all-target Clippy, 53 Python evidence tests and eight Node integrity
tests. Original/fragment native and pinned browser scenes cover eight native windows, 240 boxes
within 0.002930px and 32 keyboard/selection outcomes.
[Direction](direction.md) records the interface, source/executable hashes and captures.

The two public Direction exports now pass native acceptance, including a direct
source install in an independent Cargo project. At this checkpoint, six of 64 entries were
verified. Run `python tools/audit.py` for the current count. Consumer-specific paint and
typography, App migration and legacy retirement
remain open.
