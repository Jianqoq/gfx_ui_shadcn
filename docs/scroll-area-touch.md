# Scroll Area direct touch panning

The Windows viewport previously registered wheel, semantic-scroll and keyboard handlers without
a raw touch gesture. A 100 px upward swipe kept the scroll offset at zero in the isolated DX12
fixture. The official Chromium viewport moved by 85 logical px after its 15 px recognition slop.
Touch promotion in the renderer preserves ordinary taps, but it does not provide native viewport
panning. Subscribing to the primary contact addresses the missing input path.

The pan starts in the contact's original physical layout domain. It selects the nearest viewport
that can move in the requested direction and keeps that viewport for the rest of the contact. An
inner viewport already at the relevant edge can yield to an outer viewport. One that reaches the
edge during the drag keeps the gesture. Scrollbars exclude viewport panning on their original
hit path, matching the source's `touch-action: none` on tracks. Independent portal roots also
bound the traversal. Ordinary touch taps continue through native compatibility activation.

The recognizer removes the first 15 logical px once, preserves diagonal displacement and locks
near-axis starts. Movement uses logical scrolling and carries fractional offsets between moves.
The measured desktop channel uses the touch rail's maximum width. Small displays with a shorter
channel and other platform input policies remain separate checks.
[Chromium gesture configuration](https://chromium.googlesource.com/chromium/src/+/HEAD/ui/events/gesture_detection/gesture_configuration.h)
[Chromium axis snap controller](https://chromium.googlesource.com/chromium/src/+/0917ec4328dc20b59887d78f76b9f075e12e5f7f/ui/events/gesture_detection/snap_scroll_controller.cc)

This matrix covers held-contact panning and quiet releases. The recording pauses the finger
before release to separate panning from native inertial playback. Fling distance, release
velocity, simultaneous gestures and monitor-dependent behavior remain in the acceptance scope.

Windows DX12 and Chromium matched all 120 initial, held and settled states across 40 real
contact paths. The matrix covers horizontal and vertical pans, a diagonal pan, RTL, short
taps and drags on a Button, and the three nested ownership cases. The Button activated on a
tap and a movement within slop. Its activation count stayed at zero during a recognized drag.
The prior mouse, stationary-hover and descendant-focus matrices reproduced their baseline
results across 112 windows and 456 states.
[Offsets and capture hashes](screenshots/scroll-area-touch/evidence.json)

```powershell
node reference/capture-scroll-area-touch.mjs
cargo build --release --locked --features dx12 --example scroll_area_focus
./tools/capture_scroll_area_touch.ps1 -Executable target/release/examples/scroll_area_focus.exe
python tools/compare_scroll_area_touch.py
```
