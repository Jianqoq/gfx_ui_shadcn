# Scroll Area focus scrolling

Previously, native focus reached a clipped descendant while the Scroll Area stayed at its old
offset. The viewport now observes committed descendant focus transfers. It reads presented
geometry on the requested scene pass, commits any movement through the same scroll controller
used by wheel and programmatic offsets, and requests a redraw. Stable frames take the ordinary
scene path. The native event excludes independent window layout roots and changes to the focus
indicator on the same target.

The failed-first 48×24 button stayed at `(305, 345)` after native focus. Chromium scrolled to
`(122, 253)`, putting the button at `(183, 92)`. Native now produces those same coordinates.
[HTML focus behavior](https://html.spec.whatwg.org/multipage/interaction.html#dom-focus-dev)

The pinned Chromium reference leaves partially visible targets alone on the horizontal axis.
On the vertical axis, it moves a partially visible target to the nearer edge. An entirely
hidden target is centered on the relevant axis and clamped at the scroll range. A target covering
the scrollport stays in place. The requested signed offset rounds to a CSS pixel, including
half-pixel ties toward positive infinity in RTL. Pointer focus uses the current offset.
[Chromium focus appearance](https://chromium.googlesource.com/chromium/src/+/4ad0798dfd0f4955f3d92569e1d25dbe13d268b0/third_party/blink/renderer/core/dom/element.cc#4630)

Nested viewports reveal their descendants first. The outer viewport uses the target geometry
that remains inside the inner viewport after the inner movement. When the child is completely
clipped by a nonempty scrollport, the outer viewport can still act on the target box. Transforms
are applied in the corresponding viewport's coordinate space.
[Chromium nested scroll exposure](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/paint/paint_layer_scrollable_area.cc#L2341-L2400)

A resize can arrive with the focus request. The initial native regression applied the outer
movement before the resized inner viewport had delivered its reveal. A pending focus now
publishes the current viewport measurements before scene capture, so the two viewports resolve
the focus against the same layout.

## Desktop reproduction

The same authored scene cases run in the pinned shadcn/Base UI source and in native DX12 windows.
The browser records real focus and signed scroll offsets. Native automation records focus and
presented geometry independently. The matrix includes visible targets, both partially visible
edges, touching and fully clipped targets, oversized targets, RTL rounding, Tab, pointer focus,
repeated focus, translation, and nested scrollports including layout changes during focus.

All 76 native windows and 228 states match focus ownership, target boxes and signed scrolling
exactly across Nova and Vega light and dark. The earlier 84 windows and 900 recorded scroll,
style, activity, composition and direction states retain their previous comparison results.
[Native comparison and capture hashes](screenshots/scroll-area-focus/evidence.json)

One exploratory Chromium run recorded 99 px for an authored 100 px setup before the focus action.
Twenty consecutive repeats returned the requested offset. The recorder waits for fonts and layout,
then checks the captured starting position before recording focus. This keeps the setup part of the
comparison instead of accepting a difference already present before the action.

```shell
node reference/capture-scroll-area-focus.mjs
cargo build --release --locked --features dx12 --example scroll_area_focus
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_FOCUS_CASE=far, nested-resize, or another case from the checked-in fixture
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-focus-browser.json
```

This matrix describes the desktop focus behavior of the pinned default viewport. See the full
[Scroll Area checkpoint](scroll-area.md) for the remaining pointer, raster and interaction checks.

![Native Nova light after focusing a previously offscreen button](screenshots/scroll-area-focus/native-scroll-area-nova-light-focus-far-focused.png)
![Chromium Nova light after focusing a previously offscreen button](screenshots/scroll-area-focus/browser-scroll-area-nova-light-focus-far-focused.png)
![Native Vega dark after resizing and focusing within a nested viewport](screenshots/scroll-area-focus/native-scroll-area-vega-dark-focus-nested-resize-focused.png)
![Chromium Vega dark after resizing and focusing within a nested viewport](screenshots/scroll-area-focus/browser-scroll-area-vega-dark-focus-nested-resize-focused.png)
