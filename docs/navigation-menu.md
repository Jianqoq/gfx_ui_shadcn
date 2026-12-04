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
  Directional arrows skip unavailable entries and stop at either end. Disabled triggers
  retain a sequential Tab stop, full text contrast and focus styling, matching the
  browser's aria-disabled button. The opening arrow focuses the first popup link. The
  nonmodal portal inserts its Tab order immediately after the current trigger. Escape
  restores the trigger when focus was inside. Outside presses reach their own targets.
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

The 16-scene matrix matches 372 interaction states and covers Nova and Vega in both palettes, horizontal and vertical keyboard
behavior, RTL key direction, collision at the right edge, pointer handoffs, the hover
corridor, link activation and changing content width. The early hover sample compares
behavior while the browser is still animating. The remaining geometry samples are settled.
Nested inline navigation, touch, full frame-by-frame raster comparison and non-Windows
acceptance remain part of the parity work. [Native and browser evidence](navigation-menu-native.json)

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

All eight native DX12 and eight Chromium direction scenes passed. The existing 16-scene
matrix also matched 372 interaction states and 5,552 element boxes. The maximum
difference was 0.02441 logical pixels. The separate browser direction fixture leaves
the byte-pinned Indicator scene available for reproducing earlier measurements.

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

## Source elements

NavigationMenuTrigger publishes its source button and NavigationMenuLink publishes its
source anchor on the existing native owner. Their data-slot values stay visible to
ancestor selectors through reconfiguration. A caller can describe a different render tag
by wrapping the native trigger in DataAttributes. Disabled and CSS-hidden buttons retain
their tag in the source tree. The Chromium and native BubbleReactions composition test
covers those states and restores the original tag without replacing the trigger.
