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

The production build also matched all 320 geometry and input states across
the 32 scaled captures. A pixel scan of both track patches compared 3,133,920
pairs. Both tracks stayed within one RGB code value at 100% and 200%.
The authored track reached seven at 125% and 150%. The default track patch
reached seven at 125% and thirteen at 150%. The thirteen-value sample is at
the outer right border. It also occurs at y=100 CSS px on the empty portion of
that border, away from the thumb.

```shell
node reference/capture-scroll-area-duplicate.mjs
cargo build --release --locked --features dx12 --example scroll_area_duplicate
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_DUPLICATE_AXIS=vertical|horizontal
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-duplicate-browser.json
python tools/compare_scroll_area_thumb_pixels.py
```
