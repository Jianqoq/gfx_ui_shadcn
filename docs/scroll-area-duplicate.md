# Scroll Area with multiple tracks on one axis

Base UI has one track ref, one thumb ref and one computed thumb size per axis. A later
mounted ScrollBar overwrites the shared refs. Every thumb reads the shared length.
Viewport scrolling assigns the translation only to the thumb held by the current ref.

The initial native comparison used a 158 px vertical track and a separately placed
112 px track. Chromium rendered both thumbs about 34 px long. The earlier native
track used its own geometry and produced a 47.4 px thumb. Dragging that thumb 18 px
scrolled 60 px natively while Chromium scrolled 86 px. Clicking below that thumb
stopped at 291 px natively and reached the 362 px limit in Chromium.

Mounted rails now publish their measured track and thumb information to the existing
root-owned refs. The viewport's shared size drives both thumbs. Only the referenced
thumb receives the next translation. Presses read the referenced track's window origin
and measured thumb, even when routed through an earlier track. Drags apply window
displacement to the current ref's travel. If ref cleanup leaves the slot empty, pointer
math does not fall back to a different rail.

## Desktop reproduction

The fixture places two tracks of different sizes on one axis. It measures the viewport's
offset, both thumb sizes and both thumb positions after wheel, track press, pressed
track movement and thumb drag. Both runtimes exercise real pointer input and reset the
viewport between actions. The matrix includes vertical and horizontal tracks across
Nova and Vega light and dark.

The 56 initial, press and drag states match the Windows DX12 comparison tolerance.
Viewport offsets and both thumb positions match exactly. The largest thumb length
difference is 0.01515 logical px. Another 180 native windows replayed the previous
1,212 states with the same comparison results.

The first checkpoint recorded 32 differences across 16 wheel states. In the initial
Chromium mount the wheel effects of both ScrollBar parts attach to the last track.
One 40 px wheel over it scrolls 80 px. The earlier track receives neither effect.
The native wheel handlers then belonged to the individual tracks.

A separate Chromium check started with only the earlier track and mounted the other
one later. Each then handled a 40 px wheel once. Starting with both tracks, removing
the later track and mounting it again left the first track at zero and the new track
at 40 px. The wheel effect retains the element it bound to across unrelated ref changes.
[Wheel attachment fix and dynamic comparison](scroll-area-wheel-bindings.md).
[Original geometry checkpoint and capture hashes](screenshots/scroll-area-duplicate/evidence.json)

## Pointer-transparent thumb

The track press checks the actual pointer hit against the current axis thumb's
ancestry. A caller can make the thumb pointer-transparent while leaving it visible.
The old bounds comparison still counted that press as a thumb press and skipped
recentring. The existing gfx_ui hit route now identifies the track underneath.
A captured drag uses the original press and does not infer a new one from later
pointer positions.

At the same point inside each thumb, Chromium and Windows DX12 leave the scroll
offset at 40 px when the thumb accepts pointer input. With the thumb made
pointer-transparent, the press recentres to 71 px on the vertical track and 94 px
on the horizontal track. Releasing without moving preserves that offset.
The Nova light fixture asserts both results with
`SHADCN_DUPLICATE_THUMB_TARGET=normal|passive` and
`SHADCN_DUPLICATE_AXIS=vertical|horizontal`. The existing eight Nova and Vega
scenes also match all 72 Chromium states after this change.

## Thumb pixels after scrolling

The standard thumb fits its resting layout box before applying the scroll
translation. Device fitting had rounded its painted origin and far edge after
every translation. At 96 DPI, a horizontal wheel moved the additional thumb to
x=70.602. The source still covered part of pixel x=121 while native paint ended
before that pixel. This difference occurred with matching offsets and positions
in both runtimes. The layout grid preserves the fractional movement and gives the
thumb a stable fitted size.

The visual regression pairs both full track patches in every duplicate-track
capture. The old build differed by up to 15 RGB code values, with 896 of
321,120 pixel pairs differing by more than two values. The updated build's
maximum is one value across all 72 frames, and the 72 geometry and input
states also match. The regression verifies the pinned browser inputs and the
reference hash embedded in each native capture. Its output records the complete
pixel-delta histogram and the coordinates of each frame's worst pixel.

A separate Nova light trial compared 32 frames per paint policy across the two
axes at the four configured backing scales. The trial included a resting thumb
and the results of a wheel, a thumb drag, and a track drag.

| Backing scale | Previous device fit | Layout fit | Exact unrounded box |
| --- | ---: | ---: | ---: |
| 100% | 15 | 1 | 12 |
| 125% | 21 | 7 | 14 |
| 150% | 15 | 7 | 16 |
| 200% | 26 | 1 | 22 |

The table reports the largest difference in any 8-bit RGB channel. At 125%,
changing only Chromium's translation from `translate3d` to the equivalent
axis-specific 2D transform changed edge pixels by up to seven values at the
same measured position. The 2D control was within one value of the native
layout-fit thumb on both axes after the wheel. The primary comparison uses the
pinned `translate3d` capture.

Adding `will-change: transform` to the Nova light horizontal thumb produces
identical pixels for the 2D and 3D variants at all four scales in the wheel
capture. At 125%, the hint changes the pinned 3D variant's edge by up to three
RGB code values at the same position. A separate bilinear shift of the rest
frame reduces the 125% wheel difference from seven to two on both axes and
increases the difference in some 100% and 200% frames.

The thumb change also matched all 320 geometry and input states across
the 32 scaled captures. A pixel scan of both track patches compared 3,133,920
pairs. Both tracks stayed within one RGB code value at 100% and 200%.
The authored track reached seven at 125% and 150%. The default track patch
reached seven at 125% and thirteen at 150%. The thirteen-value sample is at
the outer right border. It also occurs at y=100 CSS px on the empty portion of
that border, away from the thumb.

## Outer border at fractional backing scales

The outer Scroll Area surface now fits the border box and stroke in logical
layout pixels before scaling them for paint. The device grid had rounded a
1 px stroke to one device pixel at 125% and two at 150%. Chromium covers
1.25 and 1.5 device pixels respectively. The resulting mismatch repeated
along the straight edges, including the empty side of the viewport. The
layout grid preserves that fractional coverage and keeps the logical box
available for the caller's CSS-like size and position declarations.

An isolated case placed the root at (24.625, 24.375) CSS px with a
240.25 × 160.625 px size and the same 1 px border. At 100%, 125%, 150%,
and 200%, the layout grid matched all sampled straight-edge pixels.
Painting the raw fractional box differed by up to 19 RGB code values.
Device fitting differed by up to 26.

The `--border` regression uses the four straight bands and the exposed
rounded corners in each of the 32 scaled captures. It samples the parts of
the border clear of scrollbar thumbs in the initial frame. The old build
had a maximum difference of 13 RGB code values and
13,600 of 321,304 pixel pairs above the two-value raster tolerance. The
corrected build matches within one value throughout that matrix. The
320 scaled geometry and input states also match.

The full track patches were scanned again after the border correction.
The default track's maximum difference dropped from seven to two values at
125% and from thirteen to seven at 150%. The authored track still has
differences up to seven around its thumb at the fractional scales. Both
track patches are within one value at 100% and 200%.

## Fractional thumb layer sampling

Chromium DevTools identifies a drawable layer for the authored thumb in the
default capture. Its paint command is a rounded rectangle with layout-fitted
dimensions. After a horizontal wheel at 125%, the visible thumb starts at
70.602 CSS px. The layer starts at 70 CSS px, or 87.5 device px. The raster
inside it places the thumb another 0.602 CSS px from that origin. At 150%,
the vertical layer's x origin is 177 CSS px, or 265.5 device px. The layer
transform moves the already rasterized edges to those fractional positions.
This accounts for the lighter pixels beyond the direct native paint edge.
[Chromium transform compositing rules](https://chromium.googlesource.com/chromium/src/+/294b59d3a4f16a2efe073653f08c91c2782aed37/third_party/blink/renderer/core/paint/compositing/compositing_reason_finder.cc)

The Chromium controls reproduced the default pixels by jumping directly to an
offset or moving through its neighboring offset. Explicit GPU mode also
reproduced those pixels. Software compositing changed pixels at the same thumb
bounds. Low-end device mode kept GPU compositing enabled and removed the
authored thumb's separate layer. At 125%, that control matches the current
native thumb within one RGB value on both axes.

An isolated DX12 comparison split the same displacement into local rasterization
and bilinear placement. It drew the fitted cap against the integer part of the
device layer origin, then applied the remaining fraction to its premultiplied
pixels through Tileink's existing sampling shader. The 32 Nova light frames
covered both axes, four scales, initial paint, wheel, track drag and thumb
drag. The maximum difference was two RGB code values over 174,840 pixel pairs.
This comparison draws the caps into independent canvases. The full native
component's `--scaled-tracks` regression compares 320 frames and 3,133,920
pixel pairs to the original Chromium captures. Before the active-thumb fix,
it reported 18,398 pairs above two values, all at 125% and 150%.

## Matching the active thumb's native layer

Base UI writes a 3D transform to the current thumb ref. Mounted duplicates that have
never held that ref stay in the regular paint. A visible thumb keeps its transform
after the ref changes until the DOM node unmounts. Native applies layer sampling only
to the translated thumb, following the settled ref before recording.

The locked DX12 build with renderer `edcc4a075b41832c4cdb1dca5972090f6d9a7b64` matched
all 320 input and geometry states. The border stayed within one RGB level over 321,304
pixel pairs. Both tracks stayed within one RGB level at 100% and 200%. The translated thumb stayed within two levels at
125% and 150%, across all 756,400 pixel pairs in the fractional track patches.
The reference and tolerance are unchanged. The number of out-of-tolerance pairs
dropped from 18,398 to 4,760 in the full 3,133,920-pair comparison.

The remaining pairs are in the 150% default track. Chromium places the vertical
default thumb on the scrollbar's shared layer and reports an overlap promotion.
The shared layer starts at (175, 25) CSS px. Both axes have half a backing pixel
of phase. At 125% the default thumb is painted in the document layer instead.
Reconstructing the 150% vertical shared layer with its measured origin reduced
the worst difference from seven levels to two. The independent premultiplied
reference covered both themes and modes, 40 frames and 41,760 pixel pairs.
This is the isolated layer reconstruction. The production gate still checks
the complete native matrix.
Two Chromium controls verified what changes the group. Strongly preferring LCD
text removed the shared layer at 150%, while disabling LCD text created it at 125%,
with the same DOM and scroll offset. Fresh pages reproduced the difference across
capture order. Chromium's screen-scale policy stops prioritizing LCD sampling at
1.5x, and that policy changes whether a user-scrollable viewport can be composited.
[Chromium LCD preference](https://chromium.googlesource.com/chromium/src/third_party/+/ac6d65fd2d71687e1079b576dc8481e50b59159b/blink/renderer/platform/widget/widget_base.cc#2066)

The shared layer can contain paint outside Scroll Area. At 150% in the horizontal
case, hiding Reset moved the layer's x origin from 24 to 25 CSS px. Moving the button
to x=16 moved the layer origin to x=16. Both scrollbar boxes stayed fixed. Deriving
the layer phase from the scrollbar's layout alone would miss this dependency.

The settled sibling controls moved one ordinary button through 23 positions on each
axis at 150% and 160%. The model matches all 92 reported origins and group bounds.
It starts with the two track paint chunks, keeps the active translated thumb
isolated, and adds the button only if moving it into the earlier group would
preserve painter order and stay within Blink's unused-area budget. The comparison
disables the button's transition so each reading uses the settled position.

Additional controls hold every widget box fixed. In the horizontal case the
button's seven-pixel shadow moves the shared layer left by seven pixels. An
outline extends its paint, a clip reduces it, and blur adds nine pixels on
each side. A fully transparent button can remain in the group through its
hit area, while hiding the button removes it. The layer planner needs both
paint and hit-test coverage.

## Shared track sampling in the window

The standard rails opt into one window paint-collection scope when the scale is fractional
and at least 1.5x. Tracks configured with the same viewport supply the same owner. The active
translated thumb keeps its own sample origin. The window collects ordinary surviving paint
from the same compositing scope and uses the actual painted extent and visible hit bounds to
resolve the shared origin. Integral scales and the thin Code Block skin use ordinary recording.

The original native code treated member paint independently. At 150% the default track can
share its backing origin with the authored track and nearby controls. The compositor bounds
the extra unused area with the same scale-squared budget as the browser. Using an unscaled
budget incorrectly rejected the horizontal fixture's nearby button and shifted the default
track's raster by half a backing pixel. The layer shift applies only to paint, leaving
scroll metrics and hit coordinates in their authoritative layout space.

Renderer `cbafc53f26a3142061d43c2a05bdb2bbf070705a` supplies the window recording path. The same scene is used for an immediate
capture and retained presentation.

The locked release reproduced all 32 DX12 windows and 320 operation states at 100%, 125%,
150% and 200%. The track comparison covers 3,133,920 pixel pairs with a maximum RGB delta
of two. The 321,304 border pairs stay within one RGB level. Geometry and operation states
match the original reference. The comparison uses the pinned reference and its two-level tolerance.
Four mounted-window runs additionally verified 40 focus, scroll-offset and drag snapshots
across live backing-scale changes, including switching scale while the thumb was held.
[Locked DX12 evidence](screenshots/scroll-area-shared-layers/evidence.json)

[Chromium overlap testing](https://chromium.googlesource.com/chromium/src/+/6004b5f4a02c5eaeea948e439d0780abb73cd595/third_party/blink/renderer/platform/graphics/compositing/paint_artifact_compositor.cc#887)

```shell
node reference/capture-scroll-area-duplicate.mjs
cargo build --release --locked --features dx12 --example scroll_area_duplicate
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_DUPLICATE_AXIS=vertical|horizontal
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-duplicate-browser.json
python tools/compare_scroll_area_thumb_pixels.py
# Collect scaled native captures with SHADCN_DUPLICATE_DPI=100|125|150|200.
python tools/compare_scroll_area_thumb_pixels.py --border
python tools/compare_scroll_area_thumb_pixels.py --scaled-tracks
```
