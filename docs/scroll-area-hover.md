# Scroll Area stationary pointer hover

Base UI updates its root hover when Chromium dispatches a pointer boundary event after a
layout change. The native renderer had already recomputed the hit path after committing the
layout. Scroll Area observed real pointer moves alone, so it kept the prior hover until the
user moved the mouse. [Pointer Events layout-driven boundary events](https://www.w3.org/TR/pointerevents3/#boundary-events-caused-by-layout-changes)

Scroll Area now subscribes to the renderer's committed pointer-hit observations. It updates
hover from the frontmost hit's ancestry, including ancestor Scroll Areas in a nested view.
A new viewport entry marks user-scroll modality. A stationary observation that stays
inside the same viewport keeps the current modality. Visibility clears the previous
membership when the area becomes hidden.

This uses the renderer's existing post-layout hit pass. It produces no additional hit
tests, drag events or movement dispatches.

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

The raw comparison retains 12 differences. In Chromium 158, changing the cover's
CSS visibility or pointer-events updates `elementsFromPoint` immediately. The tested
cover changes deliver no boundary events to Base UI, so its hover remains active.
Native observes the newly committed hit. The browser also keeps hover inactive when
the initially hidden area first appears at the stationary pointer. Native publishes a
hit on that first appearance. Hiding the native area had separately retained stale
activity because preparation used the parent's visibility argument. It now clears
activity using the visibility returned for the area itself.

The raw comparator continues to report the CSS cases. The remaining pointer,
composition and raster gates are listed in the [Scroll Area checkpoint](scroll-area.md).
[Capture hashes and comparison](screenshots/scroll-area-hover/evidence.json)

```shell
node reference/capture-scroll-area-hover.mjs
cargo build --release --locked --features dx12 --example scroll_area_hover
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_HOVER_CASE=move, resize, occlusion, visibility, or nested
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-hover-browser.json
```
