# Scroll Area checkpoint

The pinned Base registry exports `ScrollArea` and `ScrollBar`. Their independent native parts now
use gfx_ui Rect/Empty primitives, an owned typed content subtree, a clipped viewport, overlay
rails, thumbs and a corner. This implementation does not read or depend on gfx_components.
It remains **in_progress**, unverified and unavailable to the source installer while the remaining
composition and fidelity gates below are open.

## Native ownership and scrolling

`ScrollArea<C>` constructs C once. Use `content_mut()` to configure that typed body, and set an
explicit area size with the ordinary layout API. `configure(ctx, theme, props)` installs source
styling; the default is vertical, and `horizontal_scrollbar` opts in to the additional horizontal
part. `border_radius(...)` supplies the root radius and the source viewport's inherited radius
from the same value/binding. Native content typography belongs to the application's text context.

`context()` returns a window-owned `ScrollAreaContext`. `scroll_to` and `scroll_by` use positive
distance from inline start/top, including RTL. Programmatic and semantic scrolling retain exact
fractional positions. Invalid/nonfinite input changes neither axis. Content/viewport measurements
commit together, clamp only against the new range, and do not rebuild content or change its IDs.
Retired handles reject mutations, and another window cannot configure a bar with this context.

The viewport remains an explicit focus target when it fits, equivalent to source tabindex=-1;
only overflowing content enters Tab order. Keyboard input is handled only when the viewport
itself is focused, so an editor/control inside the body keeps its own keyboard policy. Wheel and
semantic handlers consume actual movement and leave unused deltas for enclosing scroll regions.
The native wheel adapter uses gfx_ui's device units; semantic scrolling is in exact content pixels.

The source scrollbar is 10px, padded 1px, with a transparent 1px leading cross-axis border. Its
pill thumb is border-colored, proportional and at least 16px. The vertical source h-full declaration
keeps the full root height even when a corner exists; the horizontal rail reserves the corner.

Rails, thumbs and the corner are ordinary Taffy nodes. Caller width, height, padding and margin
bindings control their actual layout; no fixed-size scene projection overwrites those declarations.
The measured rail thickness updates the other axis and the corner. Only the source proportional
thumb length and scrolling transform are computed from measured viewport/content metrics.

Paint keeps fractional dimensions. The pinned Base UI pointer algorithm separately uses rounded
DOM offset dimensions, padding and thumb margins for track clicks and thumb dragging. Authored
thumb-size overrides remain authoritative for pointer input, even when the source visual translation
uses the calculated proportional length. Native pointer
positions are fitted at the live device scale, while explicit controller motion remains exact.
Clicks on the nonfocusable rail/thumb follow ordinary pointer focus behavior, not a focus-preserving
policy. `overflow_state()` exposes the source's four overflow edge states, including one-pixel
boundary tolerance, per-edge thresholds and negative thresholds normalized to zero.

Construction-time motion/focus subscriptions have a separate node-owned lifetime from replaceable
configuration bindings. Reconfiguring retires previous direction, threshold, bar and theme inputs.
No content-local state or reactive input is reconstructed for a scroll, resize, hover or palette edit.

## Root causes fixed during native acceptance

- Metrics publish both axes atomically before notifying subscribers. The regression exercises range
  clamping and rejects invalid updates without leaving a partially committed snapshot.
- Configuration replacement initially left old direction/bar observers alive. A failed-first test
  writes the retired inputs after replacing props and proves they no longer control the area.
- Treating no-overflow as nonfocusable incorrectly removed explicit/programmatic focus. The public
  semantic snapshot regression now distinguishes focus capability from sequential Tab membership.
- A failed-first width-override regression exposed split layout ownership: the caller declaration
  and Taffy layout both measured 18px, but the manual scene projection painted 10px. Rails/thumbs
  now use real Taffy layout. The previous zero-size footprints, root frame cache, manual geometry
  projection and special alias scene hook have been removed. The stable-scene regression still
  proves unchanged traversal does not invalidate paint or size.
- Using the calculated thumb length for input ignored an authored 60px thumb. A failed-first test
  measured 78px pointer travel instead of 38px. Input now uses actual measured thumb dimensions,
  as the pinned source reads DOM offsetWidth/Height; visual translation retains the source formula.

## Evidence and reproduction

`tests/scroll_area.rs` tests actual typed native content, clipping, configuration replacement,
viewport resizing, ownership retirement, cross-window rejection, focus/Tab policy, overflow edges
and stable geometry. `tests/scroll_area_style.rs` covers live width/padding bindings, unequal
horizontal/vertical track thickness, corner placement and thumb margins. Pure controller/geometry
edge cases live in the component's model/geometry tests.

`reference/capture-scroll-area.mjs` builds the fixed official install transform in a separate entry
point, preserving previous components' byte-pinned oracle inputs. It records Nova/Vega, light/dark,
vertical/both-axis/RTL/fitting content: 16 scenes and 144 states. Source hashes accompany every
capture. `examples/scroll_areas.rs` performs the actual native button, keyboard, rail and drag
operations. Captures are actual windows, not browser-rendered substitutes for native code.

`reference/capture-scroll-area-style.mjs` adds another 16 scenes / 144 states for 18px tracks,
3px padding and a caller-authored 60px thumb, including both axes and RTL. It captures untouched
official component modules with caller CSS in a separate fixture; prior byte-pinned oracle inputs
are unchanged. The native example uses the same actions with `styled-*` cases.

```shell
node reference/capture-scroll-area.mjs
node reference/capture-scroll-area-style.mjs
cargo build --release --locked --features dx12 --example scroll_areas
# SHADCN_CAPTURE=1; SHADCN_STYLE=nova|vega; SHADCN_MODE=light|dark;
# SHADCN_SCROLL_CASE=vertical|both|rtl|fit|styled-vertical|styled-both|styled-rtl|styled-thumb
# Run the built example for each combination.
python tools/compare_scroll_areas.py
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-style-browser.json
cargo test --release --locked --workspace --features dx12 -- --test-threads=1
cargo fmt --all --check
cargo clippy --release --locked --workspace --features dx12 --all-targets -- -D warnings
```

## Remaining gates

The comparison records every difference, without exceptions that declare a failing case accepted.
A passing geometry/interaction matrix would still not constitute full raster/manual acceptance.
Remaining axes include independent DirectionProvider versus CSS direction, narrow RTL typed content
placement, arbitrary additional/custom ScrollBar placement and overrides, source hover/scrolling
state timing, native data-slot/orientation/overflow attribute integration, native/platform smooth
keyboard/touch behavior, descendant focus scrolling, high-DPI
pointer matrices, and complete focus-outline/transition/raster review. Known upstream layout
limitations must be recorded without component-local translations or a Taffy fork.

The source's first corner measurement can also differ from its subsequent measured thumb after a
scroll. Capture the actual pinned source behavior; do not rewrite browser expectations to a native
formula. App migration and old-library retirement remain separate, unfinished full-port work.

## Recorded checkpoint

The current checkpoint passed 657 release tests, with the existing 3 documented ignores; formatting
and strict workspace/all-target Clippy passed. New Scroll Area tests are not ignored. The actual
16-scene / 144-state comparison improved from 156 to 52 remaining geometry/state differences
when the horizontal rail calculation was corrected; no comparison exceptions were added.

The 52 remaining entries are 32 post-growth scrollbar/Tab-state entries, 8 first-corner thumb
entries, 8 post-resize corner thumb entries, and 4 narrow-RTL content-placement entries. An
independent official-page probe confirmed that a scroll event, without changing sizes or offsets,
refreshes the first three categories: initial thumb 44.96875 to 47.390625, post-growth bars 0 to 2,
and resized thumb 64.34375 to 67.234375. This identifies the pinned source's measurement cache;
the browser oracle is preserved and the component stays unverified. Native content changes
continue to update its measured range immediately rather than intentionally retaining stale state.

The narrow-RTL placement difference is retained as a layout/composition gate. The Taffy ownership
refactor preserves the default matrix's 52 differences and adds real caller-style evidence. The
styled matrix has 60 entries: 40 post-growth scrollbar/Tab-state entries, 8 first-corner thumb
entries, 8 post-resize corner thumb entries, and 4 narrow-RTL content-placement entries. All other
captured fields, including pointer clicks/dragging with the 60px authored thumb, match within the
comparator's existing 0.025px browser-quantization tolerance. No comparison exceptions were added.
This does not establish arbitrary composition or raster parity; those gates remain open.

Actual unscaled window captures:

![Native Nova light](screenshots/scroll-area-native-nova-light.png)
![Official browser Nova light](screenshots/scroll-area-browser-nova-light.png)
![Native Nova dark](screenshots/scroll-area-native-nova-dark.png)
![Official browser Nova dark](screenshots/scroll-area-browser-nova-dark.png)

Caller-style window captures (18px tracks and 3px padding):

![Native styled Nova light](screenshots/scroll-area-styled-native-nova-light.png)
![Official styled browser Nova light](screenshots/scroll-area-styled-browser-nova-light.png)
![Native styled Nova dark](screenshots/scroll-area-styled-native-nova-dark.png)
![Official styled browser Nova dark](screenshots/scroll-area-styled-browser-nova-dark.png)
