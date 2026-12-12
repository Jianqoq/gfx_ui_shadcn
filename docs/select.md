# Select

All ten pinned Base exports now have native parts: Root, Trigger, Value, Content, Group, Label,
Item, Separator and both scroll arrows. The default recipes and standard Windows desktop paths
passed the acceptance matrix below.

## Ownership and state

`SelectState<T>` keeps actual typed single/multiple values, independent display/submission
formatting and caller-supplied equality. Controlled values/open state remain application-owned.
Cancelable proposals preserve explicit publications, including equal-value writes, and reject
results from retired or replaced configurations. Callbacks run outside state/collection borrows.
A canceled/controlled single item proposal still requests close; multiple selection retains the
popup. Closed-trigger typeahead changes a single value without opening.

The root owns weak window-local registrations and a lazy `SelectContent<T, W>` factory. Its
`set_content` callback receives the real content, whose `body_mut()` exposes caller-owned content.
Trigger focus can mount an inert collection for closed typeahead. Open, hover, theme, viewport and
selection changes retain that tree. Membership follows actual native tree order, and a retired
registration cannot erase its replacement. Window teardown releases callbacks and typed values;
a retained scroll context becomes inert even when teardown only drops native event hooks.

Stable root preparation reuses collection/display readings until state, membership or structure
changes. The geometry pass refreshes this cached collection after queued descendants commit, so
initial selected text never uses a stale member map. It does not rebuild the list or reshape its
labels on every animation frame. Initial highlight waits for the first committed content layout,
including lazy items and inherited visibility. Later intentional highlight clearing is preserved.

### Open-change completion

The existing Motion progress drives completion for each committed open-state revision of the
mounted Popup. Previously the lifecycle compared the completed boolean with the last reported
boolean, so reopening during an unfinished exit dropped a valid second opening completion.
Changing the positioning properties of the same mounted Popup preserves its reported revision.
An interrupted phase never reports the endpoint it did not reach.

`node reference/check-select-completion.mjs` records initially open, reversed entry and reversed
exit cases in both recipes. The browser runner lengthens CSS durations to hold each interrupted
phase and finishes its running animations for settled checkpoints. The native Release regression
replays the recorded state publications, including a repeated open value and a live offset
reconfiguration. The 50 real Windows focus scenarios also pass with the revised completion handling.

### Consumer-managed exit

Use `SelectState::with_manual_unmount()` with `SelectContext::unmount()` to control when
the closed Popup is released. Motion runs the exit and restores its underlying paint once
the keyframes finish. The retained Popup preserves the existing focus owner and its layout
until release. Pointer targeting and the modal document scroll lock end at logical close.

Reopening a retained Popup preserves its identity. Explicit release reports a close completion,
clears the active option, and resolves final focus. For a factory-backed Select, release
removes a Popup whose collection was still cold. If the trigger or value previously warmed the
collection, release hides the Popup and its semantics while retaining the option registrations.
When final focus returns to a cold trigger, the old Popup retires before a fresh hidden collection
is mounted. Trigger focus can arrive during the queued retirement, so the slot reconciles pending
mount demand once the clear commits. Whole-Popup retirement preserves the chosen value independently
of item-removal reconciliation.

The close callback can call `unmount()` before it publishes the closed state. The release then
applies to the close committed by that callback dispatch, including a caller-owned open state
updated synchronously. Previously, the release only saw the still-open Popup and the accepted close
incorrectly held it. An explicit release still emits its completion immediately. If the callback
vetoes closing or leaves a controlled Select open, a later close retains its own exit.
Cold retirement reserves a frame after focus resolution so the owning slot can commit removal even
when the close policy leaves focus outside the Popup or clears it.

`node reference/check-select-manual-unmount.mjs` records the cold, prewarmed and return-focus
cases for Nova and Vega, including accepted, vetoed and delayed closes after a callback releases
the Popup. The Release regression seeks the real Motion binding to 40ms to exercise early release
and compares completion order, Popup identity, retained paint and value. Windows DX12 matched focus,
mounted identity, visibility and completion at all 98 checkpoints across 16 windows. The new callback
cases include synchronous controlled publication and native uncontrolled closing.
The `selects` example replays them with `SHADCN_CAPTURE=1` and `SHADCN_SELECT_MANUAL_UNMOUNT` set
to a case name. The separate default-exit replay passed all 50 Windows focus scenarios.

## Navigation, geometry and presentation

Arrow navigation includes disabled items, matching the pinned source's empty disabled-indices
array. Selection and pointer activation reject disabled items; typeahead skips them. The 750ms
session, repeated-character cycling, double-letter exceptions, empty-label handling and UTF-16
key-length guard follow the pinned hook. Ctrl/Alt/Meta shortcuts do not typeahead. Space continues
an active session. Closed Home/End are inert; opening ArrowUp enters the last item when no value
is selected. An explicit formatter takes precedence over a declared item label. The trigger uses
the raw value when neither supplies a label. An empty serialized single value uses the placeholder
unless a declared null label overrides its text.

Live display and visibility changes preserve the item's registration, selected value and
typeahead label. Arrow and Home/End navigation skip hidden options. Open typeahead can still
highlight a hidden match while focus stays on the previous visible option. The next arrow starts
from the highlighted slot. When the focused option is hidden, focus returns to the popup or to
its visible active option. With focus on the popup itself, arrows start at the corresponding
visible edge and an unchanged active slot leaves focus in place.

Previously arrow navigation traversed every registration and used the physical focus owner as
its cursor. The popup itself had no list key handler, and focus recovery only considered removed
nodes. Eligibility now uses committed layout and inherited visibility while selection and
typeahead keep the same registrations. No-layout items contribute no reveal target.

`node reference/check-select-hidden-items.mjs` records the Nova and Vega browser cases.
In the Release DX12 `selects` example, set `SHADCN_CAPTURE=1` and
`SHADCN_SELECT_HIDDEN_ITEMS` to a case from `tests/fixtures/select-hidden-items-browser.json`.
The native scenario replays the visibility changes on mounted options and compares focus,
selection and open state. The Windows DX12 run matched all 104 steps across 16 windows. Model
tests cover the active slot and first entry without a selection. The existing focus and collection
removal comparisons passed all 50 and 40 cases respectively.

Initial trigger alignment uses the selected label's rendered bounds when it has a layout box.
A connected label under `display:none` has a zero viewport rectangle, expressed relative
to the popup's unpositioned layout origin. Previously native alignment treated the boxless
label as absent and defaulted to the trigger edge. Native `visible(false)` and
`Display::None` both remove the layout box. When a selected option or its group inherits
`PaintVisibility::Hidden`, the label still participates in popup alignment. The option's
committed scene visibility is used for focus and arrow navigation, and hiding it keeps
the selected value and label.

Run `node reference/capture-select-positioning.mjs --hidden` to capture the two styles.
The browser's viewport-root host matches the native window layout root. The separate
offset-owner and default-document cases exercise the shared geometry with their measured
static origins. In the document case the browser discards a negative initial CSS height,
so Base uses the naturally sized scroller when choosing its alignment edge.
`SHADCN_SELECT_HIDDEN_PLACEMENT` in the Release DX12 `selects` example compares window-root
popup bounds and initial focus against this fixture. Set `SHADCN_SELECT_NATIVE_VISIBILITY=1`
to exercise the native visibility property with the same layout-removal cases.
All 20 Windows DX12 comparisons matched popup bounds and initial focus, including
four cases that hide paint while preserving layout. The owner and document portal
cases use the geometry test because the native popup opens in the window layout root.

The trigger opens on primary mousedown with actual press modifiers. Enter opens on keydown.
For native-button triggers and options, Chromium dispatches the Enter click with no modifiers
or with Shift. Control, Alt and Meta keep their shortcut semantics. Custom triggers and default
option elements follow Base UI's explicit key handler, which activates on those chords too.
Previously both native and custom surfaces activated directly on every Enter press because they
shared an unconditional raw handler. Both now apply the source button's keyboard policy before
toggling the popup or committing a value.

Run `node reference/check-select-enter-modifiers.mjs` for the pinned Chromium comparison and the
Release DX12 `select_trigger_availability` and `select_item_content` examples to check native
activation. The cases check Enter down and up, popup state, focus on ignored shortcuts, and
whether an option changes the value and reports one selection.
The Chromium comparison passed 128 cases. Windows DX12 passed 192 cases across 24 windows,
including normal and trigger-aligned option lists.

The old raw Space handler also opened on keydown, bypassing the native release transaction.
A native Trigger now lets gfx_ui own the Space press and release, including capture on a repeated
down if the previous press was canceled. Typeahead can consume a Space down without undoing an
earlier accepted press. Native pressed paint follows accepted keydowns and clears on release,
blur, or window input cancellation. A custom Trigger follows Base's keyup click even after focus transfer or a typing Space.
The Chromium and actual-window tests cover both render choices, held and repeated keys, typing,
read-only state, and disable/re-enable transitions. The source capture records 112 key sequences
across Nova/Vega and light/dark. Run the Release DX12 `select_trigger_availability` example for
each theme with `SHADCN_SELECT_NATIVE=0` and `SHADCN_SELECT_NATIVE=1`. Native runs also check
that window input cancellation clears pressed paint and prevents a late release from opening.

Trigger and Value publish measured native world geometry; Value
measurement does not depend on dispatched position events, so native/offscreen layout agrees.
Groups label their actual native group. Trigger semantics expose the value and distinguish
disabled from read-only. The retained closed popup is excluded from pointer/focus/AX participation.

For application chrome, `SelectTrigger::surface_mut` and `chevron_mut` expose the visible parts
after configuration. The stock Nova and Vega layout still applies when callers leave those
parts alone. Surface padding and decorative glyph sizing can be customized independently of the
native trigger's measured anchor, input handling and semantics.

Content implements selected-item text alignment, viewport collision fallback, independent CSS
available-height and positioner extents, clipped fractional scrolling and source scroll growth.
Wheel input consumes only actual movement. Arrows advance through real, potentially nonuniform
rows on the source's 40ms hover cadence; they are pointer-only overlays. Geometry uses official
Taffy, with no component-local text offsets or Taffy fork.

The shared positioning algorithm applies Base's `DROPDOWN_COLLISION_AVOIDANCE` policy to Select.
Dropdowns stay on their requested axis and scroll. The original implementation allowed a
perpendicular fallback, and the native/browser viewport matrix failed with 620px versus 319px.

Native focus/dismiss scopes track logical open state independently of retained paint. Keyboard
selection, Escape, focus restoration, controlled values, cancellation and retained identity are
exercised in real windows. Full focus/Tab/pointer and normal-motion lifecycle parity are still
required; the existence of these boundaries is not evidence that every source edge is complete.

## Anchored sizing at viewport edges and scaled displays

The pinned Positioner publishes available height from its accepted collision box, including the
preferred-side padding bias. Select uses that result for the Popup's height cap and scroll range.
The previous independent five-pixel subtraction admitted an extra pixel on the side reached by
a flip. When the cap reduces natural height, positioning restarts with the current pass's flip
history, like Floating UI's size middleware. A new layout pass evaluates the current anchor again.

The popup width uses the distance between the trigger's two snapped physical edges, with the
recipe's 144 logical pixel minimum. The visual placement continues to use the unsnapped trigger
rectangle. The rule handles both a fractional width and a fractional position at display scales
such as 125% and 150%.

`node reference/capture-select-anchor-geometry.mjs` captures the official Nova and Vega recipes.
The comparison includes all four opposite-side flips, fractional trigger edges, and the minimum
width across 100%, 125%, 150%, and 200% backing scales. The Release integration test drives the
retained Rust widgets at 100%. Set `SHADCN_CAPTURE=1` and `SHADCN_SELECT_ANCHOR_GEOMETRY=1`
when running the `selects` example to check the whole matrix through the native capture surface.

### Calculated offsets

Inside the Select content factory, publish callbacks to `content.position_offsets()` using the
same `PositionOffsets` type as Popover and Combobox.

```rust
use gfx_ui_shadcn::select::PositionOffsets;

let offsets = content.position_offsets();
offsets.set(
    PositionOffsets::default()
        .with_side(|candidate| candidate.anchor.height / 2.0)
        .with_align(|candidate| candidate.positioner.width / 10.0),
);
```

A callback overrides its own numeric offset in `SelectContentProps::position`. It receives the
candidate side and alignment and the unanimated dimensions in logical pixels. A size reset can
change the input height, so the popup resolves again with the same flip history until its height
settles. Use pure callbacks with finite output. Invalid output or sizing that fails to settle
reports a geometry error before replacing the last accepted placement.

Publish new callbacks to recalculate an open popup in place. Publishing an empty value restores
both numeric offsets. A closed retained popup keeps its last exit placement, and repeated frames
with the same geometry and offset revision reuse their accepted result. The browser comparison
covers callbacks on vertical and horizontal flips, including a case whose callback changes its
offset after the first height cap and a case with fractional trigger edges at 125% scale.

### Document scroll lock

Base locks document scrolling during a modal open or active selected-item alignment.
A nonmodal popup that falls back to ordinary anchoring leaves the document scrollable.
Select registers its lock with the renderer for the mounted content owner and releases it
when logical open ends. Portaled wheel input skips the trigger's logical parents. The
window root applies the document lock when a wheel reaches it.

The popup used to pass the unused part of a wheel step to the page. With 40px above the
current option, a 120px step toward the start also moved the underlying page from 48px
to 0. The browser kept the page at 48px until the next step. The popup now consumes both
axes of a wheel event if the list moves, even when that movement reaches a limit. A wheel
already at the limit can reach the document. A vertical-only Shift wheel is horizontal
and bypasses the vertical list. A diagonal wheel retains its vertical component. Pixel
scroll requests continue to report the precise distance consumed.

Touch bypasses selected-item alignment. For a touch-opened modal popup, Base samples the
Positioner's layout width when it becomes active. A total horizontal gutter of 20 logical
pixels or less locks document scrolling. The sample precedes the later anchor-width update
in the stock recipe, and resizing does not resample it during the same enabled opening.
An authored minimum width can therefore change the initial sample. The retained native popup
restores its unpositioned sizing when its exit finishes so the next opening takes a fresh sample.

`node reference/check-select-scroll-lock.mjs` captures Nova and Vega cases for modal, nonmodal,
selected-item alignment and fallback, release on close, and the touch width and resize rules.
The browser and Release DX12 `select_scroll_lock` example share the
[six wheel steps](../tests/fixtures/select-wheel.json). Each step checks the list offset,
popup height and both document axes. The native scene also checks that no event reached
the trigger's logical parent. Set `SHADCN_SELECT_SCROLL_LOCK` to `normal-nonmodal`,
`aligned-nonmodal`, `fallback-nonmodal` or `normal-modal`. Run each for both
`SHADCN_STYLE=nova|vega` and `SHADCN_MODE=light|dark`. All 96 steps in 16 Windows
DX12 windows matched Chromium. Before this fix, the Shift step moved the list by 40px
instead of scrolling an unlocked document horizontally. The old browser test started at
the limit while the native test started one wheel step away, hiding the page jump.

## Inline layout direction

`LayoutDirectionProvider` supplies the trigger's authored inline direction. The trigger binds
that direction to its flex row, so its chevron moves to the inline-end side while retaining the
source's physical left and right padding. The former row used Taffy's default LTR direction even
inside an authored RTL scope.

The popup starts a separate physical scope. Set `SelectContentProps::layout_direction` to a
`StateCell<LayoutDirection>` for the direction authored on the popup surface. It drives the
actual popup and option rows, paragraph direction, and the ordinary positioner's inline alignment.
Without a declaration, the popup uses the existing default layout and text inheritance. The
checkmark retains the source's physical right inset of 8px in Nova and Vega.

Base `DirectionProvider` continues to supply the logical side names and the edge used for
selected-item alignment. For example, a 144px popup below a 120px trigger with `Align::End`
shifts 24px left under LTR popup CSS. Under RTL popup CSS the left edges align. Changing only
Base UI direction leaves those coordinates in place.

Windows DX12 matches the 16 Chromium direction profiles across Nova and Vega. Each profile
checks the chevron position, popup geometry and keyboard selection. Run
`node reference/check-select-direction.mjs --screenshots` to check the browser reference and
capture the open popups. Run the Release DX12 `selects` example with `SHADCN_CAPTURE=1`,
`SHADCN_STYLE` set to `nova` or `vega`, and `SHADCN_SELECT_DIRECTION` set to a profile index from
0 to 7 for that style. The headless regression also changes the two CSS directions and the Base UI
direction while keeping the popup mounted.
[Browser direction profiles](../tests/fixtures/select-direction-browser.json)

Selected-item alignment samples the selected label and trigger value after their initial layout.
When that geometry is pending on the first pass, the native Positioner prepares a provisional
anchored layout while the popup remains hidden from paint, focus and hit testing. This prevents
the first measured opening from permanently using the trigger edge when the selected label has
already mounted by the next pass. An absent label after that pass uses the source fallback.

Changing Base UI direction while the selected alignment is active runs it again with the prior
Positioner height and the currently scrolled item geometry. The popup, option focus and selected
value retain their identity. A 30-row Nova list with the middle option selected moves its scroll
offset from 368px to 0px and back as direction changes. A popup that fell back to ordinary
anchoring near a viewport edge follows the normal Positioner path for the rest of that opening.
The `aligned-0` through `aligned-3` profiles match all 24 Chromium checkpoints in Windows DX12
through `SHADCN_SELECT_DIRECTION`, for Nova and Vega. The layout regression checks the same
popup rectangles and scroll offsets. Windows also checks popup identity and keyboard focus.
[Live selected-alignment profiles](../tests/fixtures/select-aligned-direction-browser.json)

## Pointer ownership and selection

A window-owned move observer runs during an active mouse sequence and uses the frontmost native
hit and logical ancestry. Movement contributes only while the left button is held alone. Direct
item hits use the collection map without allocating or rebuilding labels. The final release
ends observation before committing a drag selection. Reconfiguration, disabled/read-only changes,
close, owner removal and native input cancellation retire the sequence.

Opening starts the pinned 400ms accidental-release guard. Real signed vertical movement over
items latches unselected release at 8px; reversing direction does not un-latch it, and that latch
does not unlock the selected item early. Regular item-origin clicks remain immediate. Disabled
items are pointer-inert. Release-time modifiers belong to the resulting proposal. Capture loss
cancels the gesture without selecting an item.

The renderer tracks capture separately for each physical mouse button. Base receives one
pointerdown for the sequence and Chromium resolves a click from the latest mousedown target,
discarding that target on each mouseup. Select now follows those transitions through the
window observer. A primary click requires the same live option at the first pointerdown,
the latest mousedown and the release. When the physical left press started on that option,
selection runs through the native click route. The observer retires the candidate once, even
when a child stops the click and the popup stays open. The physical model still covers the
mouse chord where Chromium's latest mousedown rearms the original option but the renderer's
left button is captured by a different row. A
different option can use the normal drag-release rules on any button's release. Drag tracking can
continue while another button stays down. The trigger's separate one-shot release listener arms
on the next frame and consumes the first eligible release after arming. When that release lands
outside the trigger and popup, it sends `CancelOpen`, retaining the source's inclusive 2px trigger
allowance. Touch and keyboard activation keep their existing routes.

The shared [mouse chord fixture](../tests/fixtures/select-pointer-chords.json) checks each
intermediate open state and value. It includes the two-pixel drag beside the trigger boundary.
Chromium and the Windows DX12 scene replay match all 194 checkpoints across 42 Nova and Vega
windows. Run `node reference/check-select-pointer-chords.mjs` for Chromium. For a Windows scene
replay, run the Release DX12 `selects` example with `SHADCN_CAPTURE=1`, `SHADCN_STYLE` set to
`nova` or `vega`, and `SHADCN_SELECT_POINTER_CHORD` set to an ID from the fixture. The example
routes each mouse transition through the window input handler and checks the published Select
state after every action. The separate `tools/check_native_select_pointer_chords.ps1` runner
requires foreground access and permission to inject input through Windows.

All 30 original single-button cases pass. Run `tools/check_native_select_single_pointer.ps1
-Executable <selects.exe>` to replay them. The runner isolates the single-button scenario and
checks a completion line for each case. Inherited scenario variables could otherwise cause the
same executable to replay a different case successfully. The runner parks and restores the
desktop cursor because automation moves the scene pointer separately. A real Windows move into
the newly opened popup can otherwise inflate the measured movement in the synthetic two-pixel drag.

The actual window regression first failed because opening a modal invalidated even its explicitly
permitted trigger's held press. On the first move, core canceled the press before the collection
could observe motion. Core `aaf9718d` preserves only a live cutout press from the immediately
preceding domain. Older invalidated presses cannot revive; restrictive modal ancestors and disabled
anchors still cancel. This fixes pointer ownership rather than forwarding synthetic item events.
Core `c953f2eb` supplies release modifiers and distinguishes capture cancellation from outside up.

## Focus and search sessions

Search sessions follow the pinned hook's open/selected-index effects. Opening clears a closed
trigger's search before either a new character or Space is interpreted. Closed single-value
commits retain the session for prefix matching and repeated-letter cycling. Actual blur outside
the trigger/popup resets it even while closed; internal focus moves preserve it. Collection
preparation reuses its existing nodes to synchronize these effects, with no polling timer.
Keyboard navigation, typing and focus policy now live in separate model modules.

Only the open active item is a sequential Tab stop, including the source's disabled-item keyboard
navigation. Tab exits forward; reverse Tab first returns to the trigger. The official reverse
Portal guard proposes `FocusOut`, then the aligned trigger proposes `None`; those remain separately
cancelable and controlled state stays external. Retirement during the first callback suppresses
the second proposal and subsequent mounting. Core `5f93b6ee` preserves immutable `Focused::origin`,
so reverse traversal is distinguishable from a scripted visible-focus request. No global focus
dispatch ordering or inference from the focus ring is needed.

Ordinary programmatic focus outside the official Portal ends typeahead without forcing close.
Returning to the trigger closes selected-item alignment, while normal positioning remains open.
A closed retained popup withdraws active alignment before a fresh pointer press; retained exit
geometry alone cannot turn that press's focus into an immediate close.

Resize dismissal follows the popup's last committed placement. A short viewport can fall back
to ordinary anchoring even with `align_item_with_trigger` enabled. The old resize handler used
the authored setting and closed that popup before it could remeasure. The handler now checks
the ready popup's effective side. Ordinary anchoring keeps its focus and can reposition on
resize. Reopening recomputes the placement and restores resize dismissal if the item aligns.

Use `popup.set_final_focus(SelectFinalFocus::Target(control.id()))` inside the native content
factory to return to an authored focusable control. `Auto` follows the default trigger or previous
focus policy. `Preserve` leaves focus where traversal or popup retirement placed it.
`Resolve` selects a target after exit with an optional native pointer device or keyboard
interaction. Dismissals and trigger toggles publish that interaction. Direct item presses
and application-owned changes leave the floating interaction record untouched. A forward
Tab still runs the resolver and keeps the destination chosen by traversal.
The resolver is checked against the Root generation and committed open state before applying
focus, so reopening or reconfiguring the Root during a callback retires the old request.

The official item recipe uses actual `:focus` for paint, independently of its active navigation
index. Native items now keep that real focus reading, including reconfiguration and retirement.
The pixel regression first failed with white in the browser and accent gray in the native active
but unfocused row. It now matches without discarding the keyboard cursor or reshaping the list.

The focus reference uses the generated official component's default Portal, with a body theme.
An extra nested reference Portal changed Tab order and is therefore not used for these scenarios.
Its controlled clock advances distinct render turns: a single large clock batch left post-render
focus work pending. Real-clock checks at 100ms and 500ms independently confirmed the stable pointer
focus result. Earlier closed/palette reference cases retain their themed host.

## Evidence and root causes

- `src/select/state.rs`, `model/tests.rs`, `model/tests/focus.rs`, `model/navigation.rs`,
  `model/typing.rs`, `position.rs`, `scroll.rs` and
  `tests/select.rs` cover typed equality, ownership, cancellation, lazy collection timing,
  navigation, matching, retirement, stable-frame reuse, semantic values, groups and source spacing.
- `reference/capture-select-pointer.mjs` records 30 real official mouse outcomes with a paused
  browser clock and actual frontmost DOM hits. The native acceptance program replays all 30 in
  real windows, comparing value/open state and the complete callback sequence/reasons. Two more
  native cancellation scenarios assert no commit after capture cleanup. The aggregate is
  [native pointer interactions](screenshots/native-select-pointer-interactions.json).
- `reference/capture-select-focus.mjs` captures 50 complete default-Portal sequences across
  both styles, including disabled-item navigation, Enter/Space rejection, and resize with
  selected-item alignment, ordinary anchoring and collision fallback. The authored focus
  cases cover fixed and preserved targets, resolver input, and Tab departure. The native program
  compares each checkpoint's open state, value, focus owner and callback reasons, including
  resolver calls for the authored cases.
  The aggregate for the original 28 scenarios is
  [native focus interactions](screenshots/native-select-focus-interactions.json).
  `tools/check_select_focus_captures.py` compares 12 actual raster samples for focused versus
  active-but-unfocused options across both styles. Semantic fixtures cover independent vetoes,
  controlled open state, modality-only focus, retained alignment and callback retirement.
- `reference/selects.tsx` renders the immutable generated official Select with Base UI 1.6.0.
  Its real Portal is nested inside a zero-footprint themed portal host. This fixes the reference
  harness's former missing popup color variables without changing the component implementation
  or adding an extra flow gap. Captures assert that popup background is not transparent.
- `capture-select-positioning.mjs` records 18 actual browser placement cases across both styles:
  selected/empty values, top/bottom fallback, left/right collision and long first/middle/last
  selections. Both pure geometry and actual native part layouts match these readings.
- The 144 closed Case/Trigger/Value boxes match within 0.02px. Twelve actual global-radius
  readings verify multiplicative radius families and the Nova small-trigger cap. Closed paint
  verification covers 16 ring/shadow samples.
- Ten actual native input scenarios completed across both styles/themes, controlled/canceled
  values, multiple selection, read-only/canceled opening and a long list. Keyboard selection,
  Escape, return focus and retained content identity are asserted by the acceptance program.
- `tools/check_select_popup_captures.py` checks 52 common native/browser popup boxes and 20
  actual background/selection/separator/ring samples across both styles/themes. Full glyph
  raster, all animation samples and exhaustive interaction parity remain unverified.

`reference/capture-select-motion.mjs` pauses the actual official CSS animations at 0/25/50/75%
for both styles and both phases. All 16 sampled opacity/geometry frames match the native paint
projection. The source uses 100ms CSS `ease`, not the color transition's cubic-bezier(.4,0,.2,1).
Only entry has the side-dependent 8px slide; exit fades/zooms about its retained transform origin.
The real retained-widget close-start regression first failed with an identity matrix instead of
its accepted (100,236) placement. Close now retires input/AX while continuing to project exit paint.
The generic transition helper accepts an explicit easing; existing controls retain their original
curve. Interrupted/overlapping animation and full native intermediate-raster review are still gates.

Several regressions failed before their fixes: closed Home/End opening, delayed items losing
initial highlight, hook-drop teardown leaving retained scrolling live, repeated dimension binding
preventing quiescence, and measurement using a stale collection before the new native items were
indexed. These fix controller/layout ownership causes rather than compensating fixture coordinates.

The first native trigger text was 3px too low (5px for the small size). gfx_ui's unqualified
`align_center()` supplied `SAFE_CENTER`; insufficient cross-axis room then fell back to start.
Independent core regressions reproduced that behavior. Core now preserves the unqualified CSS
policy without changing official Taffy. Core commits: `0eabafe9` (press modifiers), `268f1e8f`
(alignment mapping). Root/value geometry and native popup tests cover the resulting alignment.

Closed captures: [Nova native](screenshots/native-selects-nova.png),
[Nova browser](screenshots/browser-selects-nova.png),
[Vega native](screenshots/native-selects-vega.png),
[Vega browser](screenshots/browser-selects-vega.png).
Popup examples: [Nova light native](screenshots/native-select-popup-nova-light-selected.png),
[Nova light browser](screenshots/browser-select-popup-nova-light-selected.png),
[Vega dark native](screenshots/native-select-popup-vega-dark-selected.png),
[Vega dark browser](screenshots/browser-select-popup-vega-dark-selected.png).

The normal-positioning GroupLabel raster comparison first failed with native glyphs 6px left
and 4px above the official Nova label, even though the outer boxes matched. gfx_ui commit
`d3893d86` fixes Text's border/content coordinate mismatch: resolved Taffy padding and layout
borders define one content box for shaping, glyphs, underlines, clipping and selection. Text
records content-local paint and fits the resolved content origin, so fractional insets agree
with independently positioned text without component offsets or Taffy changes. The core's
regressions cover origin/extent changes plus 48 GPU comparisons across DPI, pixel alignment,
immediate/retained recording, inset changes, clipping, underlines and selected text.

The refreshed focus captures compare four actual GroupLabel glyph bounds (two styles, focused
and active-but-unfocused states), in addition to the 12 option paint samples. Browser captures
finish the official popup's CSS paint animations before reading boxes/pixels: the paused JS clock
does not own compositor animation time. Semantic focus checkpoints still exercise the untouched
official component. This proves the GroupLabel inset correction, not complete Select raster or
animation fidelity.

## Long-list scroll and keyboard reveal

`reference/capture-select-scroll.mjs` records eight real official sequences: Nova/Vega, normal/
selected-item alignment and first/middle selection. Its paused clock checks no initial arrow step
at 39ms, the first step at 40ms, eight steps in each direction, cancellation on leave, real wheel
boundaries, completed close/reopen and End/Home. The native acceptance replays those operations
in real windows. All eight completed sequences match 72 geometry readings. Native hover samples
must belong to the actual source trajectory; the 64 individual source arrow targets also have a
focused calculation regression. Native wall-clock sampling is not a proof of exact timer latency.

The pinned normal recipe scrolls Popup while its List retains natural height, so stock normal
positioning has no List scroll arrows. Selected-item alignment scrolls List and exposes the arrows.
A 1px tolerance controls their edge visibility without rounding the actual fractional offset.
Arrow targets use the native arrow's resolved height, including caller overrides, rather than a
hard-coded recipe size. The final captures compare 16 arrow presence/glyph bounds and eight popup/
option paint samples. Evidence: [completed native sequences](screenshots/native-select-scroll-interactions.json).

`Select::set_content_with_arrows` accepts a native root type for each overlay.
`SelectContent::scroll_up_mut` and `scroll_down_mut` expose the retained parts inside the
factory. Use `render_root` to apply caller data attributes, size and content after the
recipe. The default `Rect` uses the shadcn chevron. A custom root supplies its own
children. The published state provides direction, visibility and the Positioner's
effective side, including live placement flips.

The physical overlay root owns painting, pointer handlers and height measurement.
`keep_mounted` retains that root and its source metadata after `data-visible` clears.
Its mouse movement still clears the active option at the List edge without moving
keyboard focus. A normally anchored popup can overflow while its naturally sized
List stays at its edge. The retained arrow never scrolls the enclosing Popup.

`set_events` installs authored handlers before the component's move and leave
behavior. Calling `prevent_component_action()` on a move leaves the current
highlight and timer intact. The same call on leave preserves an already armed
timer. Raw callbacks registered on the authored root keep their existing bindings.
The previous implementation gated movement on `data-visible` and wired default
callbacks independently, so retained arrows could not clear highlight and authors
could not veto a default action. The current arrow owns one callback for its
lifetime. A default leave, reaching the List edge, rebind, popup close or teardown
ends its repeat.

`node reference/capture-select-authored-scroll-arrow.mjs` records retained presence,
source state and both hover trajectories for 28 px and 42 px custom overlays. Run the
DX12 `select_authored_scroll_arrow` example with `SHADCN_CAPTURE=1` to compare native
hover, leave, authored veto, highlight, keyboard focus and accessible exclusion
against these captures.

The first native hover regression failed because Hovered was delivered before MouseMove: storing
its position made the first real move appear unchanged and never armed the timer. Core `5040b6e1`
retains immutable logical movement across hover entry, capture and bubbling; layout-only hover
refreshes do not consume it. Select starts one 40ms timer on actual mouse motion
and cancels on default leave, popup close or retirement.

Keyboard navigation and typeahead own one pending reveal by item identity. Native focus does not
implicitly scroll an item as the browser does, and a navigation key can target an already focused
item after arrow hover cleared the navigation index. The controller therefore publishes reveal
independently of focus-change delivery. Pointer hover and modality-only focus notifications do not
pull the viewport back. Close/reconfiguration clear pending requests; stale active targets cannot
consume them. The source's force-mounted closed collection can retain normal-positioning scroll;
reopening exposes selection with nearest-edge scrolling rather than always resetting to zero.

Two actual native failures exposed separate coordinate/lifecycle causes. Entry zoom at 0.95 had
scaled cached world-space item heights, producing an End offset of 1351.6 instead of the official
1437. Rows now retain stable item IDs and intrinsic official Taffy layout offsets/heights, unaffected
by paint transforms. After Home, the logical offset changed but descendant semantic/hit bounds
still used the old scroll transform. Content now finalizes geometry when either popup placement
or the descendant scroll matrix changes. This reuses retained item/glyph content and does not
reshape labels or compensate for Taffy. Dynamic row composition has the separate evidence below;
this does not establish every remaining composition or input-modality gate.

## Live option changes

The long-list row cache no longer treats total content height as a row revision. Two real retained-
widget regressions first failed when heights were redistributed without changing their sum, and
when an existing item moved to the end while retaining its ID. Descendant preparation now latches
Taffy's existing dirty bit before layout clears it. Once layout is valid, that bit, a changed body
width or fresh placement refreshes intrinsic row geometry. Ordinary paint/scroll transforms retain
the rows. The check is constant time on stable frames and needs no Taffy change or layout-tree scan.

The pinned Item publishes its numeric registration index when its place changes; list navigation
then forces the selected item back into view even if its typed value/native identity is unchanged.
The native collection now synchronizes this index at structural preparation and queues owned focus/
reveal work until the popup is ready. Close/configuration replacement clear queued focus. An
unrelated reorder that leaves the selected index unchanged, or any closed-list reorder, does not
steal focus. The numeric registration survives callback reconfiguration and synchronizes closed
value changes before a fresh opening; otherwise an unrelated later reorder falsely looks like a
selection-index change and steals navigation. This lifecycle edge has its own regression. The old
implementation left navigation cleared and retained a scroll offset of 28
where the real official reordered list scrolled to 2181.

Member-count changes have a separate source rule: Positioner clears both inline heights while
retaining its original anchored edge. List becomes natural-height and Popup owns scrolling, so
List arrows disappear and its scroll-growth handler no longer applies. This does not realign text
on every content-height change. The real source first retained 271px at y=79 while the native
recomputed selected-text alignment and collapsed to 99px at y=10. Native auto-height now follows
the source's map-size lifecycle, preserving the anchored edge and growth state. A retained-widget
regression independently checks this height/edge behavior and absence of List arrows.

`reference/capture-select-dynamic.mjs` mutates application-owned React data around the untouched
generated official Select. `examples/selects/dynamic.rs` performs the same height redistribution,
stable reorder, equal-size replacement, nonselected removal and append on the existing native
popup. The four Nova/Vega × normal/aligned sequences cover 24 phases, End/typeahead/Home focus,
and hover-arrow trajectories wherever the official source still exposes an arrow.
`tools/check_select_dynamic_captures.py` verifies 104 state readings and 1,444 row identities/
intrinsic geometries, plus eight final arrow-absence and four focus-paint samples. Full reports:
[native dynamic interactions](screenshots/native-select-dynamic-interactions.json).

The long-list sequences above preserve the selected value. Removal/fallback and truly empty
collections have the independent acceptance matrix below; hidden/rich content and every pointer/
animation interruption remain separate gates.

## Value removal, empty lists and independent focus

Positioner's registered-map size lifecycle now drives a distinct maintenance proposal. Once a
previously populated registry changes size, a missing single value proposes the mounted Root's
original value when still registered, otherwise null. Multiple values retain their original order
while missing entries are filtered. Initial population, empty-to-populated registration and equal-
size replacement do not run this maintenance. The Root owns its initial typed snapshot until
retirement; callback reconfiguration cannot redefine the fallback. Custom equality compares real
values, and fallback retains the original object, not the matching option's presentation object.

Maintenance uses reason `None` and remains cancelable/controlled even on disabled or read-only
Roots. Advancing the observed count before callbacks prevents stable frames from repeating a
rejected proposal. Explicit callback publications and Root retirement supersede default commits.
A null/empty maintenance proposal clears selected registration even when canceled or controlled,
matching Positioner. User activation has a separate availability guard: an unavailable forced-open
Root must reject the entire activation, including its normal single-select close. Item's own
`disabled` state remains independent of Root availability, as in the official Item.

The root cause of the navigation discrepancy was representing numeric `activeIndex` only by a
stable native element ID. The pinned source can retain focus on A while an unchanged active slot
now makes C the Tab stop after reordering. Numeric selected/active slots now coexist with actual
native focus. Structural changes remap Tab stops without synthetic focus; a changed selected slot
requests focus/reveal only when the numeric active slot changes. Out-of-bounds active slots survive
an empty collection and can map to a new item on refill without moving actual Popup focus.
Selection metadata synchronizes on closed value/open changes, not on every closed preparation;
registration effects run for changed indices or registration lifetimes. Weak registration identity
also catches reconfiguring a retained Item at the same element ID and numeric slot. Changing
comparison or single/multiple mode invalidates registration effects; callback-only Root
reconfiguration preserves them. Retirement withdraws Popup focus paint as well as input. Collection
stabilization retains structural invalidation across callback-driven value updates.

Zero-height content is a completed empty popup, not unfinished measurement. Finishing its first
valid layout consumes one-shot initial navigation, while genuinely lazy same-frame children still
register before that boundary. Focus entry uses first-tabbable/root fallback, preserving the source
Popup policy for empty and unavailable collections. Removing a focused ordinary option restores
focus to the remaining roving Tab stop or Popup when none remains. Refill alone does not refocus.
Recovery preserves keyboard focus visibility. Popup's inherited ring/50 auto outline has one outer
and one inner painted pixel; an absolute overlay supplies the inner pixel without changing the
box or item layout. Ordinary item focus and pointer focus do not show this Popup outline.

The regressions first failed for missing-value fallback, retained numeric slots, zero-height
measurement, same-ID Item reconfiguration, forced-open unavailable activation, and the Popup
outline's actual raster. These changes fix their lifecycle/state/paint causes without changing Taffy.

`reference/capture-select-removals.mjs` drives untouched generated official parts, applies the
same application theme to their body Portal, and finishes both Trigger color transitions and
Popup animations before static readings. `examples/selects/removal.rs` drives real native parts
with the same user inputs and application-owned mutations. Native Tab readings come from public
part interaction handles; no component test hooks or renderer diagnostics were added. Native AX
reports an empty value for a painted placeholder, so that observable is normalized explicitly;
final placeholder/retained-label ink is checked independently from raster captures.

The 40 Nova/Vega × normal/aligned sequences cover 340 states, 408 option selected/disabled/Tab
states and 196 final focus-paint, outline and visible-label ink comparisons. Every phase compares
typed values, callback history, open state, actual focus, options and popup rectangles. Cases cover
single/multiple, controlled/canceled maintenance, disabled/read-only, truly empty and an unrelated
stable reorder. The native report is [preserved here](screenshots/native-select-removal-interactions.json),
with all 40 paired browser/native final captures in `docs/screenshots/*-select-removal-*.png`.
Run the browser capture, native `selects` example with `SHADCN_CAPTURE=1`,
`SHADCN_SELECT_REMOVAL=<case>`, `SHADCN_STYLE=nova|vega` and
`SHADCN_SELECT_ALIGN=true|false`, then `python tools/check_select_removal_captures.py`.

### Custom comparison and structured values

`SelectState::with_comparison` supplies the registered option first and the selected value second.
Previously the selection marker and multi-select toggle reversed those arguments while navigation
used the source order. A directional comparator could focus the matching option without marking it
selected, and activating it once more could append it alongside the stored value. Selecting or
clearing one option now preserves unrelated selections and their submission order.

On a change in the size of a previously populated registry, the multi-select maintenance check
also compares each retained value against the previous selection in the source argument order.
With a directional comparison this can emit one `None` callback with the same retained values.
The proposal still respects the existing controlled and cancelable transaction.

Run `node reference/capture-select-value-comparison.mjs` to regenerate the official Chromium
fixture. Run the Windows `select_value_comparison` example with `SHADCN_STYLE=nova|vega`,
`SHADCN_SELECT_MULTIPLE=0|1` and `SHADCN_SELECT_ALIGNED=0|1` to compare the native control.
All 56 states in the eight Chromium profiles matched native Windows DX12. The scenarios cover
selected flags, actual keyboard focus, custom text and ordered named form entries after controlled
updates, option removal and reordering, and keyboard activation or clearing the selection. Native
accessibility exposes an empty selection value when the Trigger paints its placeholder.

### Declared item labels

Use `SelectState::with_items` with a `State<Vec<SelectItemLabel<T>>>` to publish the labels that
Select Value can use before its list mounts. The array is an ordered label lookup and has no effect
on which rows are registered. Match labels using the typed value, independently of the selection
comparator. The first declaration for a value wins. A missing label falls back to the value and
an empty string is rendered as empty text. Keep the declarations in one ordered state even when
the popup renders the items in groups.

The old default used mounted option labels, which changed the Trigger's value text when lazy rows
registered. It now keeps the raw value in that case, matching Base UI with no `items` or explicit
formatter. Supply the label state to show the option's friendly text in the Trigger. An explicit
formatter still takes precedence for non-null values. Label updates work with the popup closed or
open and preserve keyboard focus, selected values, callback history and form submission order.

Run `node reference/capture-select-declared-items.mjs` to regenerate the official Chromium fixture.
The Windows `select_declared_items` example uses `SHADCN_STYLE=nova|vega`,
`SHADCN_SELECT_ALIGNED=0|1` and
`SHADCN_ITEMS_MODE=bare|flat|record|grouped|comparison|formatter|multiple|nullable`.
The record, flat-list and grouped source forms use the same ordered typed label state in Rust.
All 196 states across 32 native Windows DX12 scenarios match Chromium for text, actual focus,
selection, values, form entries and callbacks.

### Null-valued options

`SelectState::with_null_item` declares the typed value used by a null option and its optional
Root-level label. For example, a `Select<Option<String>>` can declare `with_null_item(None,
Some("No preference"))` and configure a regular `SelectItem` with the value `None`.
In single selection, the empty Root value `SelectSelection::Single(None)` matches that row.
Activating it also proposes `Single(None)`. Multiple selection stores the null value in its
ordered list and can select or remove it just like another row.

The previous selection model treated an empty single Root value as having no candidate to match.
That skipped the null row for the selected flag, entry focus, and selected-text alignment. A
declared null row now participates in each path, while the filled-value flag still follows the
serialized selection. Single null submits one empty string and fails the required constraint.
Multiple selection containing null submits an empty string in the corresponding position and
satisfies the required constraint. Null bypasses the custom equality, label and wire callbacks.

The Root-level null label is independent of whether the row is mounted. It can replace the
Value's fallback placeholder text while the Trigger and Value still publish the placeholder
attribute. A mounted row without a declared label leaves the ordinary placeholder in place in
single mode and contributes an empty label when selected in multiple mode.

Run `node reference/capture-select-null-value.mjs` to regenerate the official Chromium fixture.
Run the Windows `select_null_value` example with `SHADCN_STYLE=nova|vega`,
`SHADCN_SELECT_ALIGNED=0|1` and `SHADCN_NULL_MODE=declared|mounted|empty-wire|multiple|multiple-mounted`.
All 204 states across 20 native Windows DX12 scenarios matched selection, focus, presentation,
validation, ordered entries and callbacks. The scenarios include ordinary and aligned positioning,
controlled updates, reordering and option removal. A separate component regression checks both
source placeholder attributes as the declared label changes.

### Authored Value content

`SelectValue::configure_with` formats the typed `SelectValueState` into text. The formatter is
called for an empty selection too. It can supply different empty text while the Root, Trigger
and Value retain their normal placeholder metadata. `SelectValue::configure_optional` keeps
stock label resolution and permits omitting the placeholder entirely. With no placeholder, a
label can still be shown for a selection that serializes to the empty string.

`SelectValueWithRoot<W>` uses the application widget itself as the Value. In `configure_rendered`
the caller binds children or styles to the live selection and placeholder state through
`SelectValueContext`. The source slot and attributes and the popup's measured Value reference
belong to that same root. The optional semantic text is reflected in the owning native ComboBox.

Previously Value always used the library's Text widget, and popup alignment only consumed
that widget's measured bounds. The authored path uses the same committed geometry lease and
retains the caller's child tree when values change. Its reactive snapshot remains attached
through Root reconfiguration. Candidates rejected by their container cannot acquire the
committed Value's geometry or accessibility lease. A retained binding receives the empty
selection when its Root retires.

The authored-child pointer regression also exposed an ordinary Select entry discrepancy. A
pointer opening with no selected item now focuses the ordinary Popup itself. Selected-text
placement can still highlight the first row when hover highlighting is enabled. The entry
decision uses the actual placement after measurement, so an aligned request that falls back
to normal placement follows the normal focus behavior. Existing selected items and keyboard
opening retain their navigation policy.

Run `node reference/capture-select-authored-value.mjs` for the official Chromium fixture.
Run the Windows `select_authored_value` example with `SHADCN_STYLE=nova|vega`,
`SHADCN_SELECT_ALIGNED=0|1` and
`SHADCN_VALUE_MODE=static|text|rich|multiple|optional`. All 204 states in 20 Windows DX12
scenarios match Chromium for rendered text, selection, focus, form values and popup placement.
The authored-root checks compare its actual child offset, gap and glyph width. Both keyboard
selection and pointer input on authored children drive the same Trigger.

### Authored Trigger roots

Use `SelectTriggerWithRoot<R, T, W>` to receive a caller-authored native widget as
the Trigger. `R` implements `SelectTriggerSurface` by exposing its own root Rect.
That same node carries the ComboBox role, focus, source attributes, and measured
popup anchor. The supplied `SourceElement` describes the root for source selectors.
`native_button` selects the button's input and FieldSet behavior independently of
the source element and accessible role.

In `configure_rendered`, bind native styles or content through the typed
`SelectTriggerRenderContext`. Its snapshot includes selection, open, disabled,
read-only, required, invalid, placeholder and the popup side. Trigger exposes the
collision-resolved side of the Positioner while mounted, including when the popup
uses selected-item alignment and publishes `side=none` on its own part. Side state
clears after the exit completes or when the committed popup is removed.

The previous reconfiguration removed all event handlers from the root. Trigger now
owns only its own handlers through a renderer event binding. Authored handlers on
the root survive reconfiguration. Raw key handlers can cancel the component keyboard
default, and authored activation handlers can cancel the corresponding component
action. Select still opens on primary mouse press, can veto a pointer proposal
through `on_open_change`, and opens from a completed touch tap.

Run `node reference/capture-select-authored-trigger.mjs` to rebuild the pinned
Chromium fixture. The Windows `select_authored_trigger` example accepts
`SHADCN_STYLE=nova|vega`, `SHADCN_TRIGGER_ROOT=button|custom` and
`SHADCN_SELECT_ALIGNED=0|1`. It drives the actual authored glyph and root through
reconfiguration, Enter cancellation, Space release, focus return, typed selection
updates and native/ARIA disabled transitions. On a custom ARIA-disabled root, the
native raw press corresponds to Chromium pointerdown. Base prevents the subsequent
compatibility mousedown. The authored click can still be delivered without opening
the Select. All 136 states in eight Windows DX12 profiles match the corresponding
Chromium behavior. The source metadata tests also verify collision flips, retired
side state, and a popup closed by a reentrant layout-offset callback.

### Authored Group and GroupLabel roots

`SelectGroupWithRoot<W>` places the Group role and source slot on the supplied
widget. `SelectLabelWithRoot<W>` applies the GroupLabel recipe to its supplied
root. Its laid-out text children supply the native label reference text, including
live text changes. Both use `SelectGroupPartProps` for source element identity
and reactive data attributes. The standard `SelectGroup` and `SelectLabel` keep
their existing interfaces.

GroupLabel can use an explicit `SelectGroupContext` or resolve the nearest Group
from committed native ancestry. The most recently mounted or reassociated label
owns that Group's reference. Removing an inactive label leaves the current
reference in place. Removing the active label withdraws the reference until a new
label joins the Group. A nested Group owns its own reference. These cases follow
the pinned Base GroupLabel effect and the browser's resolution of its target ID.

Previously Label configuration wrote the reference before its candidate was
committed. The failed-first regression reproduced a lost accessible relationship
when a dynamic factory rejected the new label. Association now happens during
preparation of the committed subtree and native retirement withdraws only the
label's own relationship.

Run `node reference/capture-select-authored-group.mjs` to refresh the pinned
Chromium comparison. Run the Windows Release DX12 `select_authored_group` example
with `SHADCN_CAPTURE=1`, `SHADCN_STYLE=nova|vega` and `SHADCN_MODE=light|dark`.
The scenario compares nested and rich label geometry, live names, and label
mount and removal behavior. Windows DX12 matches all 36 states across the four
Nova and Vega light/dark profiles. Windows UI Automation exposes the expected
Group role and initial accessible name for both Groups in all four profiles.

### Authored Separator roots

`SelectSeparatorWithRoot<W>` places the separator role, paint and source data on
the caller's root. The supplied `SeparatorSurface` exposes the Rect at that same
node. `SelectSeparatorRootProps` describes the authored element and reactive
data overrides. The render callback receives the live orientation state.

The pinned Select recipe keeps a one-pixel block size and the same margins for
either orientation. The orientation passed to the component controls its state
and default data marker. An authored data marker and an accessible orientation
override are independent. The default divider is pointer-inert. An authored
root can explicitly opt into pointer targeting, and its event handlers survive
reconfiguration.

The old implementation published a horizontal data marker without an accessible
orientation, and it left pointer targeting at the renderer's inherited default.
Select now shares the Base Separator's orientation publication while applying
the Select-specific layout and pointer policy.

Run `node reference/capture-select-authored-separator.mjs` to refresh the pinned
Chromium comparison. The Windows DX12 `select_authored_separator` example uses
`SHADCN_CAPTURE=1`, `SHADCN_STYLE=nova|vega` and `SHADCN_MODE=light|dark`. It
compares both dividers, authored child placement, live orientation, geometry
overrides, and physical clicks with and without authored pointer targeting.
Windows DX12 matches all 44 states across Nova and Vega in light and dark.
Windows UI Automation verifies the Separator role, orientation, and absence of
keyboard focus for both dividers in all four initial scenes.

### Authored Popup roots

`Select::set_content_with_popup` supplies a typed Popup with the stock scroll arrows.
`set_content_with_parts` also accepts custom arrow roots. The authored widget is the
physical portaled surface used by placement, clipping, opacity, dismissal and focus.
Its surface and the native Popup share the same identity. The List still owns option
semantics and navigation.

`render_popup_root` styles that existing widget and exposes live open state, resolved
side, alignment and transition phase. Authored source attributes can override the
recipe and update on the same mounted node. Author-owned descendants can use
`popup_scroll_transform()` when they belong to the Popup's scrolling content. It
translates them when the Popup owns overflow and stays at identity when the List
scrolls independently. The transform uses the existing scroll model and does not
recompute or replace rows.

The previous fixed Popup cleared all of its input handlers during reconfiguration,
including callbacks registered by its caller. The Popup's own wheel, focus, dismissal
and keyboard routes now have their own scoped bindings. The Positioner likewise
replaces only its owned resize callback and retains the viewport measurement installed
when the surface was built. Construction rolls back if an authored widget supplies a
paint surface from a different node.

Run `node reference/capture-select-authored-popup.mjs` for the pinned Chromium
comparison. The DX12 `select_authored_popup` example uses `SHADCN_CAPTURE=1` to compare
both positioning modes, wheel dispatch, the authored child, retained identity, a live
side flip and an explicit return-focus target. Both sides sample geometry after layout
and any side-dependent animation have settled. All eight Nova and Vega profiles pass
on Windows DX12, with 16 additional native regressions covering stock and authored
scroll arrows.
Moving over an option highlights and focuses it. A stationary re-hit after scrolling
only delivers a pointer boundary, so it cannot highlight the newly exposed row. When
the pointer leaves an option for anything other than another option root, pointer
navigation clears the highlight and moves focus to the Popup without revealing a row.
The current keyboard member survives the same scroll in keyboard navigation mode.
The Chromium and DX12 sequences compare the exact focus owner before and after
scrolling, after the next pointer movement, and on Escape.
The stock Select also passes the 50 default-Portal focus sequences and 30
press-drag-release sequences against Chromium.

## Native accessibility, Field wiring and committed part ownership

Trigger now declares a ListBox popup kind and exposes the current List as its controlled target
only while logically open. Closing removes that relationship immediately, independently of retained
exit paint; reopening reuses the actual List, and successful Content replacement publishes the new
List. The List exposes multi-selection only for a multiple selection, and returns to absent metadata
when the value changes back to single. GroupLabel supplies real accessible text to its Group's
labelled-by relationship. External Label, description and error targets use the native relationship
APIs, and callers can remove those relationships without reconstructing Select.

Trigger's platform expansion action follows disabled/read-only availability. Read-only still permits
focus; a forced-open unavailable Trigger cannot toggle the popup closed through pointer, keyboard
or programmatic activation. Escape/outside/application dismissal has its separate policy. This fixes
the root cause: the lower-level close transaction permits dismissal, so Trigger must reject unavailable
input before that transaction rather than disabling all closing routes.

SelectState::with_field shares a FieldContext's disabled/invalid cells and preserves the Select's
typed value, comparison, required and read-only policies. Live integration is tested on actual Trigger
semantics. This is application wiring, not a new native Form host: named submission/reset/autofill,
complete Fieldset/portal composition and nested popup accessibility remain required gates.

Popup/List, Trigger/anchor/move observer and Value/text geometry publish ownership at their first
committed-tree preparation, not inside a dynamic candidate initializer. Rejected candidates never
acquire or clear the committed owner's leases. Successful replacements acquire their own lease, and
retirement only releases the matching owner. The previous eager registration could leave the visible
old popup uncontrolled, erase its anchor, cancel the pointer observer or discard measured Value text
after a factory failed. Real rejected DynChildren/DynSlot regressions prove all three failures before
the fix; additional tests verify successful replacement, close/reopen, live single/multiple changes
and Field availability/validation.

The browser capture driver uses the unchanged generated official Select, Label and Base UI 1.6.0.
The native accessibility scenario runs the same operations in real native windows:
single/multiple, both required-empty forms, read-only, disabled, invalid and Field-owned flags, in
Nova and Vega. The 16 complete sequences compare 130 states and 108 option states, including actual current target
resolution, option selection, group naming, forced opening, programmatic Trigger activation, mode
changes, Escape and description/error removal. The capture driver also asserts native expansion
action availability. Open/final browser/native rasters are retained independently of those semantic
assertions. The [complete native report](screenshots/native-select-accessibility.json) and all 64
paired open/final images are preserved in docs/screenshots/*-select-accessibility-*.png. This evidence
does not establish Windows screen-reader speech, arbitrary rich items,
hidden relationship text, named form serialization, nested portals or all unavailable-state transitions.

Run reference/capture-select-accessibility.mjs, build the native selects example, and run it with
SHADCN_CAPTURE=1, SHADCN_SELECT_ACCESSIBILITY=<case> and SHADCN_STYLE=nova|vega; then run
tools/check_select_accessibility_captures.py.

The preceding accessibility checkpoint passed 518 workspace Release tests, formatting and strict all-target Clippy,
including the independent consumer's source-install/compile test. The renderer dependency and
Cargo lock point to the published native popup-kind/multiple-selection semantic support.

## Independent display, wire values and native field readout

Primitive constructors single_with, multiple_with and controlled_with use T::to_string for wire
values and keep their caller's label projection independent. Opaque typed values instead use
with_serializers or controlled_with_serializers, providing both projections explicitly. The previous
constructor aliased the submission formatter to the label formatter: a label such as Apple display
incorrectly became the wire value instead of apple, and an empty label incorrectly enabled the
placeholder for a nonempty value. Failing regressions cover both root causes before the fix. Existing
object/equality tests now use explicit projections rather than an implicit label-as-data fallback.

SelectContext::form_snapshot(name) reads this live control's ordered successful entries and the
required validity of its shared native input equivalent. A named single null value contributes one
empty entry; an empty multiple selection contributes none. Disabled values do not contribute
entries. Read-only values still contribute entries but are barred from required validation. An empty
field name suppresses entries without suppressing required validation. A nonempty multiple
selection clears the shared required flag even when one of its hidden entry values is empty.

Single mode uses a visually hidden text input in the pinned source, so CR/LF are stripped from its
submitted value before required validity is evaluated. Multiple per-value hidden inputs preserve
those characters. This sanitization must not be reused for placeholder selection: Base still tests
the raw serialized single value there. The official DOM capture and a failing native regression
prove the distinction. Native Trigger accessibility also exposes an empty value when the visible
Value is painting its placeholder, rather than announcing an unpainted custom label.

The reader never holds Root/state borrows while invoking projections. Root retirement fails the
read, and value/configuration/constraint revisions are checked before returning entries. Reentrant
publications retry against current state; a nonconverging serializer reports an error after the
bounded preparation limit. The reader does not force layout, load items or recompute labels.

The untouched official generated Select is captured with real HTML FormData and Validity:
16 cases in Nova/Vega, including objects, custom wire values, empty labels, null/empty-string values,
ordered multiple values, required/disabled/read-only/unnamed cases and CR/LF. The native public
reader is compared in actual windows across 32 sequences and 64 initial/changed states, including
the actual Trigger semantic value. The browser capture additionally records reset in all 32
controlled Roots: the app-owned selected value remains unchanged. No speculative initial-value
restoration is added. This reset evidence is scoped to these controlled cases.

Run reference/capture-select-forms.mjs; then the native selects example with SHADCN_CAPTURE=1,
SHADCN_SELECT_FORM=<case> and SHADCN_STYLE=nova|vega; then tools/check_select_form_projections.py.
The [native form projection report](screenshots/native-select-form-projections.json) preserves each
compared state. The library public-interface tests also cover retirement, unnamed required input,
reentrant value publication and nonconverging formatters.

The [shared native form host](forms.md) now explicitly associates Input/Select/RadioGroup, collects
mixed-control entries in native document order, dispatches cancellable submit/reset and routes
required validation focus. Its separate official/native matrix covers 90 real states and 540
control rectangles. Automatic owner/default-button discovery, named submitters, complete
Field/Fieldset/portal validation/reset, autofill and the additional gates in that document remain
required. The independent control-level reader and its earlier checkpoint below remain separate
from the host evidence.
This form-readout checkpoint passes 525 workspace Release checks, formatting and strict all-target
Clippy, plus 160 complete real native interaction sequences and four focused raster captures.

The HTML entry-list and constraint rules are specified in the
[HTML Standard](https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#constructing-the-entry-list).

## Source element in compound layouts

The nine installed Select slots are published on the actual Trigger, Value, Popup, Group,
Label, Item, Separator and scroll arrow surfaces. The Popup owns `data-align-trigger`
and its logical open or closed flag. Trigger publishes its size, placeholder, popup-open,
pressed, disabled and readonly state. Value publishes the same placeholder state as Trigger.
The previous implementation omitted eight source slots. Native-only paint and scrolling nodes
also interrupted direct-child selectors. The source-element traversal now treats the
internal Trigger surface, focus outline and scroll translation as transparent hosts, so
selectors see the same parent-child relationships as the browser.

The Popup's `data-side` and `data-align` follow the accepted placement when collision
handling flips its side or alignment. The positioner previously kept this result only in
paint geometry. The source markers use the same resolved placement, with logical inline
sides preserved. Effective selected-item alignment publishes `data-side="none"` and
restores its anchored side after close. If selected-item alignment falls back at the viewport
edge, the marker reports the resolved anchored side even with `data-align-trigger="true"`.
`data-align-trigger` continues to reflect the caller's configuration.

The Select root publishes Popup's logical open state together with its transition phase.
Previously Popup published only open and closed, so authored selectors for
`data-starting-style` and `data-ending-style` could never match. A fresh opening keeps the
starting marker through its first prepared frame, including when the Popup mounts lazily.
An initially open root starts without a phase marker. Closing exposes the ending marker
until the current Popup's retained Motion exit completes. Reopening that Popup carries the
ending marker through the first open frame, then clears it on the next frame callback.
Popup replacement preserves the root cycle. Only the registered Popup can complete its exit.

A retained closed Popup keeps its source children available for typeahead measurement,
matching the browser's force-mounted popup. Each stock scroll arrow uses the same phase
cycle as Popup, with completion on the next native frame because its recipe has no exit
animation. Previously the arrow disappeared from source selectors and paint as soon as
scrolling became unavailable. It now drops `data-visible` immediately and retains
the same node for the exit frame. Reversing visibility during this
frame reuses the arrow and clears the exit marker after presentation. Trigger's Base
disabled marker follows authored state independently of HTML Fieldset native disability.

Run `node reference/check-select-source-parts.mjs` for the Nova and Vega browser matrix.
The native `select_source_parts_follow_the_browser_structure_and_live_state` regression
checks source parents, portal ownership, all nine markers, closed/open transitions, value
changes, arrow presence, live placement flips and the selected-alignment fallback.
The same Chromium matrix checks Popup and arrow transition markers, retained exit,
reversal and default open mounting. The native Popup and arrow regressions sample their
actual source nodes through the existing native frame boundary.
The Windows DX12 comparison also passed across 24 joined-trigger and rich-option windows
in Nova and Vega, including both orientations of Button Group and both popup alignment modes.

The default SelectTrigger publishes a button for source selectors while retaining its
combobox accessibility role. The custom nonnative trigger publishes a different
element. Disabled and CSS-hidden triggers retain their actual source type. See the
[Bubble reaction composition](bubble.md#real-buttons-in-the-reaction-row) regression.

## Rich option content

Use SelectItemContent with the existing SelectItemProps to place native widgets
inside a Select option. The label in the props is the name used by accessibility
and typeahead. Build the visual contents through content().handle() and choose
SelectItemRender::Default or SelectItemRender::Button when configuring the option.

```rust,ignore
item.configure(
    ctx,
    &theme,
    &context,
    SelectItemProps::new("g".to_owned(), "Green Apple"),
    SelectItemRender::Button,
)?;
item.content().handle().push_with::<Text, _>(|label, _| {
    label.text("Green Apple".to_owned());
    Ok(())
})?;
```

The previous option coupled its fixed Text widget to both presentation and
the selected-item alignment calculation. It also omitted the source slot.
Both option paths now use the same native collection node, focus, availability
and selection controller. The rich path measures the actual ItemText host,
retains widget IDs and child handlers during reconfiguration, and applies the
option's typography and inherited SVG color. Explicit icon sizes take priority.

The source slot and the selected, highlighted and disabled attributes on the
item track its current collection state. The button source kind participates in
source selectors while keeping the option accessibility role and composite
Space-down activation. Disabled options remain reachable with arrow keys.

Run `node reference/capture-select-item-content.mjs` and the Release DX12
`select_item_content` example with `SHADCN_STYLE=nova|vega`,
`SHADCN_MODE=light|dark`, `SHADCN_SELECT_NATIVE=0|1` and
`SHADCN_SELECT_ALIGNED=0|1` to compare the two render choices, descendant
geometry and interaction with the pinned browser. The sixteen windows compare
the ItemText and its child boxes within 0.21px, selected-content alignment within
0.25px, Space down/up, click propagation and live disabled focus. The sixteen
focused icon interior samples have the same pixel coordinates and RGB values
as the browser captures.

A clickable ItemText child can own the renderer's raw mouse capture. The old
row-local press handlers missed that press, so a release over another row left
the popup open with the old value. Select now observes option button transitions
at the root while its popup is open and available. Movement uses the shared
selection gesture and its existing threshold. The trigger keeps the same
opening capture. The pressed row is checked by registration identity, so a
retired row or a replacement at the same native ID cannot consume its press.

A regression made every mouse release commit from the physical observer, bypassing the
ordinary click route. A matched physical click now respects stop propagation on the child.
A qualifying cross-row release requests a synthetic primary click on the destination option,
matching Base UI's call to its item element's `click()`. The renderer starts this click at the
option itself and carries the original release input through activation. The option's component
action runs after authored activation handlers, which can call `prevent_component_action` to
keep the popup open without selecting. Reconfiguration replaces only the component-owned
bindings. Capture cancellation discards the press. The browser captures and DX12 scenes cover
the child stopping propagation, a veto on the option itself, and the subsequent successful
ordinary click or cross-row release, as well as disabled keyboard focus.

## Authored option roots

`SelectItemWithRoot<W>` uses the supplied widget as the actual Select option.
Implement `SelectItemSurface` by returning the `Rect` on that widget's own element ID.
`Rect` and `DynChildren` already implement the trait. The ID owns the ListBoxOption
role, the collection member, focus and input. The measured ItemText and the
indicator remain children of that root, with the same disabled opacity group.
`SelectItemContent<T>` uses the same implementation with its default Rect root.

```rust
let mut item = SelectItemWithRoot::<DynChildren>::build(ctx)?;
item.configure_rendered(
    ctx,
    &theme,
    &context,
    SelectItemProps::new("g".to_owned(), "Green Apple"),
    SelectItemRootProps::default(),
    |root, style| {
        let padding = style.bind(|state| {
            gfx_ui::lib::taffy::LengthPercentage::length(if state.highlighted { 18. } else { 12. })
        });
        root.pad_left(&padding);
    },
)?;
item.content().handle().push_with::<Text, _>(|label, _| {
    label.text("Green Apple".to_owned());
    Ok(())
})?;
```

`SelectItemRootProps` declares source identity and native-button behavior independently.
Its optional reactive attributes take precedence over the recipe's data attributes.
Apply authored layout and paint after the recipe using the style callback.
`bind` and `bind_value` derive native properties from disabled, selected and
highlighted. The option owns the computation until reconfiguration or unmount.

Register application handlers on `rendered_root_mut()`. Reconfiguring the option
replaces its own handlers and preserves the application handlers. Enter and Space
use the native activation route so the caller can veto the key activation or the
resulting component action. Arrow navigation and typeahead still belong to the
option, and disabled options retain their existing focus policy.

The ordinary option previously owned a fixed Rect and committed keyboard selection
directly in its raw key callback. The authored widget now shares the native option
identity, and its event hooks run before the same component action for keyboard
and pointer input. Run `node reference/capture-select-item-root.mjs` and the
Release DX12 `select_item_root` example with the same style, mode, native and
aligned options as the rich-content fixture. The browser renders a supplied
button element and a function-rendered section with reactive inline padding.
The native scene checks that padding, root identity, focus, selection, disability
and the separate keyboard and activation vetoes.

## Windows desktop acceptance

The current locked DX12 build passed 314 native windows across Nova and Vega. The
matrix covers mouse and keyboard selection, controlled and canceled proposals,
typeahead, focus restoration, dynamic options, long-list scrolling, rich item
contents, form projections and independent FieldSet placements. The current
Chromium capture reproduced the pinned geometry and interaction results across
all five refreshed reference suites. All 144 closed Trigger, Value and Case
rectangles match exactly. All 52 selected-popup rectangles and 20 sampled popup
colors pass the existing tolerances. All 1,344 FieldSet states and four
disabled-ring opacity checks pass.

The disabled Trigger scenario now uses a pointer click at the control's measured
center, followed by Tab and Arrow Down. The old driver attempted to programmatically
focus the disabled Trigger and stopped before exercising input. The test confirms
that the disabled Trigger stays closed and unfocused and emits no changes across
Nova and Vega in both color modes.

The pointer fixture uses `SHADCN_SELECT_CASE=selected` and
`SHADCN_SELECT_MODE=light` so replayed browser coordinates target the single
selected control. Focus scenarios use each reference case's `align` value for
`SHADCN_SELECT_ALIGN`. The dynamic and scroll scenarios use
`SHADCN_SELECT_CASE=scroll`, `SHADCN_SELECT_MODE=light`, and the browser case's
`option-N` value for `SHADCN_SELECT_VALUE`.

The native ring and shadow samples match the archived Chromium baseline within
one RGB unit. In the current browser capture, two Nova invalid-ring corner
samples changed. The maximum difference versus the native capture is six RGB
units at the dark rounded edge. The fill and ring samples away from those
two corners still pass the existing one-unit tolerance.

[Current evidence](screenshots/select-windows/evidence.json) ·
[Native focused rich item](screenshots/select-windows/native-rich-select.png) ·
[Chromium focused rich item](screenshots/select-windows/browser-rich-select.png)

## Touch activation and direct panning

The renderer tags a promoted Win32 mouse event with its originating device. Select used to run
the mouse opening and cross-row release policy for those events, so tapping used selected-item
placement. The trigger now uses a completed touch activation and the popup uses normal anchored
placement for that opening. Stock scroll arrows stay hidden, and resizing the window keeps this
anchored popup open. The authored `data-align-trigger` value and its motion policy still apply.
A committed close resets the opening device. A delayed controlled opening retains the accepted
trigger device until publication.

A raw contact that starts in the physical Popup can pan its existing scroll model. It clears the
tap tolerance before moving the viewport, claims the contact at that point, and suppresses the
promoted click even at a scroll boundary. Touch activation selects an option on release. Panning
the anchored popup updates the clamped offset and scroll transform, using the existing cached rows.
The mouse press, drag-to-select and item release paths remain separate.

Moving a finger quickly and releasing it continues the scroll from the current position. Select
and Scroll Area share the velocity estimator and desktop curve, using the native contact timestamps
and a Motion binding owned by the scroll surface. A pause before release discards velocity. Each
sample is clamped to the live range, and the binding stops on reaching the edge or closing the popup.
Chromium retains this direct-input behavior with reduced motion enabled. A fresh touch, including
one outside the popup, stops momentum and consumes that contact. The next tap acts normally. A
keyboard reveal interrupts the fling. Wheel input over a flinging popup leaves its trajectory intact.

The popup follows the renderer's touch sequence and shares Scroll Area's contact sampling and
15 px tap tolerance. Joining or lifting a finger rebases the contact set without shifting the
viewport. Movement averages the contacts that are still down. Per-finger velocity remains separate
from that average, so the final release uses the lifting finger's history. Opposing velocities
clear the relevant release history. Multi-contact input never activates an option by itself.

`node reference/check-select-touch.mjs` checks the pinned Base source on Chromium with genuine
touch input. `tools/check_native_select_touch.ps1 -Executable <selects.exe>` runs the Windows DX12
fixture with `InjectTouchInput` and checks the visible popup by UI Automation. Both cover Nova and
Vega in light and dark mode. They cover the opening side, a slow pan, viewport resize, a fast fling,
braking from inside or outside, option selection and mouse reopening. The first native regression
failed on selected-item placement. The fling regression failed because scrolling ended on release.

`node reference/check-select-touch-sequence.mjs` and the native check with `-MultiContactOnly`
replay the same Win32 contact frames. The checkpoints separate the first drag, contact joining,
together movement, one stationary finger, contact lifting and movement by the remaining finger.
Chromium 158 and Windows DX12 both measure deltas of 45, 0, 60, 20, 0 and 36 logical pixels
in Nova and Vega, in light and dark mode.

## Nested popup input

`node reference/check-select-nested.mjs` records an anchored Select in a modal Dialog and in another
Select. The Windows `selects` example replays the same sequence with `SHADCN_CAPTURE=1`
and `SHADCN_SELECT_NESTED` set to the named case. It compares the visible popups, expansion,
focus, dismissal reasons and activations behind the Dialog.

Nova and Vega match all 82 checkpoints in 16 Windows DX12 runs. Escape closes the top open
layer first. A closed Select retained by its manual exit policy can still hold focus while
Escape closes the Dialog. Explicit release instead returns focus to the inner trigger. Forward
Tab reaches the next Dialog control and the next Tab wraps inside the Dialog. A backdrop press
closes both layers when the inner Select permits that pointer input.

Base UI registers its one-shot document mouseup listener from a zero-delay timer in
`SelectTrigger.onMouseDown`. If the opening release happens before registration, the next outside
release sends `cancel-open` after the inner `outside-press` and before the Dialog's backdrop
click. When registration precedes the opening release, that first release consumes the listener.
The fast and held release cases record and assert both orderings in both styles.

Previously the native drag gesture consumed the listener with the opening press. The trigger
now arms an independent listener on its next frame, retains it across an ordinary close, and
consumes it on the first eligible release. The renderer delivers that release after raw pointer
handlers and before scene clicks, so the enclosing Dialog receives its backdrop click after the
inner Select has reported `cancel-open`. Native cancellation and trigger retirement remove the
listener.

## Further parity coverage

- Interaction with additional mouse buttons and cross-platform held/captured pointer ownership
  during live option changes and further scroll-growth/custom-arrow geometry cases. Primary mouse
  delay/drag/release, authored-child cross-row release, static long-list scrolling and the live
  idle/hover/keyboard mutation matrix have separate source/native evidence.
- Extended Tab/outside/Escape boundaries with removed, nested, empty and unavailable focus targets;
  resize-close and focus removal policies;
  further reentrant callbacks, removed/nested
  surfaces and intermediate native raster/DPR captures under animation reversal. Basic 100ms
  entry/exit paint and close-start retained placement have source-frame and real-widget evidence.
- Further typed-object label projections, authored Value subtree replacement and transformed/DPR
  layout captures. Nullable options and structured selection with directional comparison have the separate
  window matrices above. Ordinary
  single/multiple selected-value removal, controlled/canceled fallback and truly empty/unavailable
  collection geometry/focus have the separate matrix above; this does not prove arbitrary rich
  focus removal or every unavailable-item input route.
- Additional shared native form gates listed in forms.md: automatic owner/submitter discovery,
  autofill, full Field/Fieldset/portal integration, screen-reader verification,
  hidden relationship text and nested popup accessibility. The explicit Label/description/error,
  controls, Group naming, multi-selection and live Field-state matrix above now has separate evidence.

The full 64-component port and actual App migration/retirement remain required.

Instance-local live colors are available through [SelectTriggerStyle](select-trigger-style.md),
without changing the pinned default recipe, source metrics or native interaction.


## Physical native FieldSet scopes — 2026-11-04

Root's hidden inputs, its separately composed Trigger and portaled Content now
have independent native scope handling. Trigger-owned disability and custom
nonnative roots are explicit; inherited state preserves Root's authored state.
The complete Trigger opacity group includes its overflowing ring. The source
matrix, failed-first regressions, real-window scope/raster evidence and remaining
whole-subtree gates are documented in [Select physical scopes](select-fieldset.md).
