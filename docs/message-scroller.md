# Message Scroller native port

Status: pending. Pinning behavior sources does not constitute a native implementation.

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

The component remains pending until its working native parts and semantic/native evidence exist.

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
