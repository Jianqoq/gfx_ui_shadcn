# Scroll Area keyboard motion

The old viewport handler assigned the final offset immediately. A native Windows DX12
capture moved from 100 to 140 logical px in roughly 1 ms after ArrowDown. The pinned
shadcn viewport in Chromium traversed intermediate offsets and reached 140 in roughly
145 ms under the same starting geometry.

The replacement uses one owner-scoped numeric Motion binding. Its sampled progress
drives both viewport axes and publishes logical-pixel offsets through the existing
scroll transform. A key arriving during playback extends the pending destination.
Motion supplies the displayed position and signed velocity for retargeting, including
the short continuation in the original direction during a reversal. A new direction
can change one axis while carrying the previous target on the other axis. The curve's
150 ms default, control points and retarget duration follow the desktop Chromium
keyboard animator. [Chromium scroll curve](https://chromium.googlesource.com/chromium/src/+/HEAD/cc/animation/scroll_offset_animation_curve.cc)

The renderer delivers arrows, page navigation, Space, Home and End with the original press
modifiers to the nearest eligible viewport after shortcuts and focused controls. A focused
button owns its Space and Enter activation, including Space repeats. Control+Home and
Control+End scroll either from the viewport or an eligible descendant. Shift+Space
pages up. Shift with an arrow, Page Up, Page Down, Home or End leaves the offset unchanged.

Previously the focused viewport handled Space directly, so a press at its boundary never
reached an outer viewport. Space and Shift+Space now use the existing physical ancestor scroll
route and stop at the first viewport that can move. This keeps portal and modal boundaries
on the same path as other keyboard scrolling. The nested regression checks both boundary
directions, room remaining in the inner viewport, Control+Space and unchanged focus.
Run `scroll_area_focus` with `SHADCN_CAPTURE=1` and `SHADCN_SCROLL_KEYBOARD` set to
`space-nested-bottom`, `space-nested-top`, `space-nested-room-down`, `space-nested-room-up`,
or `space-nested-control`. `child-space-repeat` with `SHADCN_FOCUS_CASE=covers-viewport`
checks that repeats produce one activation on release and no viewport movement.

The old Windows build stayed at `[170, 258]` for Space at the bottom and `[200, 0]` for
Shift+Space at the top. The corrected DX12 build matches Chromium 158 at `[308, 258]` and
`[62, 0]` respectively, in `[outer, inner]` logical pixels. The remainder and shortcut cases
also match with focus preserved. All 40 native keyboard checks pass across Nova and Vega in
light and dark mode, including focused-button activation and repeated Space presses.

Previously, a viewport read Shift from its own raw handler, so the same press from a child
arrived without the modifier. The renderer also rejected Control before checking the key.
This caused unintended 40 px arrows and 138 px pages from a focused button and prevented
Control+Home and Control+End from reaching the viewport. The shared route now carries the
actual key state and delivers both Control combinations through the same default action.
[Chromium keyboard rules](https://chromium.googlesource.com/chromium/src/+/861ffbfabd58ded5869bb89b56b18779d2a31811/third_party/blink/renderer/core/input/keyboard_event_manager.cc#59)
Page steps use the integral 87.5% Windows viewport step. A direct position assignment
during keyboard motion shifts that path by the applied change. An explicit Instant
theme finishes it immediately. Hiding, replacing the direction or disabling the
viewport cancels its owned motion.

The original Windows DX12 and Chromium matrix compared 52 paths across Nova and Vega
in light and dark mode. All settled coordinates matched exactly. The largest observed difference
between sampled time milestones was 15 ms across different presentation clocks. The
comparison also checks intermediate offsets, retained velocity on reversal, simultaneous
diagonal movement when switching axes, and untouched offsets for consumed shortcuts.
The default, styled and descendant-focus regressions retained their previous outcomes
across 108 windows and 516 states.
[Capture hashes and comparison](screenshots/scroll-area-keyboard/evidence.json)

The modifier regression extends the comparison to 92 Windows DX12 and Chromium paths.
All initial and settled coordinates and all button activation counts match. The original
focus owner stays focused in every case. Space, Shift+Space and Enter activate the
focused button exactly once across all four style and color-mode combinations.
The same pinned build repeated the descendant-focus matrix. All 228 states across 76
windows retain their browser-matching focus, geometry and scroll offsets.

The timing comparison passed with a maximum sampled difference of 32 ms. An initial
PageDown run differed by 38 ms at the 75% milestone. The browser had a 54 ms sampling gap
around that point, and both runs reached the final offset at 144 ms. The native resample
passed under the existing tolerance.
[Modifier regressions, offsets and capture hashes](screenshots/scroll-area-keyboard/modifiers-evidence.json)

```shell
node reference/capture-scroll-area-keyboard.mjs
cargo build --release --locked --features dx12 --example scroll_area_focus
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_SCROLL_KEYBOARD is the operation from each browser fixture report.
# SHADCN_FOCUS_CASE=covers-viewport for most operations,
# fractional-center-rtl for horizontal, and partial-rtl for child-shift-left.
# Run the built example for each style, mode and operation in the fixture.
python tools/compare_scroll_area_keyboard.py
```

## Wheel input during keyboard motion

The native viewport used the same offset assignment for a default wheel and for explicit
scrolling. That shifted the active keyboard curve by the wheel delta. A 40 px wheel step
during an ArrowDown animation moved the native stop from 140 to 180 px. Chromium accepted
the wheel offset and delivered its scroll event, and the presented keyboard path still
settled at 140 px. Chromium handles compositor offset updates separately from assignments
that adjust an active scroll animation.
[Chromium scroll offset routing](https://chromium.googlesource.com/chromium/src.git/+/88c928788852dad1fa6cdd43a2560dcda5d9b2b1/third_party/blink/renderer/core/scroll/scrollable_area.cc#358)

The viewport still accounts for the wheel delta that fits in its current range and reports
per-axis scrolling activity. During its own keyboard animation, the viewport continues to
present the keyboard path on both axes. A viewport that accepts no movement leaves
the wheel event available to an enclosing viewport.
A wheel over the scrollbar applies the source's explicit position assignment and shifts
the curve. A wheel in a different viewport or after keyboard completion scrolls normally.
[Base UI 1.6.0 scrollbar wheel handler](https://github.com/mui/base-ui/blob/v1.6.0/packages/react/src/scroll-area/scrollbar/ScrollAreaScrollbar.tsx#L103-L139)

Across Nova and Vega light and dark, the native baseline had 20 settled-offset differences
in 40 paths. The corrected build matches all 40 paths for initial and settled positions,
focus, per-axis activity and the allowed position progression between frames. This includes
same-axis and opposite wheel input, LTR and RTL cross-axis input, a wheel after the animation,
the scrollbar route, an independently scrolling nested viewport and wheel chaining at its edge.

The 92 earlier keyboard paths also pass at the same timing tolerance. The archived
Nova light PageDown reference had a 54 ms gap across the 75% milestone. Three Chromium
recaptures reached the sampled milestone at 103 to 106 ms. The native sample reached
it at 98 ms. The current fixture uses the first new measurement at 104 ms, from the
same browser and source bytes. The archived modifiers evidence still describes its
original fixture.
[Offsets, capture hashes and baseline differences](screenshots/scroll-area-keyboard/wheel-evidence.json)

```shell
node reference/capture-scroll-area-keyboard-wheel.mjs
cargo build --release --locked --features dx12 --example scroll_area_focus
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_SCROLL_KEYBOARD_WHEEL is the id from each case.
python tools/compare_scroll_area_keyboard_wheel.py
```

## Wheel routing at viewport edges

Two assumptions in the content wheel handler caused visible jumps. It mapped native
wheel axes directly even with Shift held, and forwarded the unused portion of a clamped
step to the parent. In one nested example the child had 8 px of room. A 40 px step
moved the child those 8 px and also moved the parent by 32 px. The browser moved
only the child. The next step at the limit could move the parent.

The viewport now redirects a vertical-only Shift wheel to the horizontal axis.
It keeps both physical axes when both are present. If the viewport accepts any
movement, it consumes the original wheel event on both axes. Otherwise the next
viewport can handle that event with the original modifiers. The explicit Base UI
rail listeners still use their own axis. Semantic and programmatic scrolling
continue to report exact pixel displacement.

The [routing cases](../tests/fixtures/scroll-area-wheel-routing.json) cover both
Shift directions, each explicit rail, horizontal and vertical limits, and diagonal
input. Before the change, eight of fourteen Nova light scenarios differed from
the browser. After the change all 56 Windows DX12 runs across Nova and Vega
in light and dark mode matched the Chromium offsets and retained focus.
The same build also passed the 40 mixed keyboard and wheel paths above.
Run the following after building the Release DX12 focus example. Omit the
executable to check just the browser fixture.

```shell
node reference/capture-scroll-area-wheel-routing.mjs target/release/examples/scroll_area_focus.exe
```

[Windows and Chromium results](screenshots/scroll-area-keyboard/wheel-routing.json)
