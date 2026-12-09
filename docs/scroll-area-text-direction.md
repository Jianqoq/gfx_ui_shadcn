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


## Keyboard movement to offscreen paragraphs

A 23 CSS px text viewport shows the first of three identical AAPL paragraphs.
The Scroll Area supplies RTL direction and the text declares physical left
alignment. Chromium keeps the caret at byte 0 on both Down presses and the
subsequent Up. Before the fix, native Auto moved to byte 3 on the first Down
and the projected Balance path moved to byte 4.

Renderer `557af5957f09c5a5e4b24924c0d680bb9f19d51b` prepares offscreen no-wrap rows with
the same glyph coordinates as visible rows. Default vertical movement also
uses those prepared coordinates. The shared repair preserves source ranges
and uses the official Cosmic Text revision. The renderer regression exercises
Auto and Balance before another paint. The Scroll Area regression reaches the
same code through inherited direction and the public editing handle.

The new Windows DX12 executable reproduced all 72 windows and 504 browser
comparison states within the existing tolerance. A separate 150-state glyph
comparison retained identical native coordinates before and after the caret
fix. [Retest revision, capture hashes and offsets](screenshots/scroll-area-text-direction/evidence.json)


## Narrow content and end ellipsis

The Windows DX12 comparison uses 80 CSS px of content width and the bundled 14 px Inter font.
It exercises physical alignment, inherited direction, a live direction flip, provider changes,
scrolling and resizing. The 35 ordinary word-wrap states match Chromium 158.0.8127.108 within
0.01465 CSS px, including the positions of the lines that wrap.

An explicit end-ellipsis policy enters a different layout path. An RTL paragraph containing only
`AAPL` has enough room for all four letters, but the original renderer measured its row at
zero advance. The glyphs moved 36.38 px left with physical left alignment and 18.19 px left
with center alignment. The shifted glyphs could be entirely clipped.

The renderer revision b3cafedfd2d9b6cf28419aec0f9b06b729ea4487 passes an empty first span to
the existing layout routine for affected initial ellipsis rows. That gives the first real word a
distinct span position while preserving the shaped source and its byte ranges. The same projected row supplies measurement, paint and
selection geometry. The regression covers fitting and overflowing source in unwrapped and
word-wrapped text with a one-row budget. Official Cosmic Text still has the raw buffer issue
described in the [upstream investigation](cosmic-text-rtl-upstream-status.md).

| Fitting word, initial RTL window | Native before | Native after | Chromium |
| --- | ---: | ---: | ---: |
| Left alignment, x | 130.61914 | 167.00000 | 167.00000 |
| Center alignment, x | 170.61914 | 188.80957 | 188.79688 |
| Right alignment, x | 210.61914 | 210.61914 | 210.60938 |

The corrected fitting-word comparison has 35 states, with a maximum geometry difference of
0.01270 CSS px. The body rectangles and scroll offsets match exactly. The same locked release
repeats all 504 original unwrapped states with no differences beyond the existing tolerance.
The screenshots from this checkpoint show the restored first line and the differing overflow
behavior of the paragraph policy. The CSS-style inline overflow policy is documented below.
[CSS Overflow bidi examples](https://www.w3.org/TR/css-overflow-3/#text-overflow)

[Original DX12](screenshots/scroll-area-text-direction/rtl-end-ellipsis-before.png) ·
[Corrected DX12](screenshots/scroll-area-text-direction/rtl-end-ellipsis-after.png) ·
[Chromium](screenshots/scroll-area-text-direction/rtl-end-ellipsis-browser.png)

[Revision, frame hashes and comparison results](screenshots/scroll-area-text-direction/rtl-end-ellipsis-evidence.json)


## Visual inline overflow

TextEllipsize::InlineEnd projects the marker from the complete text layout. The visible glyphs
stay at their original positions, and the marker sits beside the last retained visual cluster.
For RTL the cutoff acts at the left edge, so a line such as "BTC 63,420.50 USDT" can end up
showing "….50 USDT". LTR clips from the right. At very narrow widths the ordinary content
clip can trim the first visible grapheme and the marker. The full source and selection geometry
remain available.

The pinned source declares truncate on Attachment text, Code Block titles, sidebar text labels
and Trace titles. Their native recipes use InlineEnd with TextWrap::None. Authors can use the
same declarations on Text inside a Scroll Area. Paragraph budgets and block line clamping
continue to use the separate End and LineClamp policies.
[CSS Overflow bidi examples](https://www.w3.org/TR/css-overflow-3/#text-overflow)


### Windows comparison

The locked renderer revision 37fec560d418ce2aa1373714637c89b54e030e30 matched
the original text fragments across 20 DX12 windows and 140 Chromium states.
The maximum difference across 420 full-source fragment positions and widths was 0.01270 CSS px.
Scroll positions, content bounds and direction values matched exactly. The comparison uses the
original source fragments consistently. Chromium also exposes a derived truncated rectangle
in the DOM for some painted lines.

The actual Nova and Vega light and dark windows retain the same leading or trailing text in
their long rows. The largest edge difference over 60 painted ink bounds in the initial windows
is 2 device pixels at 96 DPI. The renderer regressions also check a fitting row between
overflowing rows, the retained first grapheme in a 6 px box, a combining mark, and the
complete original selection range.

[Nova light DX12](screenshots/scroll-area-text-direction/rtl-inline-ellipsis-native-nova-light.png) ·
[Nova light Chromium](screenshots/scroll-area-text-direction/rtl-inline-ellipsis-browser-nova-light.png) ·
[Vega dark DX12](screenshots/scroll-area-text-direction/rtl-inline-ellipsis-native-vega-dark.png) ·
[Vega dark Chromium](screenshots/scroll-area-text-direction/rtl-inline-ellipsis-browser-vega-dark.png) ·
[Capture hashes and measured bounds](screenshots/scroll-area-text-direction/rtl-inline-ellipsis-evidence.json)
