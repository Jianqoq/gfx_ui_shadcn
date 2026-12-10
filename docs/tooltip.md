# Tooltip

Tooltip implements all four exported parts from the pinned shadcn Base source
and Base UI 1.6.0. Tooltip, TooltipTrigger, TooltipProvider and TooltipContent
passed the Windows desktop matrix below.

## Native content and composition

TooltipContent owns a real native portal, an arbitrary retained body and a decorative 10px arrow.
It defaults to top/center with a 4px offset. Content uses the source foreground/background colors,
12px/16px inherited text, 12px horizontal and 6px vertical padding, 6px child gap, 320px maximum
width and 0.8 times the base radius. Its generic native focus target is not a Tab stop. The pinned
source does not assign role=tooltip or default expanded/has-popup/described-by metadata; the
native part must not invent those attributes or steal focus. The arrow is semantically excluded.

An authored native body represents the source child fragment. The default row/center/6px-gap
rules therefore also apply to that body, with explicit authored styles still able to override
them. An actual two-span browser fixture caught the previous missing 6px child gap before the fix.
Theme, anchor, viewport, position and direction changes retain the same body and its local state.
Invalid positions and foreign or retired owners are rejected before replacing working bindings.

## Shared anchored geometry

PopoverContent and TooltipContent share one retained AnchoredLayout. It owns measurement,
validated geometry, projected bounds and paint transforms; component-specific skin and arrow
paint remain in their native surfaces. It does not rebuild the body or shape text on pointer
movement. Logical DirectionProvider and inherited CSS layout direction are distinct source
inputs. Physical and logical side selection must not silently conflate them.

The pure translation of Floating UI 1.8 accepts actual arrow dimensions and integer positioner
client dimensions separately from its fractional measured box. Browser Math.round behavior fits
only the translated position to the current physical-pixel scale, including negative half ties;
content dimensions remain fractional. Core's read-only BuildContext/SceneCtx scale getter provides
the monitor scale, independently of a component's local affine transform. The original 3,888
zero-arrow cases and 10,368 independent visible-arrow cases match the pinned official middleware.

The source arrow is positioned against Positioner, not Popup's bordered client box. Native arrow
projection subtracts its measured child origin before applying the source position/rotation.
A failed-first real-world-bounds regression caught a 2px error with an authored 2px Popup border;
matching only middleware offsets or transform origins would not have detected that error. This
corrects the coordinate conversion rather than adding a border-specific offset or changing Taffy.

## Ancestor clipping

The hosted Tooltip observes its active trigger's ancestor clip in window coordinates and
publishes `Placement::anchor_hidden`, equivalent to the source Positioner's
`data-anchor-hidden`. An already positioned popup keeps its paint and existing pointer policy as
the clip changes. A standalone TooltipContent still uses its own anchor availability policy.
The native Root's explicit viewport override still controls availability at that viewport's
edges independently of ancestor clipping.

Clipping is evaluated on the reference used for positioning. In keyboard and untracked paths
that is the trigger rectangle. X and Y tracking project it to a line, and Both projects it to a
point. A line or point touching a clip edge is hidden. A point strictly inside the clip can be
visible even when the physical trigger is entirely outside. The status update reuses placement
and preserves popup identity when only the clipping ancestor moves.

The Chromium fixture checks ordinary and keyboard openings, all cursor axes, exact clip edges,
restoration, and pointer movement with a wholly clipped trigger. Twenty Windows DX12 windows
match all 160 placement-side and clipping states, with a maximum popup geometry difference of
0.01171875 logical px. Each window also reproduces the browser's pointer eligibility with a real
click. The prior 16 cursor-tracking sequences still match all 112 states.
[Browser fixture](../tests/fixtures/tooltip-clipping-browser.json)

```powershell
node reference/capture-tooltip-clipping.mjs
cargo build --release --locked --features dx12 --example tooltip_clipping
# SHADCN_CAPTURE=1; SHADCN_STYLE=nova|vega; SHADCN_MODE=light|dark
# SHADCN_CLIP_CASE=none|x|y|both|keyboard
```

## Evidence

- tests/tooltip_content.rs exercises all 16 source layout scenes, live flipping, independent
  logical/layout directions, retained bodies, invalid rebinding, owner retirement and composition.
- src/tooltip/content/tests.rs compares actual world arrow bounds for six independent browser
  cases, with and without authored borders. The shared geometry tests cover both source oracles.
- Sixteen actual native windows and 16 pinned browser captures cover Nova/Vega, light/dark,
  logical LTR/RTL and CSS-flow LTR/RTL. 864 exposed boxes differ by at most 0.007812 logical px.
  All 288 decorative arrows remain absent from native semantics; five opaque center samples per
  arrow match source paint within 2 RGB units. This is not a claim of pixel-identical silhouettes.
- Seven actual Popover interaction sequences and 64 boxes still match after sharing geometry;
  maximum translation difference is 0.004883px. Its foreign/retired-owner regression fixes the
  earlier unguarded rebinding at the common owner seam.

Run cargo test --release --features dx12 -- --test-threads=1, build/run the tooltip_contents
example with SHADCN_CAPTURE=1 for all SHADCN_STYLE=nova/vega, SHADCN_MODE=light/dark,
SHADCN_RTL=0/1 and SHADCN_FLOW=ltr/rtl combinations, then tools/compare_tooltip_content.py.
The Content-only checkpoint passed 355 Release checks, formatting and strict all-target Release
Clippy; Root/Trigger/Provider acceptance adds the interaction gates below.
The independent source fixtures come from node reference/capture-tooltips.mjs and
node reference/anchored-arrow-cases.mjs, using installed immutable official code.

## Native Root, Trigger and Provider

Tooltip owns a lazy native popup factory and independent open, trigger, payload and disabled
sources. Controlled sources remain caller-owned; change proposals retain the shared cancellation,
revision and reentrant replacement guards. A later controlled open claims its sole registered
trigger and forwards its payload. A closed default trigger is not a completed unmount and must
survive until its first open. Foreign or retired contexts cannot replace working inputs.

Trigger aliases the caller's actual action root. It adds no nested button, input box or layout
node. Tooltip-disabled and action-disabled are distinct: a disabled Tooltip leaves its ordinary
button available. Native focus-visible, hover/rest, blur, mouse-down and activation paths preserve
source reasons, including repeated false proposals. A hover-open followed by press in the same
input can close before the queued portal first mounts. Logical reference ownership therefore
starts at accepted open, independently of physical popup existence.

Focus-opened Tooltip content can still close when the pointer leaves. Popup pointer eligibility
is a stable live source: disableHoverablePopup excludes the actual portal hit path while retaining
paint, text and the generic focus target. Pointer entry into such a popup cannot cancel the close
delay. Neither normal nor hover-open Tooltip acquires a modal focus trap or document scroll lock.

For mouse outside dismissal, the pinned sloppy policy observes pointerdown and compatibility
mousedown before target activation. If the first proposal leaves a controlled or canceled Tooltip
open, the second remains observable. Native dismissal preserves both logical phases; an accepted
uncontrolled close or reentrant root replacement prevents a stale second proposal. The external
controlled-open browser/native edge caught the former single Click-stage delivery.

Native focus/blur/mouse-down handler lifetime markers let an alias restore only handlers its
actual action render retired. Existing live handlers read one current-link slot; preparation does
not accumulate subscriptions. Core exposes these read-only markers from the existing HandlerScope
contract, without introducing a component-specific input dispatcher.

Provider is a nonvisual alias of the authored native root. It uses the same typed window-local
logical-context mechanism as DirectionProvider, including logical portal ancestry, nested scopes,
same-root aliases and reparenting. Distinct context value types cannot shadow each other. Source
publications update retained cells without remounting descendants or walking the tree per frame.

The shadcn provider defaults are delay=0ms, closeDelay=0ms and timeout=400ms. Without a provider,
Trigger uses the Base 600ms hover rest. A provider's initial zero delay and its active instant phase
follow the source precedence over trigger delay. Opening another member closes the previous one
with reason=none and skips motion. Ordinary enter/exit uses the source 150ms ease transition.

One owner-scoped native timer manages provider grace. Clearing an already closed trigger must
not restart that grace; changing only delay/closeDelay must not restart it either. A retired closed
member keeps grace identity without retaining a callback into its old root. Switching members,
retiring the provider and replacing pending work cancel their exact owned resources.

Active-trigger unregister defers a reason=none close until native preparation. This allows a
same-input replacement registration before deciding that the reference is lost. Canceling that
proposal preserves ownership; a controlled open value remains external; unchanged topology does
not emit the same missing-reference proposal on every frame. This translates the source deferred
registration check rather than synchronously closing from a destructor.

## Retained root reconfiguration

Both Tooltip and Popover keep stable root-owned position, optional viewport and CSS-flow cells.
New configure calls rebind those outputs, so an already mounted body follows the new geometry
without invoking its factory again. Removing a viewport override restores the current native
window viewport, including future resize. Invalid, foreign and retired-owner configurations fail
before clearing working subscriptions. Old input sources retire on replacement or root removal.
This fixes the former factory-only update, which silently applied settings only on the next open.

Public standalone Content configuration remains independent of the hosted Root interface. The
shared internal optional-viewport input does not add a second public clipping or direction API.

## Interaction verification

Public tests/tooltip.rs covers laziness and retained bodies, disabled versus action availability,
controlled opening and payload, owner/delay validation, real portal pointer eligibility, provider
peer-close behavior, initial presets, retained root geometry and active-reference teardown.
Internal provider tests exercise exact grace deadlines, source replacement and retired members.
Shared scoped-context tests cover type/window isolation and retained scope retirement.

reference/capture-tooltips.mjs records seven independent source sequences and four palette layouts.
reference/capture-tooltip-edges.mjs records focus/hover, non-hoverable popup close delay and external
controlled-open sequences. examples/tooltips.rs executes real native pointer/keyboard/focus input;
its barriers wait for actual presentation phases rather than consuming provider grace by waiting
for every future timer to become idle. tools/compare_tooltips.py compares complete event, focus
and visibility readings, plus the exposed layout boxes. These are separate from the sixteen
standalone Content captures and their arrow-paint checks.

Reproduce source captures with the two scripts above. Build examples with --release --features
dx12. Run tooltips with SHADCN_CAPTURE=1 for nova/vega and light/dark, then nova/light kinds
veto, controlled and keepOnClick. SHADCN_EDGE=focus-hover/no-hover-popup/controlled-open selects
the extra edge cases; controlled-open also uses SHADCN_KIND=controlled. Use the comparison tool
after all actual native captures exist. Reference fixtures always come from pinned official code.

## Windows desktop acceptance

The current DX12 build passed 42 actual windows. The 16 Content windows cover
both styles, both color modes and independent logical and CSS flow directions.
Their 864 boxes match within 0.007813 logical px. All 288 decorative arrows
remain outside the semantic tree, and all 1,440 sampled arrow pixels match
within two RGB units.

Ten Trigger and Provider sequences match 87 visibility, focus and callback
readings and 28 geometry boxes. The 16 cursor-tracking windows match 112
states, 224 geometry boxes and retained popup identity. Current Chromium
reproduced all six pinned layout, interaction, cursor, composition and
client-box fixtures.

[Current evidence](screenshots/tooltip-windows/evidence.json) ·
[Native RTL layout](screenshots/tooltip-windows/native-tooltips-vega-dark-rtl-rtl.png) ·
[Chromium RTL layout](screenshots/tooltip-windows/browser-tooltips-vega-dark-rtl-rtl.png)

## Further fidelity coverage

Cursor tracking with touch or pen, nested hover, more custom render and handle
compositions, unavailable anchors,
additional motion and DPI profiles and full raster comparisons retain
separate verification needs.


## Root interaction capture evidence

Fifty-four actual DX12 windows passed for this implementation: seven Tooltip main input scenes,
three Tooltip edges, sixteen Content layouts, seven Popover baselines, nine Popover hover cases
and twelve Dialog/Sheet/AlertDialog baseline windows across Nova/Vega and light/dark.

The native/source Tooltip comparison matches all 87 complete readings across the ten input
sequences. Twenty-eight exposed input-layout boxes differ by at most 0.013672 logical px.
The sixteen standalone Content scenes still match 864 boxes within 0.007812px and 288 decorative
arrows; Popover still matches all seven event sequences and 64 boxes within 0.004883px. All nine
source/native Popover hover records match events, completion, focus and action counts.

Root input images and native state records are retained in docs/screenshots. Re-running
python tools/compare_tooltips.py docs/screenshots uses those promoted records with independent
source fixtures. These measured scenes do not close the remaining full-fidelity gates above.


The Root/Trigger/Provider implementation passed all 384 Release checks across 40 suites,
cargo fmt --check and strict --all-targets Release Clippy with -D warnings. The source export
checker and its four own tests still confirm the immutable 64-component/387-runtime-export
contract. Native presence and these specific captures leave the entry in_progress.


Tooltip now shares its direct trigger input owner with native HoverCard. Passive focus observers
preserve the authored action's input capabilities; immutable focus provenance skips modality-only
notifications without suppressing the control's own focus cue. An unaccepted open still uses the
source close delay for its later reference-leave proposal; an expired close can notify while raw
open remains false. The existing Tooltip window and semantic scenarios regress these shared
changes. HoverCard-specific entry/focus delay remains independent of Tooltip's provider rest.

## Cursor-reference positioning

The native Root accepts TooltipCursorAxis::None/X/Y/Both and an optional live
track_cursor_axis_source, matching pinned Base UI 1.6.0 trackCursorAxis. Tracking projects the
same source positioning reference used by the shared anchored geometry: X keeps the actual
trigger's Y/height, Y keeps its X/width, and Both uses a zero-size client point. The real
registered trigger geometry is never overwritten, so hover eligibility and corridor geometry
continue to describe the actual control.

Cursor movement updates retained positioning cells and paint transforms; it does not invoke a
body factory, add a layout wrapper, load data or shape text again. The existing owner-scoped
PointerObserver supplies native mouse coordinates. The default None observer is disabled.
The pointer observer and source subscriptions retire with their real native owners.

Keyboard-opened popups keep their actual trigger reference when the pointer later enters.
Entering an interactive popup suspends tracking until the pointer returns to a trigger.
Disabling tracking while open locks the DOM reference until that physical popup unmounts, as
the official useClientPoint initialRef does; re-enabling alone must not jump it to the cursor.
Both disables the actual portal pointer hit path but does not remove its source generic focus
target. The source Positioner implements this with pointer-events:none, not an inert attribute.
Tracking uses the source instant transition policy through the existing shared motion inputs.

Independent reference/tooltip-cursor.tsx and capture-tooltip-cursor.mjs exercise the installed
official components, not a copied geometry formula. examples/tooltip_cursor.rs exercises real
native window pointer/keyboard input against those recorded states. Complete touch/pen,
motion/DPR and broad source/native composition acceptance still remain separate full-fidelity gates.

The rejected-configuration regression first failed when an invalid public Content configuration
retired an existing cursor projection before validation. Owner/position validation now precedes
retirement; invalid or foreign configuration leaves the previous working reference subscribed.
This fixes replacement ordering at the actual ownership seam, rather than retrying on later input.

Default action captions now center in an authored fixed width, matching the default HTML button
rather than relying on a fixture-local justify override. A failed-first public layout regression
also proves that an explicit later caller alignment still wins. The browser cursor fixture
asserts the actual default text-align. Browser Portal theme variables/classes live on body as
well as the authored main, so the reference popup receives its real Nova/Vega light/dark recipe.
These captures verify cursor geometry and input retention, not complete default UA focus-outline
raster parity; that generic action paint gate remains open.

### Verified cursor checkpoint

The frozen matching Git graph passes 1,377 Release tests/129 suites (five existing ignores),
documentation, formatting and strict workspace all-target Release Clippy. The independent
source-installed consumer compiles and runs. Seven cursor semantic/edge tests, the public real
portal-hit/body-retention test and the failed-first default action alignment regression pass.
All 53 Python evidence tests and eight Node source-integrity tests pass.

Sixteen actual native windows match the pinned official Nova/Vega light/dark capture through
112 states and 224 trigger/popup boxes, with maximum difference 0.01171875px. Each window also
asserts retained popup identity across the live geometry/axis changes. Pointer movement,
layout change, tracking disable/restore and keyboard-opened hover are real native inputs.
The post-Clippy executable hash is recorded in every native run receipt.

[Cursor evidence](screenshots/tooltip-cursor-native.json) binds 1,987 frozen inputs, the actual
executable, terminal checks and 49 source/native screenshot/JSON files. It preserves the separate
touch/pen, clipping, complete handle/render, DPR, motion and UA-focus/raster gates. Five of 64
official components remain formally verified; this is not complete Tooltip or full-port parity.

### Default native action focus checkpoint

Default DialogButton actions now paint the source's independent two-stroke auto outline without
replacing authored shadows/rings. The renderer resolves inherited/minimum radii at paint time.
Same-owner pointer clicks retain keyboard focus-visible; real pointer transfers still start
pointer modality. Four actual windows match 36 official states, 36 button boxes and 576 solid
outline samples. Maximum box delta is zero, solid-channel delta is 1/255 and maximum corner mean
channel delta is 0.102077/255. This closes that default-action paint subset, not custom-border,
arbitrary-DPR, touch/pen, full Tooltip or glyph-raster parity.

The final graph passes 1,379 Release tests/129 suites (five existing ignores), independent source
installation/consumer compile-run, documentation, formatting and strict workspace all-target
Release Clippy. Sixteen existing native cursor windows still match 112 states/224 boxes within
0.01171875px and assert retained popup identity. [Focus evidence](screenshots/native-action-focus-native.json)
binds all 1,996 inputs, both post-Clippy executables, actual captures and validation logs.

## Calculated position offsets

The shared native positioner accepts separate measured side and alignment callbacks through
`TooltipProps::offsets` and `TooltipContentProps::offsets`. See the
[calculated placement contract and usage](popover.md#calculated-position-offsets).
