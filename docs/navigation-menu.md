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
