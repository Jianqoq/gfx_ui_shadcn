# Scroll Area

The pinned Base registry exports `ScrollArea` and `ScrollBar`. Their independent native parts now
use gfx_ui Rect/Empty primitives, an owned typed content subtree, a clipped viewport, overlay
rails, thumbs and a corner. This implementation does not read or depend on gfx_components.
Both exports passed Windows desktop acceptance with mouse and keyboard and can be installed
through the source-install CLI.

## Browser reference

Both the layout and activity captures load `reference/scroll-area.html` and
`reference/scroll-area.tsx`. The activity runner drives its own pointer and scroll
sequences and records the shared page in its input hashes. Keeping one scene avoids
drift between identical layouts while retaining separate activity evidence.

## Native ownership and scrolling

`ScrollArea<C>` constructs C once. Use `content_mut()` to configure that typed body, and set an
explicit area size with the ordinary layout API. `configure(ctx, theme, props)` installs source
styling; the default is vertical, and `horizontal_scrollbar` opts in to the additional horizontal
part. `border_radius(...)` supplies the root radius and the source viewport's inherited radius
from the same value/binding. Native content typography belongs to the application's text context.
The viewport supplies the paragraph direction from the same CSS direction that controls its
coordinates. Nearer content styles and explicit Text declarations can override that direction.

`context()` returns a window-owned `ScrollAreaContext`. `scroll_to` and `scroll_by` use positive
distance from inline start/top, including RTL. Programmatic and semantic scrolling retain exact
fractional positions. Invalid/nonfinite input changes neither axis. Content/viewport measurements
commit together, clamp only against the new range, and do not rebuild content or change its IDs.
Retired handles reject mutations, and another window cannot configure a bar with this context.

The viewport remains an explicit focus target when its last source measurement fits, equivalent
to tabindex=-1. Scrollbar visibility, thumb metrics, overflow attributes, and the viewport's
Tab stop use that measurement. Base UI observes the viewport content box, so an isolated
content change can update the live scroll range before the parts update. A viewport box change,
scroll movement (including an offset clamped by shrinking content), or a new threshold or
behavioral direction publishes fresh metrics. CSS scrolling, such as Code Block's thin
scrollbars and Sidebar's barless viewport, uses live metrics because those viewports do not
depend on the Scroll Area observer.

Space scrolls a directly focused viewport. Arrows, page navigation, Home and End can also reach
the viewport from a descendant after the focused control has handled its own keys.
A viewport that can move on either axis consumes the full wheel event. If neither axis
can move, an enclosing viewport receives the event. Shift redirects vertical-only wheel input
to the horizontal axis over content. Explicit scrollbar listeners retain their own axis.
Semantic scrolling uses exact content pixels and leaves unused deltas for enclosing regions.
[Wheel routing tests](scroll-area-keyboard.md#wheel-routing-at-viewport-edges)

Each viewport registers a weak, window-local geometry reader for captured selection reveal.
It participates only while it accepts user scrolling and supplies committed geometry. The
selection chain ends at an independent physical viewport even when logical ownership
continues through it. See the [Code Block nested selection checkpoint](code-block.md).

The source scrollbar is 10px, padded 1px, with a transparent 1px leading cross-axis border. Its
pill thumb is border-colored, proportional and at least 16px. The vertical source h-full declaration
keeps the full root height even when a corner exists; the horizontal rail reserves the corner.

Rails, thumbs and the corner are ordinary Taffy nodes. Caller width, height, padding and margin
bindings control their actual layout; no fixed-size scene projection overwrites those declarations.
The measured rail thickness updates the other axis and the corner. Extra exported `ScrollBar`
parts configured with the same context participate through their actual native hierarchy; the
convenience horizontal property is not a requirement. Only the source proportional thumb length
and scrolling transform are computed from measured viewport/content metrics.
The rail's authored CSS direction controls its logical insets, and the thumb's own
direction determines its inline-start margin. [Direction semantics](scroll-area-direction.md)

Track and thumb layout keep fractional dimensions. Base UI uses integer DOM client,
scroll and offset extents for thumb geometry and shared corner size. Track clicks and
thumb drags use the actual authored thumb size through the same integer measurement.
Padding, margins and the resulting painted thumb length retain their fractional values.
Native pointer positions are fitted at the live device scale, and explicit controller
motion keeps its fractional precision.
[Fractional metrics comparison](scroll-area-fractional.md)
Clicks on the nonfocusable rail/thumb follow ordinary pointer focus behavior, not a focus-preserving
policy. `overflow_state()` exposes the source's four overflow edge states, including one-pixel
boundary tolerance, per-edge thresholds and negative thresholds normalized to zero.

Construction-time motion/focus subscriptions have a separate node-owned lifetime from replaceable
configuration bindings. Reconfiguring retires previous direction, threshold, bar and theme inputs.
No content-local state or reactive input is reconstructed for a scroll, resize, hover or palette edit.

## Source attributes and activity

The native data-attribute providers use the same stable owner priority as other independent native
components. Root and viewport publish the official slots, scrolling and the six overflow attributes.
Rails additionally publish orientation and root hovering, with scrolling specific to their own axis.
Thumbs publish only their slot, orientation and per-axis scrolling. False boolean attributes are
absent, true attributes have the empty string value, and the source-suppressed corner-hidden state
is never invented. The corner has no default data-slot. Caller attributes override only supplied
keys; applying another configuration does not move the internal provider above the caller.

Attributes are refreshed from copyable facts before layout and after measurement. Their maps are
rebuilt only when those facts change; moving within unchanged overflow-edge states does not allocate
another map or revise the data index. This lets structural styling follow measured content without
rebuilding it. Invalid thresholds still fail at the normal validation boundary.

`context().activity()` and `watch_activity(...)` expose `ScrollActivity`: root pointer presence and
independent scrolling_x/scrolling_y flags. The pinned source uses 500ms axis deadlines. Viewport
pointer, wheel and keyboard interaction enables user modality, which returns to programmatic after
100ms without an actual scroll event. Silent programmatic offsets do not update the source's last
user-reported position. Consequently, code movement during an eligible user sequence can be reported
as user scrolling, exactly as in the pinned implementation. Track clicks and rail wheels explicitly
report movement; a captured thumb move sets its axis active even when the range clamps, and releasing
or cancelling the thumb ends that axis immediately.

One owner-scoped deadline callback schedules the earliest pending deadline and expires each axis
independently. Stable pointer moves neither restart unchanged reservations nor request continuous
frames. Removing the owner cancels its callback and pointer observer; retained controllers reject
activity access and commands after retirement. Pointer ancestry observation uses the committed native
hit path and adds no hit surface. It is enabled only while the area participates visibly.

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

- Root Hovered hooks did not implement descendant pointer-enter semantics: Core emits the entering
  event for the frontmost hover owner. The failed actual-window comparison had hovering=false while
  the pointer was inside content. Owner-scoped observation of the real hit ancestry now supplies
  root presence and viewport user modality, without competing for the hit target.
- A wheel handler on the root treated a Y wheel over the horizontal rail as content Y movement.
  The failed native fixture moved from y=177 to 217 where the official stayed at 177. Viewport wheel
  routing now belongs to the viewport; each sibling rail handles only its own axis and prevents the
  wheel default only when that axis moves. Boundary events remain available to enclosing regions.
- DragStarted carries the first moved position. Previously only later Dragging events consumed
  displacement, so a one-move gesture lost its entire motion. A failed-first component regression
  expected y=92 and observed zero. Start and continuation now consume the same absolute-pointer
  mapping, and the actual window fixture retains a single moved position to lock down this case.

- A synchronous activity observer can cancel the just-started scroll. The failed-first regression
  confirmed that publishing before reserving a deadline reinstated a stale callback after cancellation.
  Deadline reservation now precedes publication, so nested observer commands keep their newer decision.
  No extra wakeup is retained after the only active scroll has been cancelled.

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
node reference/capture-scroll-area-activity.mjs
cargo build --release --locked --features dx12 --example scroll_areas
# SHADCN_CAPTURE=1; SHADCN_STYLE=nova|vega; SHADCN_MODE=light|dark;
# SHADCN_SCROLL_CASE=vertical|both|rtl|fit|styled-vertical|styled-both|styled-rtl|styled-thumb
# Activity cases: activity-both|activity-rtl|activity-fit
# Run the built example for each combination.
python tools/compare_scroll_areas.py
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-style-browser.json
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-activity-browser.json
cargo test --release --locked --workspace --features dx12 -- --test-threads=1
cargo fmt --all --check
cargo clippy --release --locked --workspace --features dx12 --all-targets -- -D warnings
```

## Windows desktop acceptance

The desktop review covers both axes, default and authored rails, nested viewports, LTR and RTL,
and Nova and Vega in light and dark mode. It uses actual Windows DX12 windows and the pinned
Chromium reference. The locked run matched 1,428 behavior states across 160 windows, including
136 stationary-pointer states. Focus rings, track and thumb paint were inspected side by side
with the browser. Scrollbar and viewport edge checks cover 100%, 125%, 150% and 200% backing
scales.
[Windows comparison and capture hashes](screenshots/scroll-area-windows-acceptance/evidence.json)

- Verify wheel routing, track presses, thumb capture, keyboard navigation and focus reveal.
- Verify overflow, rail presence and clipping after content changes and resize, including custom
  rails and composed viewports.
- Inspect the focus ring transition, scrollbar and viewport edges at the tested backing scales.
- Verify hover when the pointer stays in place while layout or hit eligibility changes.

Source render-null presence now excludes a retained rail and all its descendants from attribute
queries and structural membership. Caller visibility and caller data aliases cannot override that
absence. A kept-mounted rail remains structurally present even when caller visibility hides it.

Windows descendant focus scrolling now matches the Chromium reference for 76 windows and
228 recorded states. The scenarios include a focus transfer during a nested viewport resize.
[Focus behavior, regressions and captures](scroll-area-focus.md)

The keyboard-visible ring now follows the source's 150 ms box-shadow transition. It
animates spread and opacity through the same native Motion binding and retains the
viewport's inherited corner radius. Pointer focus keeps the ring hidden.
[Focus ring timing and raster comparison](scroll-area-focus-ring.md)

Committed geometry can change Scroll Area hover with the pointer held in place. The
renderer also refreshes the raw hit when eligibility alone changes, preserving the
hover state until a boundary is delivered. The expanded Windows comparison matches
136 states across 36 windows, including pure visibility, occlusion and layout collapse.
[Stationary pointer behavior, regressions and captures](scroll-area-hover.md)

Track presses, captured thumb drags and wheel input match Chromium at configured DX12 backing
scales of 100%, 125%, 150% and 200%. Changing scales in the same mounted window also retains
focus, the logical scroll offset and scrollbar geometry across 40 stages.
[Backing scale pointer comparison](scroll-area-scales.md)

The standard thumb retains fractional movement after fitting its resting layout box.
Across 72 DX12 frames at 96 DPI, the two track patches match Chromium within one RGB
code value. [Thumb raster and fractional backing scale measurements](scroll-area-duplicate.md#thumb-pixels-after-scrolling)

Keyboard motion now follows the source's desktop curve and retargets through the existing
native Motion binding. Routed navigation from descendant buttons preserves their activation keys.
The Windows comparison also covers default viewport wheel input, wheel input over the scrollbar,
and wheel chaining during a keyboard animation.
[Keyboard paths and comparison](scroll-area-keyboard.md)

### Platform and upstream differences

Direct native touch panning matches the pinned Chromium viewport for nested ownership, signed
offsets and the transition from taps to drags. The two-finger pinch comparison
records browser page zoom separately from the component's matching scroll
offsets. Windows shell ownership of simultaneous multi-touch starts is recorded
alongside an app-delivered two-finger control. Timed touch release runs the desktop inertia
curve through the shared Motion binding. Adding or lifting fingers keeps the same viewport
and rebases the touch centroid. The comparison keeps Chromium's default prediction differences
visible alongside the controlled curve.
[Touch gesture paths and comparison](scroll-area-touch.md)

The backing-scale tests change the surface inside one mounted Windows window. Windows-issued DPI
changes while moving the window between monitors have separate coverage requirements.
[Backing-scale test scope](scroll-area-scales.md#changing-backing-scale-during-a-thumb-drag)

The official Cosmic Text dependency still shows an RTL first-word measurement error in the
standalone reproduction. The tested Scroll Area text paths and their limits are documented in
[Scroll Area text direction](scroll-area-text-direction.md).

The source's first corner measurement can also differ from its subsequent measured thumb after a
scroll. Capture the actual pinned source behavior; do not rewrite browser expectations to a native
formula. App migration and old-library retirement remain separate, unfinished full-port work.

## Recorded checkpoint

The current checkpoint passed 681 release tests, with the existing 3 documented ignores; formatting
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

## Activity acceptance evidence

`reference/capture-scroll-area-activity.mjs` records 12 official Nova/Vega light/dark scenes and 180
states for both axes, RTL and fitting content. It preserves the official parts' raw data attributes
and separately records observable activity and offsets. The actual native example repeats programmatic
movement, descendant hover, viewport wheels, 120ms and 600ms deadlines, rail wheels, one-move captured
thumb dragging, release and pointer leave. The final activity/offset comparison has **0 differences**.
These state checks do not assert pixel/raster acceptance or erase the separate default/style matrix
differences. Hovering is observable through mounted rails; absent rail fields are null in both
captures, rather than claiming an unmounted source rail has a state.

The unit regression reads actual native data providers and compares every source attribute of the
root, viewport, both rails and both thumbs against the pinned browser capture before and during
user movement. Separate regressions cover caller priority across configuration replacement, fitting
content, retirement, unchanged data-index revisions, independent axis deadlines, programmatic/user
modality, wheel axis isolation and the first captured displacement. Clock boundaries are tested with
injected monotonic times without sleeping; actual window captures additionally validate real deadline
delivery. This remains a checkpoint of an in-progress component.

Actual native and official windows during a held, one-move thumb drag:

![Native activity Nova light](screenshots/scroll-area-activity-native-nova-light.png)
![Official activity browser Nova light](screenshots/scroll-area-activity-browser-nova-light.png)
![Native activity Nova dark](screenshots/scroll-area-activity-native-nova-dark.png)
![Official activity browser Nova dark](screenshots/scroll-area-activity-browser-nova-dark.png)

## Exported-part composition and source presence

Each configured bar holds one weak registration with its area's shared axis references. Its real
measured dimensions, mounted state and orientation control the corresponding reference. The last
attached part supplies that axis. The pinned merged object-ref cleanup clears its axis without
searching for a previous bar, so removing an extra vertical part can leave corner width zero even
while the default vertical part remains mounted. Native cleanup preserves this source behavior.
Changing areas releases only the previous registration; same-area reconfiguration retains it.
Dynamic unmount releases the reference even when a caller retains the native widget/controller.

`context().corner_size()` and `watch_corner(...)` expose the source corner-width/height variable
equivalents for application-authored parts and decorations. They report current measurements,
including zero when either overflow axis disappears. They do not infer current dimensions from a
hidden node's retained last paint rectangle. Retiring the area rejects further corner reads and
reference mutations without affecting a different area's controller.

Source mounting is one shared derived fact used by rail paint, structural data presence and ref
registration. It is distinct from CSS-like author visibility. Returning null in the source cannot
be undone by an outer native `visible(true)` or a data-attribute alias. Kept-mounted but visually
hidden parts continue to supply source structural metadata.

Failed-first regressions exposed three separate root causes: an additional horizontal bar measured
300px rather than 282px because the private convenience flag had incorrectly controlled its shared
corner; absent rails still exposed alias attributes; and non-attribute structural families retained
facts from a render-null subtree. An explicit visibility override also painted an absent part.
Shared real refs, ancestor-aware source presence and separate structural invalidation fix those
causes without projecting custom geometry or changing Taffy. The tests cover dynamic mount/remount,
content fit/grow, live orientation, cross-area reconfiguration, retirement, current ancestry,
caller aliases, keep-mounted visibility and independent family caches.

`reference/capture-scroll-area-composition.mjs` captures the actual pinned exported parts in eight
Nova/Vega light/dark scenes and 80 states. `examples/scroll_area_composition.rs` repeats the actions
in real native windows. The horizontal case adds a 22px rail without the convenience flag; the
vertical case appends a 26px rail and removes/readds it with a real dynamic slot. Both include
content fit/grow and independent scroll-event flushes in the browser reference.

The strict comparison records 60 remaining fields: 12 after hide, 12 after show and 36 after grow.
All captured fields in the initial, move and refreshed phases match. These differences expose the
pinned source's cached corner/ref measurements; native measurement updates immediately. The oracle
and comparator have no acceptance exceptions. Rail boxes and corner variables alone do not verify
thumb raster, focus or arbitrary composition, and the component remains in_progress/unverified.
Track clicks, thumb drags and shared thumb geometry for duplicate-axis bars have a separate
desktop comparison. The wheel matrix exercises the effect bindings when tracks start together,
mount later, or unmount and remount. [Duplicate-axis behavior and evidence](scroll-area-duplicate.md),
[Wheel attachment](scroll-area-wheel-bindings.md)
Independent viewport/track direction contexts now have their own source/native matrix; see
[direction semantics](scroll-area-direction.md).

```shell
node reference/capture-scroll-area-composition.mjs
cargo build --release --locked --features dx12 --example scroll_area_composition
# SHADCN_CAPTURE=1; SHADCN_STYLE=nova|vega; SHADCN_MODE=light|dark;
# SHADCN_COMPOSITION=horizontal|vertical; run the built example for every combination.
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-composition-browser.json
```

Actual unscaled initial horizontal composition and post-removal vertical composition:

![Native horizontal Nova light](screenshots/scroll-area-composition-native-nova-light.png)
![Official horizontal Nova light](screenshots/scroll-area-composition-browser-nova-light.png)
![Native vertical removal Nova dark](screenshots/scroll-area-composition-native-nova-dark.png)
![Official vertical removal Nova dark](screenshots/scroll-area-composition-browser-nova-dark.png)


## Independent direction checkpoint

CSS scroll coordinates, the viewport's nonvisual direction reading and an exported rail's own
reading are distinct. Provider changes update source overflow flags and thumb clamping without
moving/remounting content. CSS changes clamp the previous signed coordinate using the browser's
new bounds. Track targets defer coordinate clamping to the viewport. These rules and their
failed-first regressions are documented in [Scroll Area direction](scroll-area-direction.md).
The existing native RTL fixtures now include the same actual DirectionProvider as their official
counterparts, rather than incorrectly obtaining behavior direction from a CSS property. The final
32-scene / 352-state direction comparison has zero differences in its recorded coordinates, edge
flags and boxes. Earlier matrix differences remain byte-for-byte unchanged. The original inline
text captures preceded the propagation of viewport direction to content. The current checks are in
[Scroll Area paragraph direction](scroll-area-text-direction.md).


## Official text dependency decision

Cosmic Text remains the official pinned dependency. The isolated experimental patch documents
the upstream bug. The pinned gfx_ui renderer now provides corrected no-wrap measurement and
prepared text rows from official shaping data. Scroll Area uses that path through the viewport's
ordinary inherited text-style scope. The standalone reproduction below still exercises the raw
Cosmic Text buffer behavior.


## Upstream issue draft: RTL first-word width is zero

Recorded on 2026-11-04. This is an upstream Cosmic Text issue, not a Taffy issue. Keep the
project's official dependency unchanged; no fix branch has been adopted and no issue has been
submitted. The draft below can be copied into an upstream issue after rechecking the then-current
upstream revision.

**Upstream recheck (2026-11-04):** Official main
`b07cb90a872cb9fec7fea1c72d734f81907fe3ad` still reproduces this bug in the standalone Release
program. An existing same-cause [PR #521](https://github.com/pop-os/cosmic-text/pull/521) was closed
without merging. Review the [upstream investigation](cosmic-text-rtl-upstream-status.md) before
filing a new issue; it records the fresh output, exact source locations and related reports.

**Suggested title:** Forced RTL Latin text: initial word has zero measured width and negative
Left/End glyph positions.

**Affected version:** Cosmic Text 0.19.0, official commit
`5ea7aae78611652a6c88ba84d8ef3e3099fb32cf`. The same implementation was also present in the previously
inspected official commit `b07cb90a872cb9fec7fea1c72d734f81907fe3ad`; that is an observation about those
specific revisions, not a claim about future HEAD.

**Minimal reproduction:** Use the embedded Inter font, 14px font size / 24px line height, a
200px-wide buffer, `Wrap::None`, `Direction::RightToLeft`, and plain text `AAPL`. Compare
`Align::Left`, `Align::End` and `Align::Right`. No Scroll Area, gfx_ui, renderer, browser or Taffy
is required to reproduce it.

```toml
[dependencies]
cosmic-text = { git = "https://github.com/pop-os/cosmic-text.git", rev = "5ea7aae78611652a6c88ba84d8ef3e3099fb32cf", features = ["peniko"] }
```

Place the project's `assets/Inter.ttf` beside this program as `Inter.ttf`:

```rust
use cosmic_text::{Align, Attrs, Buffer, Direction, Family, FontSystem, Metrics, Shaping, Wrap};

fn main() {
    let mut fonts = FontSystem::new();
    fonts.db_mut().load_font_data(std::fs::read("Inter.ttf").unwrap());
    for align in [Align::Left, Align::End, Align::Right] {
        let mut buffer = Buffer::new(&mut fonts, Metrics::new(14., 24.));
        buffer.set_size(Some(200.), Some(24.));
        buffer.set_wrap(Wrap::None);
        buffer.set_direction(Direction::RightToLeft);
        buffer.set_text(
            "AAPL", &Attrs::new().family(Family::Name("Inter")),
            Shaping::Advanced, Some(align),
        );
        buffer.shape_until_scroll(&mut fonts, false);
        for run in buffer.layout_runs() {
            let left = run.glyphs.iter().map(|g| g.x).fold(f32::INFINITY, f32::min);
            let right = run.glyphs.iter().map(|g| g.x + g.w).fold(f32::NEG_INFINITY, f32::max);
            println!(
                "{align:?}: rtl={} line_w={:.6} glyphs={} x=[{left:.6}, {right:.6}]",
                run.rtl, run.line_w, run.glyphs.len(),
            );
        }
    }
}
```

**Actual output, independently rerun against the unmodified official revision in release mode:**

```text
Left: rtl=true line_w=0.000000 glyphs=4 x=[-36.380859, 0.000000]
End: rtl=true line_w=0.000000 glyphs=4 x=[-36.380859, 0.000000]
Right: rtl=true line_w=0.000000 glyphs=4 x=[163.619141, 200.000000]
```

**Expected:** A nonzero measured width for the emitted four glyphs. Left and RTL End should
start at x=0, approximately spanning `[0, 36.380859]` with this font; Right should preserve its
right edge at x=200. The source text must remain unchanged. Injecting direction-control characters,
adding manual glyph offsets, or compensating inside Scroll Area would hide the measurement bug.

**Root cause:** In `src/shape.rs`, `ShapeLine::layout_spans` substitutes
`SpanWordGlyphPos::ZERO` for an absent initial continuation (`start_opt: None`). When the first
word runs opposite to the base direction, `get_glyph_start_end` interprets that synthetic zero as
an actual continuation and returns an empty glyph range. The word width becomes zero even though
its glyphs are subsequently emitted. Alignment then offsets those glyphs using the wrong width.
This also affects the shared width/ellipsis helper path.

**Candidate root fix, kept isolated:** Preserve `Option<SpanWordGlyphPos>` through
`get_glyph_start_end` and `fit_glyphs`, and pass the original `start_opt` into them. `None` means
the entire word `(0, word.glyphs.len())`; `Some` keeps the existing continuation slicing semantics.
The isolated experiment changed nine lines in `src/shape.rs`, with no dependency fork published.

**Existing validation of that candidate:** 72 actual native/browser typography scenes / 504
states / zero recorded geometry differences under the isolated patch and the dependent Core
text-direction changes. The Core release suite passed 1,404 tests with one existing ignore.
Those experiment results are not acceptance of the currently shipped, unpatched Scroll Area.

**Evidence retained locally:** `artifacts/cosmic-rtl-issue-official.log` contains the fresh standalone
release run; `artifacts/cosmic-text-rtl-width.patch` contains the candidate diff;
`artifacts/scroll-area-text-direction-decision.json` records the official-dependency decision and
isolated stash references. The exact minimal reproduction and actual output are included above
so the issue material remains useful even if ignored local artifacts are later removed.


## Direction reference recorder stability

During the full-registry reference refresh, one Nova/light RTL/CSS-context combination produced
0px track/wheel/drag offsets while native examples compiled concurrently. An isolated recapture
of all 32 direction scenes / 352 states agreed exactly with the prior recorded behavior; only
the browser patch version and generator input hash changed. The committed refreshed oracle uses
that actual isolated measurement, not edited coordinates or synthetic expected state.

Regenerating an identical module while the browser was at `scrollLeft = -61` reproduced a Vite
full-page reload and reset the offset to zero. Concurrent regeneration also reproduced navigation
errors in 9 of 20 instrumented captures. The direction recorder disables Vite's live refresh,
uses a cache specific to this fixture, scopes dependency discovery to its HTML entry and rejects
unexpected main-frame navigation before writing the oracle. The browser regression rewrites the
generated module during an active capture and verifies that the document and offset survive.
Repeating the concurrent-generation test left all 20 captures with a single navigation and
identical states. The complete Chromium 158 rerun preserved every state in the 352-state oracle.

The recorder still sends the explicit scroll event needed to measure the pinned Base UI
implementation. The live-refresh fix is independent of both Base UI measurement timing and the
Cosmic Text glyph issue.

## Inline-start placement

The viewport and its scroll frame now share the explicit CSS layout direction.
The official Taffy block layout places fitting content on the right in RTL and
places wider content against the same inline edge. The frame transform applies
only the signed scroll offset. Previously the layout stayed LTR and the RTL
transform subtracted the overflow range. Fitting content stayed at the physical
left once the overflow range fell to zero.

The regression changes content width and direction on the same mounted child and
checks geometry, range and scroll position. The nonvisual DirectionProvider still
controls interaction behavior independently of the CSS coordinate system.

## Current Windows verification

The current Release renderer repeated all 84 DX12 windows and 900 states.

| Comparison | Windows | States | Raw differences |
| --- | ---: | ---: | ---: |
| Default | 16 | 144 | 48 |
| Authored scrollbar style | 16 | 144 | 56 |
| Activity and offsets | 12 | 180 | 0 |
| Exported rail composition | 8 | 80 | 60 |
| Direction and coordinates | 32 | 352 | 0 |

The RTL layout change clears all eight narrow-content placement differences across
the default and styled windows. The example now measures x=143 in both engines,
with the original native run at x=25.

The remaining raw differences come from the pinned browser's measurement timing.
Its ResizeObserver observes the viewport box. Growing raw children can change the
overflow range while that box stays the same. The next scroll notification reruns
measurement. When that notification creates both rails and the corner, a second
notification can be needed to measure the final thumb with the new corner.

A separate probe compared 96 initial, growth and resize snapshots without changing
scroll offsets. All 96 matched after one or two notifications, including 16 growth
cases that needed a second notification. The composition's measured phases also
match after its existing scroll notifications. Native measures committed geometry
as part of layout. The unmodified browser comparison above retains every timing
difference.

The locked Release suite passes 1,825 tests across 187 suites, with eight existing
ignores. Rust formatting, strict all-target Release Clippy and the 64-component,
387-export source audit pass.

The project continues using official Cosmic Text. The standalone Release probe
still reports a zero first-word width under forced RTL, and the official main
remains at the revision inspected earlier. The native no-wrap, ordinary word-wrap and fitting
ellipsis checks pass. The shared inline overflow policy now matches the visual cutoff for the
tested LTR and RTL long lines, with the original source fragments available for selection.
This was an intermediate text checkpoint. See [Windows desktop acceptance](#windows-desktop-acceptance)
for the completed desktop review and remaining platform differences.
[Text evidence](scroll-area-text-direction.md#visual-inline-overflow)

[Current DX12 evidence](screenshots/scroll-area-rtl-windows/evidence.json) ·
[Native narrow RTL](screenshots/scroll-area-rtl-windows/native-scroll-area-nova-light-rtl-shrink.png) ·
[Chromium narrow RTL](screenshots/scroll-area-rtl-windows/browser-scroll-area-nova-light-rtl-shrink.png) ·
[Earlier DX12 record](screenshots/scroll-area-current-windows.json)

## Content-only resize and measurement delivery

The viewport can acquire a new scroll range without changing the box watched by Base UI.
The Windows regression changes a fitting child from 50 to 300 pixels tall under a
100-pixel viewport. The live range gains 200 pixels while the rail and Tab stop remain as
they were. Scrolling into that range publishes both; shrinking at offset zero keeps the
last measurement until the viewport is resized. Shrinking at a nonzero offset clamps it
and publishes the new measurement. Native Code Block gutters and Sidebar focus tracking
have regression coverage for immediate updates.

At the content-only checkpoint, the exported-rail comparison reported 24 measurements
after hide/show and 36 after the browser fixture dispatched a synthetic scroll event at offset zero.
The native recorder at that checkpoint captured an idle frame in those
`grow-flush` steps. Both windows kept the last measured rail state at the preceding `grow`.

Across 84 DX12 windows and 900 recorded states, the default comparison fell from 48
to 16 fields and the authored comparison from 56 to 16. The remaining fields in both
are vertical thumb heights during the first dual-axis measurement and viewport resize.
The activity and direction comparisons still have zero differences. The native
recorder samples the viewport's actual Tab stop after the previous layout pass
settles, when both the live scroll range and the rail measurement can be observed.
The browser fixtures and comparison tolerance are unchanged.

Release validation passed 1,055 library tests and 27 Scroll Area integration tests,
with one existing library ignore. Rust formatting and strict Release Clippy passed.

## Dual-axis corner and thumb measurement

Base UI measures both current rail refs from the same layout. When the corner variables
are still zero, it subtracts the newly measured opposite rail thickness in the thumb
length calculation. It then publishes the corner dimensions. Layout applies those
insets on the next pass, while the calculated thumb length and transform stay in
place until another viewport measurement or scroll.

The native viewport measures both refs together after the overflow state has
mounted or removed the affected rails. The corner-induced layout pass uses that
sample. The track pointer handlers use the actual rail and authored thumb
dimensions with the live scroll range. Code Block uses native thin rails with live metrics.

The exported composition captures now move the viewport by one pixel and back during
each refresh phase on both platforms. Chromium 158 reproduced all 80 states from
the earlier synthetic-scroll comparison exactly, including the positions before
and after removal or remount of an exported rail. The reference records the new
capture source hash and browser version.

The core comparison covered 84 DX12 windows and 900 recorded states with zero
differences. The remaining 32 initial and resize thumb heights and the 60 exported
composition fields from the content-only checkpoint now match. Another 80 windows
matched all 672 fractional, authored-direction, duplicate-rail, and backing-scale
states at configured scales from 100% to 200%.

At those four scales, all 3,133,920 track pixel pairs stayed within two RGB levels.
The 321,120 single-scale thumb pairs and 321,304 border pairs stayed within one RGB
level. The comparison uses the existing images and thresholds.

Release validation passed 1,054 library tests and 28 Scroll Area integration tests
with one existing library ignore. Rust formatting and strict Release Clippy passed.
