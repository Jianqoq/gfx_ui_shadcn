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

The shared internal PopupSurface seam reuses mount/proposal/focus/exit ownership for centered
Dialog/Sheet/AlertDialog and anchored Popover. It does not reuse any retired component crate.
Separate host adapters provide their actual surfaces. Policy updates and multiple-trigger
switching keep the popup/body identity. Unmount/reconfiguration retires observers and part leases.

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
When the anchor is unpositioned or fully outside the viewport, the internal positioner suppresses
input and semantic exposure independently of measurement. This fixes invisible interactive
content at its availability source, and preserves caller-owned Popup attributes and child identity.

## Input and focus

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
- src/anchored/tests.rs consumes the independently generated official geometry oracle and checks
  invalid/overflow cases. src/dialog/model.rs exercises actual Close registration/removal.
- reference/popovers.tsx imports the actual pinned installed source. Browser and native scenarios
  verify matching default, controlled, veto and modal behavior, with complete event sequences.
- Four native and four browser screenshots cover Nova/Vega and Light/Dark. The two anchor states
  contain 64 comparable boxes: sizes differ by less than 0.04px, raw translation by at most
  0.004883px after sharing source-matched DPR fitting. Both browser and native translation use
  current device units; fractional content dimensions remain unchanged. No fixture-specific offset exists.
- Nineteen baseline DX12 windows exercise Popover and regress Dialog, Sheet and AlertDialog.
- An independent oracle invokes the actual pinned Base safePolygon for 2,520 cursor paths;
  the Rust test compares every Keep/Wait/Close decision rather than reimplementing its expectation.
- Nine additional native and browser cases compare open-change reasons, completion events,
  focus, activation counts and final visibility: rest/corridor, close delay, quick/patient clicks,
  trigger switching/Escape, controlled state, close veto, disabled triggers and modal hover.

Reproduce with release tests, node reference/capture-popovers.mjs, the popovers example with
SHADCN_CAPTURE=1 in all style/mode combinations plus SHADCN_KIND=controlled/veto/modal, and
python tools/compare_popovers.py. Hover evidence uses node reference/capture-popover-hover.mjs,
SHADCN_KIND=hover/hover-controlled/hover-veto/hover-disabled/hover-modal with SHADCN_HOVER_CASE,
SHADCN_HOVER_DELAY and SHADCN_HOVER_CLOSE_DELAY, then python tools/compare_popover_hover.py.
The build links only pinned private Git gfx_ui/macros revisions. This checkpoint passed all 316
release tests, formatting, strict all-target release Clippy and the 28 real DX12 window scenarios.

Trigger popup kind, expanded state and the mounted popup relationship share the native
Dialog controller. The [trigger accessibility comparison](dialog.md#trigger-accessibility)
records the Chromium and DX12 checks for this component.

## Remaining completion gates

The entry remains in_progress. Clipping-ancestor hide beyond the viewport and late/unavailable anchor entry behavior; broader arbitrary render/attribute composition; touch, nested floating
interaction and complete motion/reduced-motion/DPR coverage are not yet proven. These are
remaining requirements, not compatibility exceptions or an accepted narrower success criterion.
The whole 64-component registry and actual App migration/legacy retirement remain unfinished.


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
