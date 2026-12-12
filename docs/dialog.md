# Dialog

All ten named parts now have native implementations: Dialog, DialogTrigger, DialogClose,
DialogContent, DialogPortal, DialogOverlay, DialogHeader, DialogFooter, DialogTitle and
DialogDescription. The Windows desktop path has passed the scope below. The implementation
uses renderer primitives directly and has no browser/React runtime.

## Native composition

Dialog is a zero-footprint native dynamic-slot owner. `context()` returns a weak, window-scoped
association usable by triggers elsewhere in that window. Cross-window binding is rejected.
`configure::<Body, _>` accepts theme, DialogState, DialogProps, DialogEvents and a typed body
factory. Every logical mount constructs a fresh DialogContent<Body>; callers retain explicitly
application-owned data in their own state. The factory configures a complete native form before
initial focus runs. Hover, focus, animation and chrome changes do not call that factory again.
Reconfiguration replaces the factory for the next mount and preserves the existing body/IDs.
Theme proxies and generated-close visibility remain live for the mounted content.

`Dialog::configure_with_layout` accepts `(DialogProps, DialogLayout)` for application chrome.
The next mounted popup can use a finite positive maximum width and finite nonnegative padding in
logical pixels. The width cap follows the viewport width minus 32px, with a lower bound of zero.
Horizontal padding fits the available width. Zero padding lets the body place dividers edge to edge.

`Dialog::configure_movable` takes the same layout and an application-owned
`StateCell<Option<(f32, f32)>>` for the preferred viewport-local top-left position in logical pixels.
Call `DialogContext::register_drag_handle` once in the body factory with a title region inside the
popup. Keep buttons and other independent controls outside that handle. `None` centers a popup
that fits. On a smaller viewport the displayed position is constrained to the available space.
An oversized panel starts at the viewport edge on that axis to keep its title reachable.
Resizing leaves the preference intact.

Native pointer capture updates the placement during a drag and publishes a changed position once
at successful release. Capture cancellation, a closing popup, or removal of the title discards
the transient placement. The popup translates in its existing presentation scope so the backdrop
stays viewport-sized and nested portals retain their native ordering. The existing entry/exit
transform composes with the placement and uses the same Motion timeline.

DialogContent, DialogHeader and DialogFooter accept typed static bodies as well as their default
dynamic hosts. Static Footer rows implement the DialogFooterBody marker; dynamic hosts supply
committed child order so an empty internal group never reserves an extra flex gap. A body can
use context.theme(), context.state() and configure_in on Title/Description for native associations.
The default Content has a dynamic `body()` handle; typed bodies remain ordinary native fields.

`DialogTrigger<Button>` and `DialogClose<Button>` render a shadcn Button. Use
`ButtonContent<W>` as the action for authored children inside that Button, or
`ButtonRender<W>` to make the caller's widget itself the focus, hit-test and accessibility
target. Dialog supplies the current disabled, expanded and popup state to each Button recipe.
The default render is DialogButton, a native unstyled button. Custom native views may implement
DialogAction. Trigger payload and expanded state are associated with the actual active trigger;
replacing/removing a registration retires only that registration. `close_events()` connects an
optional generated Footer close action.

### Action attributes

The action wrapper used to forward expansion to accessibility and the Button recipe
while leaving source selectors with the inner `button` slot or no slot. The fix binds
the part name and its live attributes on the same native root as the activation.
Only the active trigger exposes `data-popup-open`. Trigger and Close publish
`data-disabled` from their own disabled source. Rebinding retires the previous
controller and attribute observers. No frame callback or extra layout node is needed.

| Family | Trigger slot | Close or cancel slot | When the open trigger has `data-pressed` |
| --- | --- | --- | --- |
| Dialog | `dialog-trigger` | `dialog-close` | Never |
| Sheet | `sheet-trigger` | `sheet-close` | Never |
| Alert Dialog | `alert-dialog-trigger` | `alert-dialog-cancel` | Never |
| Drawer | `drawer-trigger` | `drawer-close` | Never |
| Popover | `popover-trigger` | No exported close part | Opened by press |
| Dropdown Menu | `dropdown-menu-trigger` | No exported close part | Always |

Dialog and Sheet also name their built-in X buttons. The optional Dialog Footer
button uses the primitive Close directly and retains its Button slot. Alert Dialog's
confirmation action has the separate `alert-dialog-action` slot.

`ButtonRenderProps::attributes` wins over these defaults. Other action adapters can
return their own live attribute source from `DialogAction::rendered_attributes`.
`Attributes::without("slot")` suppresses all lower slot declarations. Removing that
override restores the part name. These selector overrides leave focus, activation,
and the controller's actual open state intact.

`node reference/capture-popup-action-attributes.mjs` captures the pinned browser parts
under Nova and Vega in both color modes. The native regressions in
`src/dialog/action/tests/attributes.rs` read the same fixture and also test changing
the active trigger, moving an action between roots, and replacing render attributes.

All four built-in actions run the Dialog action after caller activation handlers,
regardless of registration order. A caller can suppress that action with
`prevent_component_action()`. `prevent_default()` independently governs a native form or link
default when the authored root has one. DialogButton previously accumulated actions across
configurations. The Button skin cleared earlier caller handlers and ran the action before
later handlers could cancel. Each configuration now replaces its own scoped action on the
same widget. This fixes both callback lifetime and cancellation order.

### Structural attributes

The panel, backdrop, header, footer, title and description publish the slot names of
their respective Dialog, Sheet or Alert Dialog recipe. Portal attributes belong to
the physical window surface. The logical attachment only controls placement and
has no portal slot. This prevents shared window layers from appearing as Dialogs
in structural selectors. Menu and Toast portals keep their own names, and internal
layers such as the Sidebar rail expose no extra slot.

Use the exported part names when declaring widget fields. Portal aliases, Alert Dialog's
overlay and Sheet's description now have distinct Rust specializations so their slots
are correct even when built independently. A function taking a concrete `DialogOverlay`,
for example, can no longer take an `AlertDialogOverlay` interchangeably.

`node reference/capture-popup-structure.mjs` records the pinned browser cases for Nova
and Vega in light and dark mode. The native checks in `src/popup_parts/tests/structure.rs`
cover live side and size changes and [Alert Dialog media placement](alert-dialog.md#authored-geometry-and-motion).
The structural index tracks changes to slots, presence, topology and group inputs.
Changes to unrelated attributes such as pressed or disabled leave the index valid.

## State and lifetime

DialogState::new sets managed initial open state. DialogState::controlled shares an application
open source; proposals notify without taking ownership. Open proposals preserve veto, errors,
retirement, same-value explicit publications, round trips and reentrant changes. Opening/closing
reasons are typed. Explicit payload publication from open_with_payload precedes its proposal,
matching the source handle contract. Context commands fail after the owning Root retires.

One retained native timeline uses the pinned 100ms CSS `ease` curve. Opacity and centered scale
change paint only. Closing releases focus/isolation boundaries at exit-start, keeps the current
content/focus through exit, then removes the actual subtree. The focused editor's caret animation
retires with that subtree; it is not retained in an invisible form cache. Reopening creates a new
uncontrolled input with its default value. Initial/final focus accept automatic, preserve/none,
explicit target and resolver policies. Resolver callbacks run without a live configuration borrow.
Initial resolvers run on focus entry/reentry and their resolved policy is retained for live scope-option
updates, so replacing events/chrome never repeats application callbacks. Final resolvers run at
actual popup unmount, not at exit-start.

A native touch opening with the default initial-focus policy focuses the popup itself. Mouse,
keyboard and accessibility openings focus the first tabbable control when present. Explicit targets,
preserved focus and custom resolvers take precedence. Scope entry waits for already queued body
children to finish mounting. This lets a nested native link take its authored place in the initial
Tab order and keeps later body updates from rerunning the entry policy.
When the popup mounts with child mutations pending, the owner reserves a coalesced frame callback
to resume entry after those children commit. The queue may drain before recording consumes the
current redraw signal, so retaining the callback keeps the entry step scheduled without further
user input. Scope activation and the existing Motion transition still run through popup preparation.

The trigger reads the device from the
matching native release, and the model carries it through the accepted opening. This fixes the
old path where touch used the same initial target as a mouse and focused the editor immediately.

prevent_unmount_on_close holds the completed exit for an externally owned closing animation;
context.unmount later removes it and emits close completion. Actual popup teardown clears managed
trigger ownership, even if an imperative unmount leaves logical open true; application-controlled
trigger IDs remain application-owned. If logical open stays true, the source remounts a fresh
form without emitting a second open completion; the native controller follows that contract.
A logically open cycle clears any previous/canceled closing deferral, matching the source render
synchronization. The official held-exit reference proves final-focus resolution is still zero before unmount and runs exactly once afterward.
Failed body construction rolls back native layout/metadata and exposes a failed state; closing
clears that state. A close accepted before a queued mount cannot present or initialize stale data.

## Scroll routing and lock ownership

The pinned Base Root's useScrollLock follows logical `open && modal === true`, independently of
whether Popup is mounting, exiting, held or being physically replaced. Native Dialog owns the
same document lock on its zero-footprint Root, releases at logical close/exit-start, and keeps
it across force-open content remounts. Modal changes reconcile live; TrapFocus and NonModal do
not lock the document. Failed construction/prepare does not leave an inaccessible document lock.
Actual Root retirement clears the registration in Scene. The cached desired value avoids repeated
registration work, and does not reconstruct the body or change layout.

DialogContent's passive full-window surface uses `ScrollParent::WindowRoot`. A portal's logical
parent remains its native owner, but is not a scrolling viewport around the window-painted popup.
Wheel/semantic remainders therefore bypass covered logical scrolling panels. Inner popup scrollers
still work; an exhausted axis reaches the document only when unlocked. The renderer implements
this route once for device input, explicit observers, semantic scrolling and reveal planning.
This fixes the ownership/routing cause, rather than intercepting scroll in a fixture-only scrim.

`SHADCN_DIALOG_SCROLL=1` adds real clipped/translated document and Popup viewports to the native
acceptance scene; this fixture plumbing is not an implementation of the pending ScrollArea port.
Modal, NonModal, TrapFocus, Held and ForceOpen cases test real native wheel input, inner boundaries,
nested lock composition, actual fresh remount state and unlock while a closing popup is retained.
Both native viewport roots install the actual `#[clip]` paint/hit wrapper as well as layout
Overflow::Clip. Layout overflow by itself is not a native paint clip: visual review caught content
painting below the Popup. A real screenshot regression failed first (245 vs 230 RGB on the same
blank background row) and passes with the hierarchy clip. The comparison uses two actual samples,
not a literal theme color. This corrects the test viewport's missing clip rather than changing
Dialog paint geometry or introducing a rendering workaround.
A deliberately scrollable logical-parent observer rejects leaked portal input. Per-step actual
semantic offsets and popup bounds are recorded in native-dialog-scroll-*.json; the matching pinned
official browser cases live in reference/capture-dialog-scroll.mjs and browser-dialog-scroll.json.
Programmatic boundary setup in the browser precedes real wheel input, so a gesture beginning at
an edge is tested independently of browser overshoot behavior. Native semantic/edge tests also
cover every physical lifetime phase, failed construction and live mode changes. The live native
and browser cases also change Modal -> NonModal -> TrapFocus -> Modal without closing the popup;
fixture setter controls stay inside the popup so they cannot accidentally test outside dismissal.
Run `node reference/compare-dialog-scroll.mjs` for the recorded evidence: five matched cases,
25 actual document/inner-offset pairs, equal open Popup bounds and equal completion/proposal
sequences. `cargo test --release --features dx12` passes 168 tests; formatting and strict all-target
release clippy pass. The original 24 behavior scenarios and all eight layout captures were rerun;
72 default boxes still match the official reference within 0.02 logical pixels.

## Windows desktop verification

`node reference/capture-dialog-action-parity.mjs` records Chromium's callback order and
accessible state. Run `dialog_action_parity` with `SHADCN_CAPTURE=1` and select
`SHADCN_DIALOG_ACTION_KIND` from the following table.

| Value | Browser surface | Native action |
| --- | --- | --- |
| `stock` | Plain button | `DialogButton` |
| `button` | shadcn Button with a text label | `Button` |
| `content` | shadcn Button with a child span | `ButtonContent` |
| `rendered` | Non-native div with `buttonVariants` and a child span | `ButtonRender` |

The four surfaces matched all 128 states across Nova and Vega in light and dark modes.
Each run replaces the trigger and close configurations. The two composed Buttons register
the render callback before configuration and the cancellation handler afterwards. Clicking
the caption tests descendant activation. The checks cover pointer and keyboard vetoes, Enter,
Space press and release, reopening, focus return, accessible roles and the popup relation.

Set `SHADCN_DIALOG_CUSTOM_STYLE=1` with `button`, `content` or `rendered` to share
one [application style](button-style.md#sharing-a-style-across-composed-buttons)
between the trigger and close action. These twelve profiles exercise the same eight
states with an explicit height and padding. Only the expanded trigger changes color.
The browser records both computed colors and screenshot pixels. When the popup is open
its backdrop shades and blurs the trigger, so the native comparison samples both
engines at the same point inside the left padding. Each sample checks the full height
and allows at most two levels of difference per RGB channel.

The fixture records a separate browser-only `stacked` case. Both Base Button and Dialog
install non-native keyboard handlers on the same div. In all four profiles, an accepted
Enter open, Space release to reopen and Enter close each requested the change twice.
Pointer activation and vetoes ran once. Native controls use one keyboard owner per root.
The 32 browser-only observations are excluded from the native comparisons.

`examples/dialogs.rs` is the real native Root/Trigger/Close acceptance window. Its eight Nova/Vega,
light/dark, wide/narrow cases exercise first-tabbable entry without a fixture focus override,
Tab wrapping, nested Escape and trigger restoration, input editing, actual unmount, fresh input
identity/defaults, physical backdrop dismissal and ordered completion callbacks.
`SHADCN_DIALOG_KIND=held` separately verifies
manual unmount and final-focus timing through a real scoped command, without sending a pointer
through the retained scrim. Global idle is awaited only after real closing, when no caret remains.

Run with SHADCN_CAPTURE=1 and optional SHADCN_STYLE=vega, SHADCN_MODE=dark,
SHADCN_NARROW=1. The visual-only `examples/dialog_parts.rs` remains independent evidence for
standalone parts. Saved evidence lives in docs/screenshots. Run
`node reference/compare-dialogs.mjs docs/screenshots native-dialogs` for the Root window and
`node reference/compare-dialogs.mjs` for standalone parts. Both compare 72 official boxes across
eight captures, within 0.02 logical pixels; this does not prove identical font antialiasing.

The separate scenario module also runs the controlled, reentrant, veto, nonmodal, trap,
no-outside, trap-no-outside, nonmodal-no-outside, no-close, footer-close, no-initial, initial-target,
no-final, final-target and force-open cases. All 17 scenarios (including modal and held) have real
native acceptance. Rejected closes stay mounted; controlled/reentrant proposals never mount;
explicit focus targets and suppression follow the official browser. Force-open proves fresh input
identity/defaults and the source completion sequence [true, false, false] after the later Escape.
JSON metadata evidence is saved as docs/screenshots/native-dialog-case-*.json.

Non-modal keyboard order is projected after the actual trigger, independently of the controller's
layout position. The pinned browser keeps direct programmatic external focus and backward Tab to
the trigger; its forward Portal guard requests focus-out closing. Native dismissal uses typed focus
origin/direction to match that distinction. A veto or disable_pointer_dismissal leaves the popup
open, and enabling that source while open updates the scope without rerunning initial focus.
Seven more real-window cases cover these paths, for 24 native scenarios in total.

The active scope cache compares the complete derived options (mode, dismissal, trigger/Tab anchor
and resolved entry policy). Generation-only/chrome updates need no scope work; live source changes
cannot leave the old dismissal policy installed. No render-time focus polling, hidden guard widgets,
body reconstruction or repeated initial-focus callbacks implement this behavior.

The locked Windows version passed eight real touch profiles across Nova and Vega, light and dark.
Its 44 focus states match the pinned Chromium touch cases, including initial focus, Tab into the
editor, nested opening, Escape restoration, explicit focus and reopening through UI Automation.
The browser replay also covers eight mouse profiles. Build the native example and run
`pwsh -File tools/capture_dialog_touch.ps1 -Executable` with its executable path. Run
`node reference/capture-dialog-touch.mjs` for the browser side. [Dialog touch receipt](dialog-touch.json)

The current desktop replay passed all 24 policy and lifecycle scenarios. The eight full Dialog
layouts and eight standalone part layouts matched 144 measured boxes within 0.02 logical pixels.
The five scrolling cases matched 25 actual offset pairs and equal open Popup bounds.

## Remaining differences

Advanced mode and focus-policy replacement, focused-target removal, rapid reopening, broader
controlled-trigger and payload matrices, pre-Root handles, additional combinations of custom
render elements and empty content, inherited rich content, touch gestures beyond the covered
paths, other platforms and cross-platform font rasterization remain outside this desktop acceptance.


Sheet reuses this native controller rather than duplicating its focus, proposal or mount state.
The private presentation seam leaves Dialog's 100ms centered animation intact while Sheet samples
its own 200ms popup / 150ms backdrop and edge geometry. See [Sheet](sheet.md). Recipe-specific
layout/paint now lives separately from the shared content host; this does not introduce a browser
runtime or a dependency on the legacy component library.


## Window-retirement lease

The shared centered/anchored popup root retires through a scope drop lease. Native node removal
invokes unmount hooks, while a whole window or canceled candidate can only drop them. Relying on
invocation alone kept a retained root's context and unopened application factory alive after its
window was destroyed. `tests/popup_lifetimes.rs` first failed on both behaviors and covers the root
cause fix for Dialog and its anchored adapters. This is shared lifetime cleanup, not a Select-only
workaround or an extra renderer/window cache.

## Trigger accessibility

Dialog, Alert Dialog, Sheet, and Popover use the same trigger relationship. The previous trigger
already published popup kind and expanded state, but left its controls relation empty. The
native relation now reads the live popup identity and active trigger from the window-local
controller. The only registered trigger can control an open popup without an active owner,
independently of its expanded state. With multiple registered triggers, the active owner gets
the relation. Closing clears it even while the exit animation retains the popup. A reopened
popup publishes its new element identity, and a retired controller releases its target.

The shared Chromium assertions in `reference/popup-trigger.mjs` check the raw relation and
resolve the declared target to the actual popup. The native DX12 scenes check the published
relationship in nonmodal Dialog and Popover, including switching to a second trigger while
keeping the same popup. A Popover with no Close part keeps its trigger in the native focus
domain even when its modal setting consumes outside clicks. Modal Dialog, Alert Dialog, and
Sheet keep their outer trigger outside
the active native accessibility tree while open and expose it again after close. The retained
native regression covers two triggers, an unowned open, and the sole-trigger fallback after
forced unmount and remount.

Windows exposes an expanded-state trigger through ExpandCollapsePattern.
The trigger previously published the state without the matching action,
so the platform's Expand request did not open the dialog. The trigger now
publishes the actionable state with the same live source. Expand and
Collapse follow the existing native activation path, including disabled,
cancellation and controlled-open policy. The semantic trigger regression
and the CommandDialog window replay cover the state and the action.

## Default native action scope — 2026-11-04

Default DialogButton actions now resolve their own native FieldSet ancestry, as
actions composed through Button already did. This does not make the logical Dialog
Root disabled or complete the separate physical portal-boundary audit. See
[native pressable scopes](native-pressables-fieldset.md) for scope and focus evidence.

## Physical portal scope and content-only pointer targeting — 2026-11-04

The default DialogPortal severs HTML FieldSet ancestry while retaining logical
contexts. Its viewport carrier positions and renders the content but no longer
acts as an implicit full-window pointer surface. Actual content, nested portals
and explicit backdrops determine hits. See [portal scopes](portal-fieldset.md)
for failed-first hit regressions, native input ownership and current acceptance limits.

`DialogTrigger<Button, P>::configure_with_style` passes an application ButtonStyle
through the same trigger transaction. Managed expanded/disabled state, payload,
activation cancellation and native focus stay on the original root. See
[Button styles in popup triggers](button-style.md#button-styles-in-popup-triggers).

## Default native button caption alignment — 2026-11-09

The unstyled DialogButton translates the default HTML button's centered caption, including when
an application authors a fixed width. Its former flex-start placement silently exposed a different
default in Tooltip and other native action aliases. The shared action now declares justify-center;
a later explicit caller alignment remains authoritative. A failed-first public layout regression
checks horizontal/vertical centering and the caller override. This fixes the default action recipe,
not Tooltip's anchoring math, and adds no wrapper or layout-engine adjustment. Complete browser
UA focus-outline raster equivalence remains a separate open generic-action acceptance gate.
