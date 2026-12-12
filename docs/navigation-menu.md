# Navigation Menu

The Rust module follows the pinned shadcn Base wrapper. Build a typed
`NavigationMenu<T, W>` with a `NavigationMenuList` and item bodies. The root includes one
`NavigationMenuPositioner`. Give each trigger a typed item context and register its
`NavigationMenuContent` factory with `positioner_mut().mount_content`. The last argument
receives the configured content and its link scope. Set `keep_mounted` for panels that
retain the same widget instances while hidden.

A `NavigationMenuLink` publishes the destination through native link semantics and
passes it to the host's routing callback. The host owns navigation. The stock link leaves
the popup open. `close_on_click` requests closure after the routing callback. The
`navigation_menu_trigger_style()` recipe can also style a direct link. Both action widgets
accept typed widget bodies and expose their native style roots. See the real native
[example](../examples/navigation_menu/scene.rs).

## Invariants

- The committed typed value controls expansion, the shared popup and its active content.
  Canceling a proposal preserves the prior value. Host callbacks may commit a controlled
  value synchronously or later. Reentrant proposals take precedence over older requests.
- First hover waits for a 50 ms rest. Entering another enabled trigger while open
  transfers immediately. The source's safe polygon and close delay cover the gap to
  the popup. A click during the 500 ms window after a hover open preserves it.
- The original list order determines both sequential Tab and arrow navigation.
  Arrows skip unavailable entries. The outer List stops at either end along its
  configured axis. Each Content cycles in both axes within its own group. With only
  one available action, an arrow leaves focus alone. Disabled triggers retain
  a sequential Tab stop, full text contrast and focus styling, matching the
  browser's aria-disabled button. The opening arrow focuses the first popup link. The
  nonmodal portal inserts its Tab order immediately after the current trigger. Escape
  restores the trigger when focus was inside. Outside presses reach their own targets.
- A nested list participates in its enclosing keyboard group. The nested Content owns
  a separate group when its own popup opens. The root uses a generic container for nested
  menus and keeps navigation landmark semantics for outer roots. Independently typed
  menus share logical, window-local ancestry across portals.
- Shift, Control, Alt and Meta suppress movement between actions. A top-level
  trigger handles its opening arrow before the group checks modifiers, so
  Shift+ArrowDown still opens a horizontal menu. Shift+Tab follows sequential order.
- A nested link configured to close runs the routing callback, then requests closure
  inside out. The same cancelable link request reaches each ancestor until one rejects it.
  Escape closes the innermost popup. Focus returns to the trigger of the outermost menu
  that committed its closure and contained the focus.
- A selection handoff retains the outgoing panel until its successor is committed.
  The active panel supplies the intrinsic size. Departing panels can paint through
  Motion but are removed from pointer, keyboard and accessibility navigation.
- The popup uses a 350 ms size and entry transition, 300 ms position and chevron transitions
  and 150 ms exit. A resize uses fresh geometry immediately. Fractional anchor alignment
  stays in layout coordinates. Measurement, viewport clipping and the animated chrome
  are independent so the displayed width cannot feed back into the target measurement.
- Source padding and inherited block layout keep the link background full-width.
  Trigger alignment stays on the action itself. Popup ring and shadows are a single
  ordered shadow stack, so later shadows cannot replace the border. The indicator is decorative.
- The decorative indicator keeps its 8px rotated square, only the top-left corner rounded
  to 0.6 times the theme radius, and the source's two visible shadow-md layers. Relative
  top:60% is ordinary Taffy layout against the containing height, including caller height
  changes; no measured-height state or layout hook is required. The root's default child
  clip is an authored, live property and callers can replace it without configure resetting it.
  This fixes the prior all-corner 2px tip and missing source shadow stack at their declarations.
  Correct large corner arcs also require the SDK/backend CSS geometry fix.

## Verification

Run `node reference/capture-navigation-menu.mjs` and build the `navigation_menu` example
with `cargo build --release --locked --features dx12 --example navigation_menu`. Set
`SHADCN_CAPTURE=1`, with `SHADCN_STYLE`, `SHADCN_MODE`, `SHADCN_DIRECTION`,
`SHADCN_ORIENTATION` and `SHADCN_EDGE` to select a scene. `SHADCN_ANIMATE=1` runs
the native scenario with the normal Motion path. Compare captures with
`python tools/compare_navigation_menu.py`. Add `--freeze` to archive them.

The 16-scene matrix matches 516 interaction states and 8,048 element bounds, with
a maximum difference of 0.02441 logical pixels. It covers Nova and Vega in both
palettes, horizontal and vertical keyboard behavior, RTL key direction,
collision at the right edge, pointer handoffs, the hover
corridor, link activation and changing content width. The early hover sample compares
behavior while the browser is still animating. The remaining geometry samples are settled.
[Native and browser evidence](navigation-menu-native.json)

## Keyboard boundaries

The old key binding discarded modifiers and the focus code stopped at both ends
of every action list. Base UI sets `loopFocus={false}` only on the outer List.
Content keeps the default loop. The native handler now forwards modifiers and
chooses the boundary rule from the enclosing keyboard group. Looking only at the
focused widget would misclassify a nested trigger inside the parent Content.

The ordinary comparison exercises modified arrows, opening with Shift held,
and movement across both ends of a three-link panel. The nested comparison
crosses the parent panel's boundaries, opens the child and cycles within it,
then checks Escape and link dismissal. The Release tests cover a group with
zero or one action and both orientations of the outer List.

Chrome 158.0.8127.108 and Windows DX12 agreed on all 168 additional steps
across the two comparisons. The four horizontal LTR scenes also passed with
Motion enabled, covering 136 interaction states and 2,124 bounds. The controlled
entry and scoped direction scenarios passed in both engines.

## Nested menus

The original native model scoped its keyboard members and link closures to one typed root.
That prevented roving from crossing a nested List and ended close-on-click at the inner
root. Runtime ownership now follows the logical widget tree. Weak, window-local registrations
track the actual roots, groups and actions. Arrow navigation looks up the affected composite
on demand, and inactive and independent popup groups are pruned. No application callback or
value type needs to know about the enclosing menu.

Items now follow the source's block layout. A regular link fills a stretched item, while the
trigger recipe retains its intrinsic width. The panel's source scope supplies link radius,
foreground and focus styling to direct links inside a nested list as well as to immediate
panel children. The native regression catches the former intrinsic-width link.

Each queued panel removal owns its descendants. When both menus exit together, the parent
marks its panel as retiring before the child's layout runs. The child leaves teardown to that
native transaction. A retained or still-open parent lets the child retire its own popup.
This prevents rejected mutations from being left behind in a destroyed dynamic host.

Run `node reference/capture-navigation-menu-nested.mjs`, build the Release
`navigation_menu_nested` example with the DX12 backend, then run
`python tools/compare_navigation_menu_nested.py --exe <absolute executable path>`.
The fixture covers nested keyboard handoff, keeping a popup open, Escape, reopening,
and accepting or canceling the link closure at each level.

Six Windows DX12 scenes and their Chromium counterparts covered 72 states and
717 element bounds. Expansion and events matched in all states. The maximum
geometry difference was 0.00684 logical pixels. The focused Settings link
matched inside and outside its bounds.
[Nested verification evidence](screenshots/navigation-menu-nested/evidence.json)

Chromium returned focus to the document in two of the four uncanceled closures
when both animated popups unmounted together. Windows consistently restored the
outer trigger. When either request is canceled, both implementations keep focus
on the corresponding surviving control.
Raw Base UI composition without the shadcn Positioner, nesting inside other floating
component types, touch, non-Windows backends and full per-frame raster equivalence are
outside this desktop acceptance scope.

## Nested direction providers

The horizontal list uses the direction at its own composite root. A vertical trigger
uses its local direction for the opening key. Each popup panel uses the direction
authored at its item, preserving that context when the shared Positioner mounts the
panel. Arrows in one composite stay within that list or panel. An explicit provider on
the panel or within its body can override the inherited direction for its scope.

These rules fix two causes of incorrect arrow handling. The menu previously routed
all keys using one root-level direction, and moving Content to its popup dropped the
item's context. The popup now subscribes to the live source item reading while its
candidate subtree is being built. The candidate can read the committed source without
mutating it, and subscriptions retire with the panel. Context updates preserve native
node identity and visual layout direction.

Run the pinned browser checks with
`node reference/capture-navigation-menu.mjs --scoped-direction`. For the release
example, set `SHADCN_CAPTURE=1`, `SHADCN_NAVIGATION_DIRECTION_SCOPES=1`, and
`SHADCN_DIRECTION=ltr`. Run horizontal and vertical scenes across the four style and
palette combinations. The scenarios assert list movement, local open keys, movement
inside the portaled content, Escape focus restoration and live changes to the trigger
direction. The Release integration test also keeps a panel mounted while changing its
item direction and checks an explicit nested reset without replacing nodes.

All eight native DX12 and eight Chromium direction scenes passed.
The separate browser direction fixture preserves the byte-pinned Indicator scene
for reproducing earlier measurements.

## Indicator acceptance

`node reference/capture-navigation-indicator.mjs` collects 72 official browser states:
Nova/Vega, light/dark, seven radii, two additional heights, and both closed/open
states. Release tests compare the authored corners, dimensions and relative geometry
against these readings. Separate regressions cover the two-layer shadow, theme
rebinding, live caller clipping and height edits including zero and restoration.

Build the ordinary native example and run
`python tools/capture_navigation_indicator.py --exe <absolute navigation_menu.exe path>`.
It captures all 36 profile windows, both screenshot states and each full interaction
journal, checking source and executable identity. The indicator remains absent from
accessibility semantics during capture. Raster parity and the broader Navigation
Menu acceptance gaps above remain open until independently reviewed.

The current indicator checkpoint passed 1410 Release tests, strict workspace/all-target
Clippy, 67 evidence tests, eight reference integrity tests and the 387-export audit.
The 36 profile windows produced 72 indicator screenshots. The broader 20-scene
navigation regression matched 472 states and 7,052 boxes, with a maximum 0.02441px
difference. [Immutable raw evidence](screenshots/navigation-indicator/evidence.json)
includes input and executable hashes, the browser oracle, native journals and screenshots.
[Enlarged closed-state comparison](screenshots/navigation-indicator/comparison.png)
shows the corrected source radius and clipping; interpolation and shadow differences
remain a raster review item, not a completed full-component parity claim.

Full browser and native journals are stored losslessly in `raw-journals.zip` to keep repeated
interaction records out of the source diff. Extract it relative to the evidence
directory to restore the original capture paths. Every member retains its original
SHA-256; screenshots and summary JSON stay directly readable.

## Controlled keyboard entry

Directional opening keys, Enter and Space preserve their keyboard focus request when
a controlled owner commits later. The request resolves after the matching value and
popup become usable. A different committed value or a newer proposal retires the
deferred request. This fixes focus being left on the trigger because the opening
event previously queued entry only when the value changed synchronously.

Run `node reference/capture-navigation-menu.mjs --controlled-focus` for the pinned
Chromium comparison. Build the Release DX12 example and set `SHADCN_CAPTURE=1` and
`SHADCN_NAVIGATION_CONTROLLED_FOCUS=1` to run the native regression. It checks that
the popup stays closed until the host commits, that the first link then receives
keyboard focus, and that focus still enters the selected panel if it rested on
another trigger while the host was waiting. Both engines cover horizontal LTR,
vertical LTR and vertical RTL.

## Source elements

NavigationMenuTrigger publishes its source button and NavigationMenuLink publishes its
source anchor on the existing native owner. Their data-slot values stay visible to
ancestor selectors through reconfiguration. A caller can describe a different render tag
by wrapping the native trigger in DataAttributes. Disabled and CSS-hidden buttons retain
their tag in the source tree. The Chromium and native BubbleReactions composition test
covers those states and restores the original tag without replacing the trigger.
