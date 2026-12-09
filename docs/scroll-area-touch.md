# Scroll Area touch panning and inertia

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

The direct-pan matrix pauses the finger before release to isolate held-contact panning and
quiet releases.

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

## Release inertia

The direct pan used to discard the gesture at pointer-up. In the Windows DX12 fixture a
100 px quick swipe scrolled by 85 px after slop, then stayed there through the 800 ms sample.
The Scroll Area now derives release velocity from Win32 pointer timestamps. Busy frames can
delay input dispatch without making equally spaced hardware samples appear simultaneous.
Missing or stale timestamps leave the release at the direct-pan offset.

Each contact stores at most 20 samples. A quadratic fit recovers the signed velocity at the
latest move, with a linear fit for two samples. It uses the last 100 ms, resets after a
40 ms gap between moves and suppresses inertia at an 80 ms release gap. The recognized rail
and the viewport's CSS direction determine the final velocity axes.

Keyboard and touch inertia share the viewport's existing Motion binding. A fling samples
the desktop curve before clamping each position against live scroll bounds. Reaching an
edge keeps the original gesture owner. A new contact in the same window, keyboard
navigation, direct scroll assignment and the instant motion policy can stop the fling.
The instance retires the curve as soon as every moving axis hits its boundary.
[Chromium velocity tracker](https://chromium.googlesource.com/chromium/src/+/main/ui/events/velocity_tracker/velocity_tracker.cc)
[Chromium desktop deceleration curve](https://chromium.googlesource.com/chromium/src/+/main/ui/events/gestures/physics_based_fling_curve.cc)
[Win32 pointer timestamps](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-pointer_info)

The differential fixture uses the same input samples and explicit time offsets in Chromium
and Windows. It records both default Chromium behavior and a run with Chromium scroll
prediction disabled to isolate the release curve. Windows fast vertical scrolling settles
at 274 px, and the held release stays at 85 px. Chromium's default prediction produces
279–282 px and 93 px respectively in this recording. At most 8 px separate the settled
offsets along any axis across the default matrix. All 28 paths match exactly with
Chromium prediction disabled. The nested case stays at `[60, 200]`
outside and reaches `[50, 258]` inside in both engines. The prior 40 direct-pan paths
reproduced all 120 states. All 52 keyboard paths still match their settled coordinates
with the shared binding.

A Nova light trace isolated the prediction difference. Turning off only
`ResamplingScrollEvents` produced 274 px for the quick release and 85 px for the held
release. Turning off only `ResampleScrollEventsForFling` produced 280 px and 93 px.
The held release has no inertia, so prediction during active finger motion accounts
for its 8 px discrepancy.

Simultaneous gestures, prediction, mixed input sequences and real monitor DPI transitions
require separate acceptance.

[Chromium scroll prediction](https://chromium-review.googlesource.com/c/chromium/src/+/7676337)
[Windows and Chromium offsets](screenshots/scroll-area-fling/evidence.json)

```powershell
node reference/capture-scroll-area-fling.mjs
node reference/capture-scroll-area-fling.mjs --without-prediction
cargo build --release --locked --features dx12 --example scroll_area_focus
./tools/capture_scroll_area_touch.ps1 -Executable target/release/examples/scroll_area_focus.exe -Fling
python tools/compare_scroll_area_fling.py
python tools/compare_scroll_area_fling.py --without-prediction
```

## Interrupting touch inertia

In the first mixed-input trace, a touch elsewhere in the window stopped Chromium at
179 px. The native viewport continued to 274 px because it checked only the route
under the new contact.

The window's scroll viewport registry holds a weak reference to the active touch fling.
A raw touch down consumes that reference before selecting a route for direct panning.
When the reference points to a running fling, the contact claims its compatibility click.
The touch used to stop a moving view can still become a pan after recognition. A subsequent
tap can activate a button normally. A finished fling or a viewport now animated by a
keyboard step leaves regular taps available. Separate windows have separate registry entries.
[Chromium fling cancellation](https://chromium.googlesource.com/chromium/src/+/main/components/input/fling_controller.cc)
[Chromium touchscreen tap suppression](https://chromium.googlesource.com/chromium/src/+/main/components/input/touchscreen_tap_suppression_controller.cc)

All 16 Windows DX12 paths matched the interruption behavior in Chromium with and without
prediction. The paths cover the original viewport, a blank spot, a button, and a nested
viewport interrupted by a touch on its outer viewport. Neither runtime moved between
its post-touch and settled snapshots. All four interrupting button taps left the activation
count at zero, and each follow-up tap incremented it once. The absolute stop positions
use independently timed presentation and snapshot paths. In the blank-spot case Windows
stopped between 191 and 200 px, short of the uninterrupted 274 px.
[Recorded input and stop states](screenshots/scroll-area-fling/interruption-evidence.json)

```powershell
node reference/capture-scroll-area-fling.mjs --interruptions
node reference/capture-scroll-area-fling.mjs --interruptions --without-prediction
cargo build --release --locked --features dx12 --example scroll_area_focus
./tools/capture_scroll_area_touch.ps1 -Executable target/release/examples/scroll_area_focus.exe -Interruptions
python tools/compare_scroll_area_fling.py --interruptions
python tools/compare_scroll_area_fling.py --interruptions --without-prediction
```
