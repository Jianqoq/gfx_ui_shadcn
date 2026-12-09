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

Raw Space and Ctrl+Home/End behavior remains scoped to the focused viewport. The
renderer dispatches remaining navigation through the nearest eligible viewport after
focused controls and text editors. Its default ancestor event does not currently
carry modifiers, so the descendant Shift+navigation case remains a separate gap.
Page steps use the integral 87.5% Windows viewport step. A direct position assignment
during keyboard motion shifts that path by the applied change. An explicit Instant
theme finishes it immediately. Hiding, replacing the direction or disabling the
viewport cancels its owned motion.

The Windows DX12 and Chromium matrix compared 52 paths across Nova and Vega in light
and dark mode. All settled coordinates matched exactly. The largest observed difference
between sampled time milestones was 15 ms across different presentation clocks. The
comparison also checks intermediate offsets, retained velocity on reversal, simultaneous
diagonal movement when switching axes, and untouched offsets for consumed shortcuts.
The default, styled and descendant-focus regressions retained their previous outcomes
across 108 windows and 516 states.
[Capture hashes and comparison](screenshots/scroll-area-keyboard/evidence.json)

```shell
node reference/capture-scroll-area-keyboard.mjs
cargo build --release --locked --features dx12 --example scroll_area_focus
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_SCROLL_KEYBOARD=arrow|page|home|end|space|horizontal|same|reverse|axis|shift-arrow|ctrl-arrow|child|child-space
# SHADCN_FOCUS_CASE=covers-viewport, or fractional-center-rtl for horizontal
python tools/compare_scroll_area_keyboard.py
```
