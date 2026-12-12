# Message Scroller native port

The native Provider, Root, Viewport, Content, Item and Button are available in the crate
and through `cargo gfx-ui-shadcn add message-scroller`. Message Scroller passed Windows
desktop acceptance on DX12. The four native windows match the browser's vertical and horizontal
scrolling, buttons, visibility, pending paint and sampled fade. The duplicate-ID regression and
long-transcript timing extend that evidence. Remaining differences are listed below.

The Base registry wrapper imports @shadcn/react/message-scroller. The package at the same
immutable registry commit is @shadcn/react 0.3.1. Its exact Message Scroller implementation,
unit/browser/performance tests and shared use-render source are archived under
upstream/shadcn-react-0.3.1. Git blob identities and SHA-256 contents are checked before storing
and by the registry integrity checks. The existing shadcn MIT notice applies. These are
source/reference artifacts; Rust production code will not load React, JavaScript or a browser.

## Source contracts to preserve

- The headless Provider owns position, anchoring, automatic following and visibility. Root,
  Viewport, Content, Item and Button retain separate caller-composed native parts.
- Keep the four source modes distinct: following-bottom, free-scrolling, anchored-to-message
  and settling-jump. User scroll intent and programmatic scrolling have different effects.
- Preserve the three initial positions (start, end, last-anchor), optional stable message IDs,
  explicit anchor rows, prepend preservation, and visibility in source order.
- Preserve the 8px edge threshold, 64px previous-item peek and 0px default scroll margin;
  source geometry and command tests remain the behavior oracle.
- Port all three public hooks as independent native state/command accessors. Native APIs may
  use explicit window-scoped provider handles rather than React hooks or a synthetic DOM.
- Use gfx_ui::motion for temporal execution. Preserve authored button timing/easing and avoid
  a second animation clock. Programmatic scrolling and real input must remain interruptible.
- Native scroll/layout must use the official Taffy dependency. Document upstream differences
  without local fixture geometry or a maintained layout fork.
- Check geometry, IDs and state transitions before relying on pictures. Final acceptance also
  needs real input, scrollbar/overflow, prepend/streaming, native pixel and accessibility review.

Full acceptance requires the parts, their behavior and the native evidence together.

## Actual browser oracle

The immutable Base wrapper and @shadcn/react implementation run together through a separate
Vite configuration. An exact alias resolves the archived package entry rather than changing
the global reference dependency lock or shipping JavaScript in the native library.
Four real Chromium windows (Nova/Vega, light/dark) capture 18 states each. The bounded fixture
uses 64px rows, 8px gap, 12px content padding and a 520x240 viewport frame. The real thin scrollbar
reserves 10px, including when the transcript is empty.

The 72-state sequence verifies default End, Start, explicit/nearest jumps, prepend preservation,
append without following, following a growing reply, a new turn anchor with a tail spacer,
trusted wheel release, append while away, viewport resize, missing target, short last-anchor,
empty transcript and first appended row. Scroll state, visibility/current anchor, command return
values, all actual part boxes, spacer style and button inertness/tab order are recorded. Tests
assert relationships between these states rather than accepting any successfully captured page.

The actual Chromium accessibility tree exposes Content as Log with Polite, Atomic false and
Relevant additions. This is a source contract, not inferred from the CSS or a mock DOM.
The native foundation must preserve that role without substituting atomic Status updates.

[Source browser report](message-scroller-source.json) records exact source/frame hashes and
all 72 original PNGs. tests/fixtures/message-scroller-browser.json is the full numeric oracle;
reference/capture-message-scroller.mjs and tools/check_message_scroller_source.py reproduce
and verify it. This evidence remains Source-only and does not change the native pending status.

## Native behavior foundation (parts still pending)

The native geometry and controller are independent Rust modules, not JavaScript execution or
layout replacements. Geometry consumes real measured direct-child boxes in source order.
Element keys are native identity; optional data-message-id values do not collapse duplicates,
anonymous rows, or replacement elements. Registered nested message targets can be resolved
separately without changing direct-child prepend/append classification.

The controller keeps the source's four modes and branch precedence: explicit queued jump,
first content/opening, prepend restoration, appended anchor, same-count anchor change, then
following. Resize is a separate input: growth of an existing reply must not masquerade as an
added anchored turn. A positive tail-to-zero transition alone hands an anchor back to following;
a tall turn that started with zero tail stays anchored. User input releases the held turn.
Raw edge geometry controls follow release; the published End edge is masked while following
so streamed chunks do not strobe the floating End button. Half-pixel tolerance is retained.

Effects carry a native Start/End/Position request and source scroll behavior. The native adapter
must install tail space before the physical viewport clamps the request, report actual scroll
positions afterward, and execute temporal behavior through gfx_ui Motion. The controller owns
no timers, clocks, render loop, layout engine, or animation sampler. Visibility work remains a
separate opt-in query, never an unconditional per-frame transcript walk.

Semantic/edge tests cover asynchronous target precedence, stale unregister, nested targets,
prepend preservation/native anchoring no-op, single/batched turn anchors, interruption, tail
handoff, changed opening, fractional drift, invalid-update atomicity, and all source alignments.
A separate test replays the exact authored browser command sequence against all four actual
browser windows (72 states). Only the captured intrinsic content/viewport bounds enter as
measurements; expected positions, spacer sizes, edge flags, and visibility are assertions.

This is not native visual acceptance. Root, Viewport, Content, Item, Button, provider lifetime,
Motion wiring, real native input, and image/interaction comparison still need integration.
The registry therefore remains pending and this entry is not offered by the source installer.

The scroll synchronization API also receives the measured physical scroll extent, after the
adapter installs tail space. A failed-first regression caught a 472px old extent being retained
when the native viewport actually became 608px. Passing only the new offset would leave a stale
maximum for later jumps. The fix replaces the measured extent atomically with the offset rather
than deriving or guessing platform overflow; tests use the public synchronization API.

Native integration must retain logical subpixel positions for intent/epsilon decisions. The
current low-level ScrollController offset/watch_offset are painted, floored values, so they are
not an adequate logical-position input to this controller. Verify a precise framework access
path before wiring the viewport; do not compensate by rounding geometry or changing the epsilon.
Publish initial pending-scroll visibility only after the native scroll effect is actually
installed, with tail-space layout settled before clamping. Native window tests must catch
initial flashes, resize/scrollbar interaction, and interruption during Motion playback.

## Native part integration in progress

The native headless Provider and caller-owned Root, Content and Item now exist. Root clips its
normal children; Content has intrinsic column height, a full-height minimum and the native
non-atomic Log role. Its generated LayoutSlot::After spacer remains after dynamically inserted
rows without altering authored order/ownership. Item preserves optional ids, explicit anchor
attributes, zero minimum width and nonshrinking row layout. No avatar/message content is invented.

Provider handles are window-scoped and reject foreign contexts or actual owner retirement.
Row ref registration follows element identity and the source's last registration winner.
Reapplying identical props does not re-register an old row; stale cleanup cannot delete a newer
row with the same text id. An element moved between providers retains weak lifetime records so
actual unmount can retire its handled-anchor identity in every provider that saw it.

Failed-first native regressions caught premature publication from rejected dynamic candidates,
old content refs replacing newer refs, same-id reconfiguration stealing the current winner, and
a reactive subscriber re-entering while the model was still borrowed. The fixes stage candidate
refs until the framework's after_prepare hook sees adopted children, guard identity during cleanup,
skip unchanged bindings, and snapshot/drop the model borrow before notifying. A generation guard
lets nested newer publication win the remaining state fields. These fix the ownership/publication
roots rather than restoring guessed snapshots after failure.

Nested native mutations submitted inside a candidate setup become eligible on the next safe
mutation phase. Tests explicitly drive those two real semantic frames; the settled semantic helper
only retries layout invalidation and is not a drain-all mutation/event loop. Part integration uses
the existing framework hooks and preserves this boundary.

These are native semantic/layout tests, not GPU or input acceptance. Viewport scrolling/physical
metrics, Motion execution, the floating Button parts and the full public hook surface remain
unfinished. The component stays pending until the complete native composition and actual-window
comparison exist. The renderer dependency now includes native Log semantics and precise logical
scroll position observation; Taffy/Cosmic remain their official dependencies.

Content refs also use an ordered pending queue. Another failed-first native test showed that
separate dynamic batches can adopt an earlier Content and reject a later one in the same safe
phase. One pending scalar slot discarded the accepted earlier ref when cleanup removed the
later failed ref. Keeping per-element queued refs preserves that earlier adoption and still lets
the last accepted ref win. This is a lifecycle/commit fix, not a layout or timing workaround.


## Native viewport checkpoint

The native Viewport now composes the existing Core ScrollBarY with an ordinary intrinsic Content
and a private Source-transparent frame. Core alone owns wheel sensitivity, thumb drag, physical
clamping and exact logical positions. Scrolling updates that frame's scene transform, not its
Taffy layout or message contents. The client paint/hit clip excludes the stable 10px gutter;
portal traversal remains separate. Geometry comes from committed native boxes and actual overflow,
including the generated tail only after ordinary layout has installed it.

Natural row/viewport size changes and direct child-list changes are distinct controller inputs.
Passive attribute observation does not invent a resize or re-arm following after a no-scroll user
gesture. Tail changes defer their scroll request until the actual overflow is remeasured. Commands
never clamp against a guessed height. Context transfer clears the previous viewport geometry and
window/owner identities still guard stale refs.

Failed-first native regressions and actual-window input exposed three integration roots:

- Keyboard defaults were absent. Home/End, arrows, page keys and Space now use the same source user
  intent boundary; descendants retain their own editing keys. Wheel and semantic scroll intent
  cancel movement before the existing Core handler applies its delta exactly once.
- Core positions its rail against the complete parent extent, independently from authored Taffy
  insets. Passing only the gutter width drew the thumb at the leading edge. Passing the real full
  viewport width fixes both paint and hit geometry. Metric changes also reproject the child scene
  in the same frame even when the offset stays zero; this does not run another layout algorithm.
- Root omitted the pending-scroll attribute even though Viewport/provider exposed it. Both parts
  now publish the same source lifetime, with a regression for initial and settled empty content.

Native Motion owns smooth movement and the exact source 180ms autoscrolling flag. The browser leaves
smooth movement duration to the user agent, so the native platform policy uses 300ms CSS ease.
User input cancels the accepted track; Instant policy snaps to its accepted target, including when
changed mid-flight. This introduces no component-local clock. Autoscrolling makes the native thumb
transparent without changing its input extent.

Release semantic tests exercise real native overflow, default end position, explicit row jumps,
prepend preservation, no-follow append, streaming growth, tail-before-clamp ordering, trailing rail
placement, zero-offset resize projection, context transfer and Instant/motion behavior.
`examples/message_scroller.rs` is the actual Windows window/input checkpoint. Its captured native
geometry is compared to seven matching phases of the immutable browser fixture in each of Nova/Vega
and light/dark. Extra wheel/Home/End phases exercise real native event routing.
`tools/compare_message_scroller_viewports.py` checks original PNG hashes and explicit scope; this is
not a full-component approval. The archived results are in `message-scroller-viewport-native.json`.

This viewport checkpoint preceded the floating Button and reactive subscriptions below.
Bottom fade, horizontal overflow and pending-paint visibility were still open.


Reapplying a Viewport with the same provider now distinguishes provider identity from live theme
source identity. A failed-first native test showed that the early return ignored a replacement
Instant policy. Unchanged sources remain a no-op; replacing visual sources rebinds only those
subscriptions and preserves controller layout, anchor handling and scroll history. A genuinely
new provider retires held requests and measurements from the previous context.

Actual thumb gestures showed that the renderer started measuring the drag on the first move.
Commit `18b716b305bcdcfce47dae6f5fc67894b5e3c52a` fixes the origin at pointer-down. The dependency
and lockfile pin renderer merge `b46929979e46bb45311b1b13ca3f9bec1d9d4a8c`, which includes that fix
and the Motion parity fixes from `78aaea93`. Both axes now produce the
same distance for the same gesture regardless of recognition event spacing. Core's actual drag
algorithm regression failed before the fix; its 1,645 release unit/integration tests, four doc
tests, format and strict Clippy passed afterward. No component offset compensation was added.

Large-transcript scan/allocation acceptance remains open in addition to the remaining parts.
This viewport checkpoint does not approve the whole component's performance or visual parity.


A further failed-first real-window scenario started an actual smooth track, observed an
intermediate presented position, then dragged the native thumb back to the top. The old track
continued to its end afterward. Scrollbar thumb/rail pointer-down now cancels accepted movement
and releases reading intent, matching native browser gesture interruption. Wheel/semantic intent
is also observed on scrollbar chrome, whose own handler may consume the entire delta before it
reaches the viewport ancestor. Core still applies the one physical delta; the observer only
cancels movement. The permanent window scenario covers full thumb travel, mid-motion interruption
and presented smooth completion.


### Verified checkpoint evidence

On the final locked renderer revision, the component library's 906 release unit/integration tests
passed (five existing, documented upstream layout ignores), with doc tests, format and strict
all-target Clippy clean. Four actual Windows captures produced 56 original PNGs. The differential
check passes 28 matching official browser states and 324 boxes; separate real native input phases
cover wheel, Home/End, full thumb travel and mid-Motion interruption, with four presented smooth
completions. Each run records an observed intermediate Motion position, final binary SHA-256,
original PNG SHA-256 and the relevant native source/dependency fingerprints.

These numbers describe the earlier viewport run. The report now includes the floating Button
checkpoint below. The source inventory remains at 46 in progress, 18 pending and zero fully
verified. App replacement and legacy component retirement still require the complete port.


## Floating Button and reactive subscriptions

The native MessageScrollerButton places its caller-owned view in an absolute centering frame.
The frame is transparent to Source parent selectors. The view owns its native hit, focus,
accessibility and data attributes. The built-in view reuses Button metrics, focus and variant
recipes with the scroller's background, hover and border tokens. Start and End default to the
same glyph with Start rotated around its measured icon box. They scroll smoothly by default.

The shared native Motion tracks run the Source opacity, scale and vertical offset transitions.
Entry uses 200ms cubic-bezier(0.23, 1, 0.32, 1) and exit uses 400ms
cubic-bezier(0.7, 0, 0.84, 0). A separate offset contribution preserves the 1px press shift.
A frame-size measurement sets the transform center. The transformed scene uses the already
laid-out geometry. The theme's Instant policy applies the targets immediately.

Once its edge becomes inactive, the view leaves the hit and accessibility trees and Tab order
immediately. Its exit can still paint. The activation callback can veto the default scroll and
retain focus. Custom native views can use render_state and wire activation to their own action.

Provider watch_scrollable and watch_visibility publish the current snapshot and later changes.
Their leases retire when dropped or when the native consumer unmounts. Visibility has an opt-in
reader whose lifetime governs geometry scans. Subscribers receive a snapshot after the provider's
model borrow ends, so application callbacks can reenter the component.

Two failed-first native tests identified lifetime roots. Dropping the private frame's data provider
too early removed the metadata that identifies the frame as Source-transparent. The Viewport and
Button now retain those registrations for the life of the frame. A separately owned Button also
retained an active edge after its Provider unmounted. Provider retirement now clears edge and
visibility publication and rejects obsolete activation. The tests cover both real native layout
and separate native owner removal.

The browser button oracle records actual Nova/Vega light/dark geometry and computed styles for
default, hover, press, click, Tab and Space. The native window capture matches the six phase
positions and both button and glyph rectangles. The native scenario also checks immediate removal
from the accessibility tree, Tab focus, Space activation and click veto. The scripts and frozen
evidence are [browser capture](../reference/capture-message-scroller-button.mjs),
[button oracle](../tests/fixtures/message-scroller-button-browser.json) and
[native comparison](message-scroller-viewport-native.json).

The final run passed 910 release tests with five existing upstream-layout ignores, plus format
and strict all-target Clippy. Four real windows produced 80 original PNGs. The viewport comparison
covers 28 states and 380 rectangles. The floating-button comparison covers 24 states and 96
button and glyph rectangles.

## Viewport alpha fade and initial presentation

The bottom fade samples the authored CSS ease-in-out through Motion over the last 96 logical
pixels of real vertical overflow. Its full depth is 12% of the viewport's border box, capped at
40px. A shorter scroll range begins partway through the same reveal. At the bottom, or when
there is no overflow, the viewport paints directly.

The complete ordinary viewport paint, including its scrollbar, is isolated during a fade. A
destination-in blend uses a mask that stays opaque above the bottom band. The parent backdrop
and floating sibling buttons stay intact. The GPU interpolates the ramp from four corner values.
The retained gradient and layer revisions stay stable while their size and projection are stable.
A fractional clip at the start of the band attenuated the mask before the ramp, leaving a
one-pixel seam in the native window. Both the mask fill and blend now span the viewport. The
pixel regression checks the ramp boundary as well as full, partial and zero fade depth.

The initial visibility flag belongs to the presented viewport. Previously the controller could
clear it when deciding a scroll request, and any command or new subscriber could publish that
decision before the scroll was applied. The pending viewport could also still paint and appear
in the accessibility tree. Viewport finalization now publishes the opening only after the
physical offset is applied. Paint, hit, focus and accessibility gates follow that flag.
Measurements remain available while pending, including for an opening that must wait for a
layout retry. The real native window starts with a deferred transcript and verifies that rows
have geometry while they are absent from the screen and the accessibility tree.

The final build on renderer b4692997 passed 913 release tests with five existing ignores,
format and strict all-target Clippy. Four actual native windows archived 84 original frames.
The comparator checked 88 pixels across the fade depths and 12 pixels in the pending scene,
alongside the established geometry and input cases. See the [native report](message-scroller-viewport-native.json).

## Native horizontal overflow

The browser uses horizontal overflow auto through the viewport's vertical overflow declaration.
A stable vertical gutter takes 10px from client width. The bottom gutter takes 10px from client
height only when the content overflows horizontally. A real browser run with native scrollbars
enabled finds the boundary at a 499px first row in the 520px fixture. At 498px the bottom stays
clear. At 499px the client height drops from 240px to 230px and horizontal travel is 1px.

Previously the viewport discarded the measured inline range by keeping horizontal overflow
hidden and supplying only vertical scroll metrics. The viewport now starts with an unreserved
Taffy layout and uses its reported overflow to decide whether to reserve the bottom gutter.
It waits for that second layout before publishing extents or clamping either controller.
Changes to authored layout, outer size and child adoption reopen the measurement. When the
reserved height changes a descendant's width, the first layout still decides whether space is
reserved. This keeps consecutive retries from alternating the gutter.

Core owns both rails and their drag, wheel and clamp policies. The rails share the final client
and content extents, leave the corner free, and use the existing native thumb palette and hover
policy. The body projects its actual logical offsets on both axes and clips to the final client
rectangle. Vertical row measurements are taken in viewport coordinates, which keeps a
horizontal translation out of the vertical anchor math even when the viewport is transformed.
ArrowLeft and ArrowRight move the inline position without changing the source's vertical
follow intent. Wheel and semantic input over either rail follow the same viewport route as
content input. This lets the viewport apply Chromium's Shift+wheel axis policy before either
rail handles the event. Shift+wheel redirects vertical-only wheel input to the horizontal
controller, including when there is no horizontal overflow. Thumb dragging and rail paging
continue to use the native rail handlers. Unused deltas stop at the viewport boundary.
The Windows event entry point also normalizes rightward hardware tilt to leftward content
motion, so a physical right tilt increases the logical horizontal position.

The four-theme browser capture uses trusted keyboard, wheel and thumb drag input. The native
comparison checks both offsets, all four viewport and scroll extents and the first row's
projected geometry at twelve stages per theme. Shift+wheel is exercised over the content, over
the vertical rail and after overflow disappears. The window test also exercises a wheel event
larger than the available range and checks that its remainder stays inside the viewport.
The component tests cover one-pixel overflow, range growth, range collapse, and a horizontal
bar with no vertical overflow. See the [browser oracle](../tests/fixtures/message-scroller-horizontal-browser.json)
and [native report](message-scroller-viewport-native.json).

The LTR build on renderer f5ddbf07 passed 935 workspace release tests with five existing
ignores, format and strict all-target Clippy. Four real native windows archived 132 original
frames, including 48 horizontal comparisons.

## RTL scrolling and source installation

MessageScrollerViewport::inline_direction binds the existing Taffy direction on the Viewport,
private frame and Content. Taffy resolves the measured left gutter and the alignment of
oversized rows. The viewport clips content to that measured client rectangle. Both native
scrollbars move into the measured strips and leave the bottom-left corner free in RTL.
Caller-authored descendants retain their native layout and text direction settings.

Previously both rail placement and body translation assumed a left-hand scroll origin.
In RTL the browser starts at the right and reports a negative scrollLeft while scrolling
toward the left. The rail and native drag retain physical coordinates from the left.
The component subtracts the current inline origin when it exposes and projects that
position. Resizing preserves the signed scroll position and clamps it to the new measured
range. Changing direction clamps the previous signed position to the new inline start.
Physical wheel, keyboard and drag commands continue to use the shared native controllers.
See the [CSSOM View scrollLeft rules](https://drafts.csswg.org/cssom-view/#dom-element-scrollleft).

The trusted Chromium run and native windows compare both directions across the four
themes. The RTL cases cover the one-pixel threshold, arrows, wheel, Shift+wheel over
the left rail, native thumb drag, range shrink, clamping and live direction changes.
The native unit regression also checks the actual client clip and both rail rectangles.

The source installer copies the six native parts with their controller, geometry, input,
Motion and subscription support. Its integration test installs the component through
the Cargo subcommand into a separate application, builds it under a custom namespace,
and exercises both scroll commands and visible-row state on the installed composition.
The pinned export count, native module, semantic tests and visual evidence are tracked
in the [registry](../upstream/manifest.json).

The four final windows archive 180 original frames, including 48 LTR and 48 RTL horizontal
comparisons. The release workspace passed 936 tests with five existing ignores.

## Visible rows use the measured scrollport

The former provider computed visible IDs with the strict, vertical-only fallback. In the real
pinned browser, the observer includes a row touching the reading line or any client edge.
A one-pixel gap excludes the row. A top margin that consumes the entire viewport height
collapses the observation rectangle at the reading line. The native viewport now projects
both scroll offsets through the measured client, applies the reading-line inset and tests
inclusive rectangle intersections. Current anchor still follows the block-axis reading
line and authored row order. [Intersection Observer intersection rules](https://www.w3.org/TR/intersection-observer/#dom-intersectionobserverentry-isintersecting)

The exact original failure is now a native regression. With a 64px viewport and no bottom
padding, the browser and native viewport both report scrollTop 516px and include m8 where
its bottom touches the reading line. The regression also exercises a 1px gap, a shorter
client and the viewport bottom edge. Trusted horizontal input moves a clipped row into view
without changing the vertical position in either LTR or RTL.

A visibility lease added after a native viewport is active requests a frame and receives
the next measured snapshot. Commands and setting changes preserve the last snapshot until
the viewport publishes fresh geometry. Edge callbacks can reconfigure the reading line
without publishing a stale snapshot calculated from its old settings. With no visibility
readers, the viewport builds no observation-rectangle list.

A direct transcript row is measured once per viewport update. It supplies the layout
controller, direct command resolution and the observed rectangle. The secondary command
table now contains only nested targets, which retain real measured jumps after adoption.
The layout and subscription regressions exercise this routing without using a timing bound.

### Duplicate message IDs

In the browser's initial registration, visibility for a message ID comes from the last
registered element. The result then lists each direct child whose ID is visible, in document
order. The previous viewport intersected every duplicate independently. It reported an older
row as visible while the row used by `scroll_to_message` was still below the scrollport.
On subscription the native viewport observes the current registration for each ID. Registered
nested items can supply visibility when their ID also appears on a direct row. Commands such as
`scroll_to_message` always target the latest registration.

The browser keeps observing the older element when another registers under the same ID during
a subscription. Using only the command target lost updates from the old element. With a 56 px
first row, appending an offscreen duplicate and scrolling down 20 px reproduced this bug. The
browser reported both matching rows and the native viewport omitted both.

The native observer now records the order of overlapping registrations for that subscription.
On a settled frame, the first report for a new element and subsequent changes in intersection
or threshold band update the shared ID in registration order. The ratio uses the area inside
the ancestor clips and scrollport divided by the original border-box area. Contact at zero area
is distinct from a gap. An intersecting empty target is fully visible. The thresholds are 0%,
1%, 50% and 100%. Only intersecting targets need an entry in the current geometry map.

Removing the current registration clears membership immediately. An earlier observed element
can change it again when crossing a threshold. Removing an older element delivers its exit
without unregistering the current command target. Releasing the last reader or changing the
viewport discards the observation history. Candidate registrations only participate after adoption.

The [Chrome recording](../tests/fixtures/message-scroller-registration-browser.json) contains
four initial-registration states, seventeen live states and six older-element removal states.
The native tests replay each action and compare position, anchor and the ordered ID list.
Run `node reference/capture-message-scroller-registration.mjs` to repeat the browser sequence.

The [pinned browser cases](../reference/message-scroller-visibility-cases.mjs) and the
[native report](message-scroller-viewport-native.json) compare visible IDs, current anchors,
both scroll offsets, the client rectangle and target bounds. They exercise 40 observer
states across Nova and Vega in light and dark modes. The four DX12 windows also record 16
steps with a repeated ID. At the start, the first message appears once in the visibility
list. Adding an offscreen duplicate removes the ID. One wheel step moves the first message
across the reading line and the ID appears twice. Scrolling to the end preserves both
occurrences in transcript order. All 220 original frames remain byte-identical.

### Intermediate container clipping

Visibility used the registered target's border box and the scrollport, which kept an ID visible
even when a container between them clipped the target. With a visibility subscriber, the viewport
now reads committed presentation geometry from its ordinary scene traversal. It intersects each
observed target with the intervening native padding-box clips before applying the scrollport and
reading line. Direct children share the content's ancestor clip chain. Nested targets use their
own chain. Scroll commands, anchor measurements and duplicate registration still use the original
row geometry and winner. The presentation buffer is active only while visibility is observed.

The six Chromium cases cover direct and nested clips independently and together. A one-pixel gap
removes the ID, while edge contact stays visible. A nested registered duplicate determines the
shared ID's visibility even when its older direct row remains on screen. The native regression
also checks that clipping leaves the original row and target geometry intact. [Browser fixture](../tests/fixtures/message-scroller-clips-browser.json)

The four current DX12 windows match all 40 existing browser visibility states. All 220 captured
frames have the same bytes as the previous Windows evidence. With an active visibility subscriber
and 2,000 simple rows, five alternating runs before and after the change measured a typical CPU
viewport update of 1.252 ms and 1.442 ms respectively. The median of each run's p95 was 2.005 ms
before and 2.169 ms after. The timing includes the new geometry capture and excludes GPU work.

### Long transcript timing

The opt-in Release test runs 64 steady scroll commits per size. It uses the real native viewport,
simple retained rows with distinct IDs, and a live visibility subscriber. It times the viewport's
scene update after Taffy has computed layout, including additional viewport passes for the same
commit. Each column gives the median of three runs with the live registration fix.

| Rows | Median | p95 |
| ---: | ---: | ---: |
| 100 | 0.049 ms | 0.050 ms |
| 500 | 0.283 ms | 0.290 ms |
| 1,000 | 0.586 ms | 0.593 ms |
| 2,000 | 1.194 ms | 1.220 ms |

At 2,000 rows the previous three runs had medians of 1.117, 1.051 and 1.654 ms.
The new medians were 1.194, 1.171 and 1.198 ms. The difference between the two batches
was 0.077 ms, within the variation of the first batch. The Release regression uses a 16 ms
median backstop. GPU presentation and heavy streaming content have separate costs.

```sh
cargo test --locked --release --features dx12 --lib message_scroller::viewport::performance_tests::steady_scroll_stays_sub_frame_with_two_thousand_native_rows -- --ignored --exact --nocapture
```

### Remaining differences

The Windows measurements cover rectangular native child clips and settled observer updates.
Intermediate React callbacks between two native frames, positioning-only masks and
nonrectangular clipping can produce different visibility histories. Platform scrollbar
rasterization, descendant RTL text, rich streaming performance, touch and other native
platforms remain outside the comparison.
