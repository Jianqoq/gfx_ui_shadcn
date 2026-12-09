# Scroll Area paragraph direction

The viewport's CSS direction controls both its inline coordinates and the inherited paragraph
direction of its text descendants. A construction-owned text-style binding reads the same
direction source as layout. That source can change live. A nearer text-style scope or explicit
Text declaration takes precedence. Physical Left and Right alignment remain independent of
paragraph direction, and the nonvisual DirectionProvider governs scrollbar interaction.

The previous viewport forwarded CSS direction only to Taffy, leaving content Text to infer
direction from its first strong character. In the regression, a Latin paragraph inside a
right-to-left area stayed at the physical left. The same mounted text now follows right-to-left
inline start and returns to the left on a live CSS flip. The regression also checks source text,
explicit alignments and direction precedence, identity, and prepared-row reuse during scrolling.

The pinned gfx_ui renderer includes the no-wrap advance correction introduced by renderer
`523fa8daf2be36b9bcb1b8d59a8c39f59a2bbcf4`. It uses shaped words from official Cosmic Text for
measurement, painting and selection geometry. Raw Cosmic Text still reproduces the upstream
width error documented in [the upstream investigation](cosmic-text-rtl-upstream-status.md).

## Actual Windows and Chromium comparison

The same source text, embedded Inter, viewport dimensions, alignment and operations are used
in both fixtures. The browser records text fragments with DOM Range. The native fixture reads
committed Text range rectangles after the matching Read action. The comparison includes fragment
x positions and widths, outer body geometry, paragraph direction, and scroll offsets. It covers
logical Start/End, physical Left/Right and Center, child direction overrides, live CSS and
behavior-provider changes, scrolling and resizing in Nova and Vega light and dark.

All 72 DX12 windows and 504 recorded states match within the existing 0.025 CSS px tolerance.
Scroll offsets and outer body coordinates match exactly. The largest text-fragment difference is
0.0146484375 CSS px. The installed reference and native screenshots were also inspected at
capture size. [Native evidence and capture hashes](screenshots/scroll-area-text-direction/evidence.json)

The existing scroll, style, activity, composition and independent-direction matrices were
repeated in 84 DX12 windows. All 900 states retained their previous comparison results.

```shell
node reference/capture-scroll-area-text-direction.mjs
cargo build --release --locked --features dx12 --example scroll_area_text_direction
# Run the native example for every style, mode and case in the recorded browser fixture.
# SHADCN_CAPTURE=1; SHADCN_STYLE=nova|vega; SHADCN_MODE=light|dark
# SHADCN_TEXT_DIRECTION_CASE=rtl-inherit, ltr-end, rtl-body-auto, etc.
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-text-direction-browser.json
```

The comparison covers unwrapped text. All paragraphs in the Auto cases have the same first strong
direction. See [Scroll Area](scroll-area.md) for the full Windows interaction and raster checklist.

![Native Nova light, inherited RTL](screenshots/scroll-area-text-direction/native-scroll-area-nova-light-text-direction-rtl-inherit-initial.png)
![Chromium Nova light, inherited RTL](screenshots/scroll-area-text-direction/browser-scroll-area-nova-light-text-direction-rtl-inherit-initial.png)
![Native Vega dark, centered RTL](screenshots/scroll-area-text-direction/native-scroll-area-vega-dark-text-direction-rtl-center-initial.png)
![Chromium Vega dark, centered RTL](screenshots/scroll-area-text-direction/browser-scroll-area-vega-dark-text-direction-rtl-center-initial.png)
