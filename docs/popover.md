# Native Base Popover

The pinned shadcn Base source exports Popover, PopoverTrigger, PopoverContent, PopoverHeader,
PopoverTitle and PopoverDescription. These are independent Rust widgets built directly from
renderer primitives. No legacy component implementation is read, linked or wrapped. Browser code
in reference/ is acceptance evidence only and is excluded from the shipped Rust crate.

## Parts and ownership

PopoverState defaults to NonModal. Controlled open/trigger values remain application-owned and
proposals remain cancellable/fallible. The actual PopoverContent factory receives the retained
surface and its typed body, allowing caller composition. Trigger accepts the existing native
render-action interface, without adding another clickable control. Header and both text parts
allow a caller-supplied root and inherit source typography. Title/Description register real
accessible relationships. DialogClose can compose into the shared context; focus trapping and
isolation for modal/trap-focus Popover follow live Close parts inside Popup, as Base 1.6 does.

Content supplies the surface typography. Header declares the small text size and line height,
Title sets medium weight, and Description sets the muted foreground. Previously each part
redeclared the full default font, so a live font or color on Header could not reach its text.
Each part now sets only the fields in its source recipe. Removing an authored override
restores the inherited style on the same native text nodes.

The active trigger exposes `data-popup-open`. A press that takes over a hover-open
popup also sets `data-pressed` even when expansion stays true. The
[action attribute binding](dialog.md#action-attributes) observes the accepted
opening reason for this case.

The shared internal PopupSurface seam reuses mount/proposal/focus/exit ownership for centered
Dialog/Sheet/AlertDialog and anchored Popover. It does not reuse any retired component crate.
Separate host adapters provide their actual surfaces. Policy updates and multiple-trigger
switching keep the popup/body identity. Unmount/reconfiguration retires observers and part leases.

Dialog surfaces and Navigation Menu panels share a window-local record of queued native
removals. Once an outer surface schedules removal, its logical descendants leave their
teardown to that transaction. A rejected removal releases the record with its ticket.
This fixes the rejected child mutation caused by simultaneous nested popup closes.

## Position and presentation

Position defaults to Bottom / Center / side_offset=4 / align_offset=0. Physical and logical sides
follow the retained nearest DirectionProvider. The translated offset/flip/shift/limitShift and
zero-arrow transform-origin pipeline matches the installed pinned Floating UI Core 1.8.0 oracle
in 3,888 cases, including RTL, clipped viewport edges, huge/tiny/zero anchors, fractional positions
and negative offsets. The source fake zero-sized arrow still affects alignment and is preserved.
The standard fixed-width popup does not consume available-size CSS variables, so oracle geometry
holds its measured size constant. This oracle does not replace actual browser component testing.
Floating UI's MIT notice is retained in assets/MIT-Floating-UI.txt.

The trigger publishes its own current world bounds, including ancestor transforms. Content uses
its current measured popup size and neutral portal layout origin; reading a previously translated
origin would create feedback drift. One immediate reprojection is used only when measurement
changes the transform. Stable frames do not reconstruct content or rerun geometry without changed
inputs. Geometry validation rejects invalid/nonfinite/overflowing inputs through the owner frame
error channel; a rejected configure does not retire the previous valid bindings.

Nova uses width 288px, 10px padding/gap, 14/20px Inter, radius-lg and source ring/shadow layers.
Vega uses 16px padding/gap and radius-md. The retained 100ms fade/zoom/side-slide follows the resolved
physical/logical side and transform origin; settled paint uses shared primitive pixel fitting.
Stock Popover keeps the open popup's focus and input ownership while waiting for a late anchor.
Its initial opacity is zero. Once positioned, the popup stays painted and interactive when the
reference is clipped. The anchor-hidden status uses the actual renderer clip chain and viewport,
while placement still uses the full reference rectangle. This matches the stock Positioner's
status attribute and opacity behavior. Changing only the clip updates status without redoing
placement or calling application-supplied offsets.

Standalone PopoverContent retains its existing availability contract. Its internal positioner
gates input and accessibility while unpositioned or clipped, while the caller's Popup attributes
and child measurement remain intact.

## Input and focus

For a Popover without a focus trap, the active trigger and the portaled panel form one
keyboard sequence. Shift+Tab from the first action returns to the active trigger with the
panel open. Tab enters it again. Escape closes it from either side. Tab past the last
action closes it and leaves focus on the following control, even if that is another trigger.
A pointer press on another trigger still switches the existing panel.

Previously dismissal followed the physical popup boundary alone. That closed the panel
one step early on reverse Tab, and missed a later exit from the trigger itself. The native
trigger now observes a committed focus transfer only while the popup accepts focus-out.
It uses the destination's focus origin so pointer and keyboard transfers remain distinct.
When Shift+Tab leaves the trigger, Base's leading focus guard and focus manager both
propose `focus-out`. An application can veto both. A replacement opening invalidates
the pending notification, including when a controlled value changes twice in one callback.
The observer adds no tab stops and does no work on animation or layout frames.

Nonmodal outside mouse dismissal waits for a matching full click, as the pinned source's
intentional mouse policy does. A focusable outside button first produces focus-out; if vetoed,
its release also produces outside-press. That same target still activates. No overlay, invented
click, synthetic forwarding or delayed re-hit-test is used. TrapFocus mode uses press timing.
Pointer capture cancellation, a release inside, a press inside dragged out, or replacing the
scope cannot close a new popup with an old transaction. Escape and restoration use native scopes.

Modal Popover locks background scrolling and pointers while allowing its active trigger subtree.
The pointer cutout does not expose other background controls and cannot escape structural ancestor
modals. Focus restrictions, Tab trapping and accessible isolation remain independent. Dismissal
retires at exit-start, so retained exit animation does not intercept new presses. Ordinary Dialog,
Sheet and AlertDialog preserve their existing backdrop and focus behavior.

## Hover transactions

PopoverTriggerProps owns the render-action props, optional payload and PopoverHoverOptions (or a
live policy source). Hover defaults off, with a 300ms rest delay and zero close delay. Unrepresentable
native deadlines are rejected before replacing a working trigger; an invalid live policy reports
through the owner frame error channel and retains its last accepted value.

Only real mouse movement can arm the rest delay. The pinned squared-distance jitter threshold is
preserved, and larger movement restarts the same owned deadline. There is no polling animation,
worker, per-movement popup reconstruction or full-window pointer overlay. One deadline callback
and one normally disabled pointer observer belong to each Popover root. The observer uses the
actual hit target's ancestry, so covered controls cannot activate through bounding-box guesses.

The pure safePolygon translation preserves the source's 0.5px corridor buffer, intent/speed
checks and 40ms timeout, followed by the configured close delay. Entering Popup cancels closing;
switching triggers retains its existing body. The source's 500ms patient-click policy is retained:
a quick click on a hover-open trigger takes over as a press-open popup, while a later click closes.
Hover opening is passive even with modal=true: it does not acquire focus, pointer blocking or
scroll lock. Press takeover acquires the normal focus scope without remounting the content.

Render actions may replace their own native handlers during configuration. The wrapper installs
hover handlers afterward and keeps weak event-group lifetime markers, restoring only a retired
group on preparation. Retained handlers read one current-link slot instead of accumulating old
callbacks. The original native quick-click acceptance failed before this root-cause fix.

Removing a trigger can retire its registration before its hover bindings. Registration retirement
therefore cancels its pending deadline and pointer observation immediately. A failed-first native
widget-removal regression proves this cleanup, alongside live disabled, unavailable geometry,
hover-policy-off and root teardown cases. Lease guards prevent retired triggers from opening a
replacement. A failed timer arm never leaves a phantom reservation.

## Evidence

- tests/popover.rs covers all six parts, live geometry, retained child identity, rejected
  configuration, controlled defaults, and hidden/unpositioned measurement/input/semantics.
  It also verifies that a clip-only change keeps the same popup and does not rerun offsets,
  and that simultaneously closing nested Popovers retires the authored subtree once.
- src/anchored/tests.rs consumes the independently generated official geometry oracle and checks
  invalid/overflow cases. src/dialog/model.rs exercises actual Close registration/removal.
- reference/popovers.tsx imports the actual pinned installed source. Browser and native scenarios
  verify matching default, controlled, veto and modal behavior, with complete event sequences.
- The three focus traces replay 28 keyboard and pointer steps, including a switch to a
  different trigger after Shift+Tab. Each step checks the active control, popup presence
  and open-change proposals. The controlled regression also reopens during a close callback.
- Eight native and eight browser screenshots cover Nova/Vega and Light/Dark with default
  and customized headers. Both anchors give 128 comparable boxes. Maximum translation
  difference is 0.004883px, with matching line breaks for the 18px text and 26px line height.
  Glyph antialiasing can differ at the edges. See the [native example](screenshots/native-popovers-nova-light-typography.png)
  and [browser example](screenshots/browser-popovers-nova-light-typography.png).
- Nineteen baseline DX12 windows exercise Popover and regress Dialog, Sheet and AlertDialog.
- An independent oracle invokes the actual pinned Base safePolygon for 2,520 cursor paths;
  the Rust test compares every Keep/Wait/Close decision rather than reimplementing its expectation.
- Nine additional native and browser cases compare open-change reasons, completion events,
  focus, activation counts and final visibility: rest/corridor, close delay, quick/patient clicks,
  trigger switching/Escape, controlled state, close veto, disabled triggers and modal hover.
  The modal and veto checks wait for the dismissal proposal and settled state. A fixed
  160ms sleep could sample a pending native exit during a concurrent Release build.
- Two [Windows DX12 and Chromium captures](screenshots/popover-clipping/evidence.json)
  cover seven states and 20 rectangles, with a maximum difference of 0.015px. They check partial
  clipping, clipping by an ancestor or viewport, restoration, and a default-open popup whose
  trigger mounts later. The browser records the focused element and pointer hit target, and
  the native fixture verifies the corresponding focus and delivers a click to the action. The
  screenshot shows the native button after that click and marks the clip container in the browser.
  The late popup is initially invisible and remains interactive before its anchor mounts.

Reproduce with release tests, node reference/capture-popovers.mjs, the popovers example with
SHADCN_CAPTURE=1 and SHADCN_KIND=default/typography in all style/mode combinations plus
SHADCN_KIND=controlled/veto/modal in Nova light, and python tools/compare_popovers.py.
For keyboard replay, run the same example with SHADCN_CAPTURE=1,
SHADCN_POPOVER_KEYBOARD=1 and SHADCN_KIND=default/modal/veto. The example reads the browser
trace and checks focus, popup presence and the sequence of callbacks after every action.
Unset SHADCN_POPOVER_KEYBOARD for the other scenarios.
Hover evidence uses node reference/capture-popover-hover.mjs,
SHADCN_KIND=hover/hover-controlled/hover-veto/hover-disabled/hover-modal with SHADCN_HOVER_CASE,
SHADCN_HOVER_DELAY and SHADCN_HOVER_CLOSE_DELAY, then python tools/compare_popover_hover.py.
For clipping, run `node reference/capture-popover-clipping.mjs` and pass the Release
`popover_clipping` executable to `python tools/compare_popover_clipping.py --exe`.
The build links the matching pinned Git gfx_ui and macros revisions.

Trigger popup kind, expanded state and the mounted popup relationship share the native
Dialog controller. The [trigger accessibility comparison](dialog.md#trigger-accessibility)
records the Chromium and DX12 checks for this component.

## Source slots and embedded calendars

The trigger's existing native action carries `popover-trigger`, and the painted
portal surface carries `popover-content`. Header, Title and Description publish
their slots on their real roots. Popover Root supplies the context for those parts.

The missing content slot kept Calendar's ordinary background when it was
embedded in a Popover. Calendar now resolves the source ancestry through the
physical portal boundary. An embedded calendar becomes transparent. A calendar
in a separately portaled HoverCard keeps its normal background, even when the
HoverCard is logically nested inside the Popover.

Run `node reference/check-popover-composition.mjs` with the pinned Calendar
reference dependencies for the four Chromium style and palette profiles. The
native Release regressions check slot ownership, a live trigger slot override,
and the background policy across both portal paths and an authored slot change.

## Windows desktop scope

Verified on Windows DX12 for the stock parts, mouse and keyboard interaction, and the native
composition documented above. Simultaneous state-driven nested close is covered by a Release
regression. Arbitrary DOM attributes and render overrides, touch and other operating systems,
and the full motion, reduced-motion and device-scale matrix remain outside this acceptance.

The source installer copies Popover and Navigation Menu into an independent project and the
installed sources compile in Release with the verified dependency lock. Resolving a new lock
fails in the offline index because the renderer's inherited Serde minimum is 1.0.229 and that
version is yanked. This also affects the two existing clean-project installer integration tests.


## Shared native placement

PopoverContent now shares AnchoredLayout with the actual native TooltipContent. Configuration
validates its owner window/lifetime before retiring existing bindings; a failed-first test uses
colliding ElementIds in separate windows and a retired owner to lock down that requirement. The
optional layout_direction source represents inherited CSS flow, separately from DirectionProvider.
The original default remains logical LTR plus LTR layout flow. Source translations fit the
current monitor scale (including negative half ties), while dimensions stay fractional. Core's
BuildContext/SceneCtx expose scale as a read-only primitive. Seven actual native/browser event
sequences and 64 boxes passed after this extraction, with maximum difference 0.004883px. The
source visible-arrow middleware now also has 10,368 independent cases; Popover retains size-zero
arrow behavior. No controller, focus policy, authored body or component-specific skin is forked.


## Live Root geometry replacement

Popover and Tooltip now retain shared root-owned geometry outputs. Reconfiguring an open Root
updates the existing surface, rather than replacing only the factory used on the next open.
A failed-first public native regression locks down changed placement with identical popup/body
identity and no factory call. Optional viewport and CSS-flow sources can be replaced or removed;
old watches retire. Shared input tests reject invalid/foreign/retired rebinding before replacing
working subscriptions. The native owner/window check applies to Root as well as Content.


Popover's native surface now selects its own recipe on the shared anchored panel used by
HoverCard. Existing public props, 288px width, style-dependent gap/radius and Dialog semantics
remain source-specific. Geometry, native portal and authored-body ownership are common. The
HoverCard recipe has different defaults rather than overwriting Popover's configuration later.

`PopoverTrigger<Button, P>::configure_with_style` forwards an application ButtonStyle
while retaining the trigger's anchor observation and hover registration. Default
configure keeps the original recipe. See
[Button styles in popup triggers](button-style.md#button-styles-in-popup-triggers).

ButtonGroup membership passes through PopoverTrigger to the same render action that owns
the anchor. The trigger's native node declares a dialog popup and exposes the current
expanded state. See [ButtonGroup integration](parity.md#native-buttongroup-and-connected-parts).

## Calculated position offsets

Popover, Hover Card and Tooltip accept a `State<PositionOffsets>` through the optional
`offsets` field on their root and standalone content props. Each callback overrides its
own numeric offset in `Position`.

```rust
use gfx_ui_shadcn::{gfx_ui::var::State, popover::{PopoverProps, PositionOffsets}};

let offsets = State::new(
    PositionOffsets::default()
        .with_side(|placement| placement.anchor.height / 2.0)
        .with_align(|placement| placement.positioner.width / 8.0),
);
let props = PopoverProps {
    offsets: Some(&offsets),
    ..Default::default()
};
```

The callbacks receive the measured anchor and positioner in logical pixels, including the
side and alignment currently being considered by collision handling. Logical inline sides
follow the direction context. The chosen candidate supplies the offsets for final placement
and the motion origin. This addresses the previous numeric-only surface API, which could
not express the pinned positioner's placement-dependent offsets.

Publish another `PositionOffsets` to change placement in an open popup. An empty value
restores the `Position` offsets. Live changes preserve the mounted body and recalculate
after measurement or anchor changes. Callback results must be finite. An invalid result
reports a geometry error and retains the last accepted placement until valid input arrives.
Use callbacks as pure geometry functions because collision handling may try multiple
candidates for one visible placement.

`reference/check-anchored-offsets.mjs` checks the fixture against the pinned official
Tooltip and Popover wrappers. The fixture covers 36 placements across both directions,
including viewport flips, different alignments and resized reference/popup boxes.
