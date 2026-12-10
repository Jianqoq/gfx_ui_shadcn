# Scroll Area stationary pointer hover

Base UI updates its root hover when Chromium dispatches a pointer boundary event after a
layout change. The native renderer had already recomputed the hit path after committing the
layout. Scroll Area observed real pointer moves alone, so it kept the prior hover until the
user moved the mouse. [Pointer Events layout-driven boundary events](https://www.w3.org/TR/pointerevents3/#boundary-events-caused-by-layout-changes)

Scroll Area subscribes to the renderer's committed pointer-hit observations. It uses the
frontmost hit's ancestry for actual movement and boundary refreshes, including ancestor
Scroll Areas in a nested view. A new viewport entry marks user-scroll modality. Staying
inside a viewport keeps the current modality.

A change to hit eligibility can change the click target while leaving Scroll Area hover
at its prior value. The renderer distinguishes a hit-only refresh from a boundary refresh.
Committed layout can deliver a pending boundary, and an input event can reconcile the
new path while the mouse stays in place. The renderer coalesces the work into its existing
post-layout hit pass and preserves physical pointer deltas and drag ownership.

## Desktop reproduction

The failed-first Windows run holds the pointer at `(310, 100)`. Moving the area's left
edge from `24` to `110` brings it under the pointer. Chromium reports hover on both
entries. Native activity previously stayed false. Both runs recorded zero pointer moves
after the initial placement.

The shared cases cover moving, resizing, occlusion with an inert overlay, hiding and
showing, and nesting. Native DX12 automation and Chromium each move the pointer once
and run the remaining actions using the keyboard. The comparator checks the browser's
rail hover attribute against native Scroll Area activity, along with the pointer move
count from each runtime.

All 48 layout states match across Nova and Vega in light and dark mode. All 84 states
record zero additional pointer moves on both platforms. A second Chromium capture
produced the same fixture bytes. Another 160 native windows replayed the earlier
1,128 scroll, direction, composition and focus states with the same comparison results.

The original raw comparison retained 12 differences. In Chromium 158, changing the cover's
CSS visibility or pointer-events updates `elementsFromPoint` immediately. The tested
cover changes deliver no boundary events to Base UI, so its hover remains active.
The earlier native code delivered every hit update to Scroll Area. The browser also keeps
hover inactive when an initially CSS-hidden area first appears under the stationary pointer.
Removing a hovered area from layout clears hover and restoring it can re-enter
the area. The Windows fixture uses opacity and hit policy for a visibility change that
preserves layout and native visibility for a layout removal.

The expanded cases include visibility changes to an already-hovered area, layout collapse
and restore, and reconciliation after a separate layout change or a button press. The
browser capture preserves the original reports and records all cases with zero pointer
movement after the initial placement.

The older native build produced 28 hover differences in 32 windows and 124 states.
The expanded run using renderer `b2f768e1be0a7c7b6575c65596efbffcfbb9d3e3`
matched all 136 states in 36 Windows DX12 windows, including the added layout collapse
case. In the occlusion control the new cover changes the raw hit while hover remains.
Moving the separate button or pressing the stationary pointer then delivers the exit.
[Original capture hashes and comparison](screenshots/scroll-area-hover/evidence.json)
[Locked Windows desktop comparison](screenshots/scroll-area-windows-acceptance/evidence.json)

![Windows DX12, stationary pointer after the cover appears](screenshots/scroll-area-windows-acceptance/native-stationary-hover.png)
![Chromium, stationary pointer after the cover appears](screenshots/scroll-area-windows-acceptance/browser-stationary-hover.png)

```shell
node reference/capture-scroll-area-hover.mjs
cargo build --release --locked --features dx12 --example scroll_area_hover
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_HOVER_CASE=move, resize, occlusion, visibility, nested, layout-after-occlusion,
# hide-hovered, collapse-hovered, or press-after-occlusion
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-hover-browser.json
```
