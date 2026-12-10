# Scroll Area touch panning and inertia

The Windows viewport previously registered wheel, semantic-scroll and keyboard handlers without
a raw touch gesture. A 100 px upward swipe kept the scroll offset at zero in the isolated DX12
fixture. The official Chromium viewport moved by 85 logical px after its 15 px recognition slop.
Touch promotion in the renderer preserves ordinary taps, but it does not provide native viewport
panning. The native touch observer supplies the missing input path.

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

Each changed pointer contributes a sample for every active contact. Earlier notifications
sample a contact at its previous position until that contact's own update arrives. The
sampler retains distinct notifications at the same hardware timestamp. The viewport still
uses one complete frame for displacement and painting.

Keyboard and touch inertia share the viewport's existing Motion binding. A fling samples
the desktop curve before clamping each position against live scroll bounds. Reaching an
edge keeps the original gesture owner. A new contact in the same window, keyboard
navigation and the instant motion policy can stop the fling.
The instance retires the curve as soon as every moving axis hits its boundary.
The native fling advances on Motion samples, publishes an increment when either
axis moves more than 0.1 logical px, and consumes smaller increments without
adding them to later movement. The expiration sample retires the fling at its
last published offset.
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

Prediction, further mixed input sequences and real monitor DPI transitions require separate
acceptance.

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

## Multiple contacts

The previous primary-only subscription stopped a recognized pan when a second finger landed.
Moving both fingers another 48 px left Windows at its initial 25 px offset while Chromium
reached 73 px. Scroll Area now observes the centroid of each complete Win32 touch frame, so
simultaneous opposing movement has a zero delta. Joining or lifting a finger rebases the
centroid. The original viewport stays in control until the last finger lifts.
[Chromium touch focus](https://github.com/chromium/chromium/blob/main/ui/events/gesture_detection/gesture_detector.cc)
[Win32 pointer frames](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getpointerframeinfo)

The held-contact matrix checks each offset after both fingers move together or in opposite
directions, and after either finger lifts while the other continues moving. It waits before
the final release to isolate panning. Windows at 96 DPI matched Chromium in all 16 Nova
and Vega paths across light and dark mode, including 104 held samples and all final offsets.
The results matched with default prediction and with prediction disabled. A separate
comparison below covers two-finger pinch and the browser's page zoom.
[Recorded touch offsets](screenshots/scroll-area-fling/sequence-evidence.json)

Before scroll recognition, the centroid does not identify which contact crossed its own
15 px slop. The original Windows comparison stayed at zero while Chromium advanced by
6 px after one contact moved past slop and by 8 px after opposing movement. Scroll Area
now computes the first delta by removing each active contact's slop from its own displacement
and then averaging. Later moves use the centroid step. Lifting either finger before scroll
recognition ends the pending pan, matching the desktop browser's observed touch path.
[Chromium first scroll delta](https://github.com/chromium/chromium/blob/main/ui/events/gesture_detection/gesture_provider.cc)

The sequence oracle sends the same Win32 touch frames to the native component and to a
dedicated Chromium test window. CDP emulation missed scroll recognition from the second
finger alone even with Chromium prediction disabled. The direct Windows comparison below
identifies which starts reach the application. The staggered joins start with two contacts
and keep the fixture focused.

The earlier expanded comparison matched all 36 paths and their 220 held samples at 96 DPI with
default Chromium prediction and with prediction disabled. Moving either contact past
slop on its own reaches 6 px. Applying the opposing contact movement in a separate frame
reaches 8 px. Lifting either contact before recognition keeps the viewport at zero.
[Recorded scroll-start comparisons](screenshots/scroll-area-fling/sequence-start-evidence.json)

Moving the original contact up 40 px and the second contact down 10 px in one Win32
frame previously advanced the native viewport by 13 px. Chromium advanced it by 8 px.
The renderer now supplies the first notification's contact ID and the preceding location
of every point. Scroll Area checks slop at the first notification's positions. If that
notification starts scrolling, any remaining movement in the frame contributes its raw
centroid delta. The combined delta is constrained to the viewport range and applied once.
Subsequent frames use the full centroid movement.

The Windows DX12 comparison matched Chromium in 56 paths at 96 DPI, including all 284 held
samples and final offsets, with both prediction settings. The same-frame regression now
scrolls 8 px before a subsequent move takes it to 24 px. Reversing the injection array
still yields 8 px. The matrix also covers a stationary centroid, the second contact
crossing slop in the same frame and reversal near the viewport boundary.
[Recorded frame-order comparisons](screenshots/scroll-area-fling/sequence-frame-order-evidence.json)

Separate traces included movement on the frame that adds or lifts a contact. While
scrolling, the original contact moved up 16 px in the frame that added the second one.
Chromium applied that movement before rebasing and finished at 57 px. The native viewport
finished at 41 px. On the frame that lifted the second contact and moved the original
one up 16 px, Chromium moved 8 px before rebasing and finished at 65 px. The native
viewport finished at 57 px. It rebased directly to the full frame centroid and lost
the displacement of the finger that stayed down.

The pan applies a surviving finger's movement with the contact count in effect at its
notification. A move reported first uses the previous count. Updates delivered after
the membership change use the rebased count. The viewport keeps its scroll owner and
publishes the movement as one offset for the frame. A stationary join or lift leaves
the offset in place.

Before a pan begins, a lift ends the candidate unless a surviving finger's earlier
notification in the same frame already exceeded slop. That earlier notification uses
the previous set of contacts to calculate the first scroll delta. A later lift keeps a
pan that has already started.

Each Chromium sequence runs in a new browser context. Reusing the page after the
original contact lifted before recognition left the next test at zero instead of its
6 px result in isolation.

All 24 new contact-change paths and their 108 held samples match Chromium at 96 DPI
with both prediction settings. The full matrix matches 80 of 80 paths with default
prediction and 79 of 80 with prediction disabled. The unmatched run starts at 10 px
and reverses direction within one frame near the upper boundary. Chromium reached
20 px in that run. The native viewport settled at 18 px, which Chromium also reached
in the default comparison and in eight isolated repeats with prediction disabled.
The comparison retains the 2 px difference from the controlled run.
[Recorded contact-change comparisons](screenshots/scroll-area-fling/sequence-membership-evidence.json)

```powershell
node reference/capture-scroll-area-fling.mjs --sequence --without-prediction
node reference/capture-scroll-area-fling.mjs --sequence
cargo build --release --locked --features dx12 --example scroll_area_focus
./tools/capture_scroll_area_touch.ps1 -Executable target/release/examples/scroll_area_focus.exe -Sequence
python tools/compare_scroll_area_fling.py --sequence --without-prediction
python tools/compare_scroll_area_fling.py --sequence
```

## Direction lock during two-contact starts

Scroll Area uses the leading contact's displacement from its original down position
to select the horizontal or vertical axis. The centroid and each contact's slop
correction still supply the actual scroll distance. For a frame with two move
notifications, the direction decision sees the leading contact at the position
available at each notification before filtering its share of the scroll delta.
Changing the contacts can still rebase the scrolling centroid. The direction
decision keeps its original down position.
[Chromium direction lock](https://chromium.googlesource.com/chromium/src.git/+/0917ec4328dc20b59887d78f76b9f075e12e5f7f/ui/events/gesture_detection/snap_scroll_controller.cc#54)

Previously the direction decision used the centroid too. With the leading contact's
first movement at 15 by 22 px, the intermediate centroid moved about 13 px, below
the 15 px direction threshold. The first partial scroll escaped the vertical lock
and left a 3 px horizontal offset. Selecting the axis before applying the partial
delta fixes that early displacement while preserving the vertical delta.

Windows DX12 at 96 DPI matches Chromium in all 96 paths and 440 held samples with
default prediction and with prediction disabled. The 16 added paths cover vertical
and horizontal starts, a nonzero scroll position and reversed notification order.
A separate replay of the full spread and drag preserves the original scroll axis
through release and matches Chromium with page magnification disabled. All 28
native release endpoints match their prior capture.
[Direction-lock comparisons](screenshots/scroll-area-fling/direction-lock-evidence.json)

## Adding contacts during a recognized pan

When a third contact joined a two-contact pan, the native offset reached 30 px and
Chromium reached 33 px. The browser's event log delivered both existing contacts in
one `touchmove`, then delivered the new contact in `touchstart`. Native previously
divided the first movement by two and the second by three, losing 2⅔ px in that frame.
The fourth contact exposed the same difference again.

When the first notification is a surviving contact's move, the movement group uses
the previous contact count. The contact change then rebases the centroid. A join
reported first means the moves use the new count. Direction checks still run in
notification order, and the viewport applies the combined delta once.

The Windows DX12 replay at 96 DPI matches Chromium at all 540 held samples and
116 settled positions with default prediction and with prediction disabled. The
five added trajectories cover vertical and horizontal movement, three injection
array orders and a fourth contact joining after the third. The three-contact
vertical trajectory now settles at 47 px, previously 44 px. The four-contact
trajectory settles at 49 px, previously 45 px. All 28 native timed release endpoints
match the previous run. Chromium's timed-inertia differences remain recorded separately.
[Contact-join measurements](screenshots/scroll-area-fling/contact-join-evidence.json)

## Lifting or replacing contacts during a pan

The same ordering applies to lifts. In the third-contact example, two surviving
fingers move 16 px each before the third finger lifts. Chromium divides both moves
by three. Native previously divided the second move by two, advancing 3 px too far.
Two equal and opposite movements should cancel, but mixed divisors moved the
viewport backward 3 px. A lift reported before the moves uses the surviving count.

The same ordering changes the velocity comparison. When moves precede a lift, the
opposition check sees all surviving contacts at their latest positions and the
released contact at its last known location. Opposing velocities clear the history
for that group. When the lift comes first, the subsequent moves start or extend
the survivors' histories after the opposition check. The pointer-up event does not
itself contribute a movement sample.
[Chromium velocity sampling](https://chromium.googlesource.com/chromium/src/+/9d52191cb6730215bebb9e7063f0072ee24e103f/ui/events/velocity_tracker/velocity_tracker.cc)

At 96 DPI, all 140 Windows DX12 trajectories match Chromium at 668 held samples
and at their quiet release offsets with either prediction setting. The added
trajectories cover lifts reported first, opposing survivor movement, replacing a
contact and two lifts in one frame. The timed opposition case stops at 122 px for
both a 20 ms and a 160 ms release delay. Previously it reached 23 px for the short
release and 118 px after the longer hold. The existing 28 native timed outcomes
are preserved.
[Lift and release measurements](screenshots/scroll-area-fling/contact-lift-evidence.json)

In eight physical replays of the existing faster-finger case, Chromium stopped
between 76 and 200 px with prediction and page magnification disabled. Three native
replays stopped at 125 px. Chromium timestamps Win32 touch events while handling
the pointer message, and the observed move times varied between replays. Native
velocity sampling uses the hardware counter from the pointer frame.
[Chromium Win32 touch timestamp](https://github.com/chromium/chromium/blob/158.0.8127.108/ui/views/win/hwnd_message_handler.cc#L3395)

The browser also reached 144 px with explicit 20 ms input timestamps. A trace
records a release velocity of −677.28 px/s. Fitting one final position per input
frame gives −600 px/s. Fitting both intermediate positions, as each moving
contact's notification reaches the tracker, gives −677.27 px/s. Starting from 57 px,
the same deceleration formula predicts 125 and 144 px respectively. This identifies
the input samples as the source of the fixed-time gap in the faster-finger case.
[Chromium least squares sample history](https://chromium.googlesource.com/chromium/src/+/9d52191cb6730215bebb9e7063f0072ee24e103f/ui/events/velocity_tracker/velocity_tracker.cc#397)

Scroll Area starts velocity sampling with the contact identified by the renderer's first
message. The remaining active contacts follow ID order. Win32 traces of three and four
moving contacts retained that order when the input arrays were permuted. A stationary
contact contributes its position to other contacts' samples. The browser skips an
otherwise unchanged pointer update. Contact arrivals record the membership in effect at
that notification, and the opposition check reads every sample preceding a lift.

The live Windows faster-finger trace now stops at 144 px in three replays. The
three-finger control stops at 80 px in both native and fixed-time Chromium. All
140 held-contact trajectories retain their matching 668 samples and quiet release
offsets. The timed opposition paths still settle at 122 px at both release delays.
[Notification sampling and fling measurements](screenshots/scroll-area-fling/contact-notification-evidence.json)

## Windows message timing and the final inertia samples

The Windows DX12 recipient received the requested 20 ms hardware intervals
in all six replays of the equal-speed and faster-contact cases. Chromium's
Win32 path assigns time when it handles each pointer message. Its captured
timestamps varied even while the injected contact positions and notification
order agreed with the fixture. The comparison ran with Chromium prediction
and page pinch zoom disabled.
[Chromium Win32 touch timestamps](https://chromium.googlesource.com/chromium/src/+/master/ui/views/win/hwnd_message_handler.cc#3854)

Replaying Chromium's nine captured event histories through DevTools reproduced
every live endpoint and every release velocity within 0.03 px/s. The faster
contact stopped from 79 to 212 px across six recordings. Replacing those
timestamps with a uniform 20 ms frame time gave 144 px, matching all three
native replays. The two paths still use the same movement coordinates.

The equal-speed control isolated a separate end-of-animation effect. Native
used the complete curve distance and reached 96 px. In ten fixed-time
Chromium runs, the measured release velocities were within 0.014 px/s of
451.515 px/s. Chromium delivered between 95.415 and 95.503 px of cumulative
scroll movement. The exposed position rounded to 95 px in nine runs and
96 px in one. The latter shared its release velocity with several 95 px
replays. Chromium's fling controller filters increments at or below 0.1 px
and finishes without delivering movement from the expiration sample. The
full analytic endpoint is about 95.529 px, so the last delivered sample
can fall on either side of the rounding boundary.
[Chromium fling update and completion](https://chromium.googlesource.com/chromium/src/+/main/components/input/fling_controller.cc#218)
[Input clocks, replay results and tail samples](screenshots/scroll-area-fling/release-clock-evidence.json)

With the fix, each of the seven two-contact cases settled at the same
position in Windows DX12 and in Chromium with matched input timestamps.
The native matrix covers Nova and Vega in light and dark mode (28 runs).
Chromium replayed each case three times with the fixture's 20 ms move
intervals and release delays, with scroll prediction and page pinch zoom
disabled.

| Release case | Settled offset in both (CSS px) |
| --- | ---: |
| Equal speed | 95 |
| Faster last contact | 144 |
| Slower last contact | 67 |
| Early second lift | 64 |
| Opposing contacts | 27 |
| Stationary last contact | 42 |
| Stale release | 57 |

All 28 single-contact endpoints also matched the existing Chromium
comparison with prediction disabled. The default-prediction comparison
retains its 24 endpoint differences. The four-contact controls preserved
the 107 px fractional start result and the 108 px integer start result.
All 140 held-contact paths matched at each of their 668 samples. All
32 mixed-wheel paths matched with prediction disabled. In 16 touch
interruption paths, both runtimes stopped scrolling after the new contact
and preserved the expected button activation behavior.

## Fractional drag-to-fling handoff

The two four-finger controls reach unrounded pan offsets of 38.5 px and 39 px.
Both expose a held offset of 39 px. With nearly identical release velocities,
Chromium settles at 107 px and 108 px respectively. The previous native path
started both flings at the exposed offset and settled at 108 px in both cases.

The native pan carries the unrounded position through to the inertia curve.
Viewport samples still round exposed offsets in signed CSS coordinates. If a
scroll moves an axis between the last drag update and release, the current
offset supplies that axis's origin. The regression reproduces the original 1 px
difference and checks both the exact integer case and an intervening explicit
scroll. An RTL regression also checks how the fraction carries between moves.

In three replays of each control on Windows DX12 at 96 DPI, the fractional
case now stopped at 107 px and the integer case at 108 px. A separate held
replay of each control still showed 39 px before inertia.
All 140 existing direct-pan trajectories and 668 held samples also matched
Chromium with either prediction setting.
[Drag-to-fling measurements](screenshots/scroll-area-fling/fractional-handoff-evidence.json)

## Two-finger pinch and page zoom

The 96 DPI Windows test sent the same touch frames to native DX12 and Chromium.
Four paths combine finger spread with vertical or horizontal translation. Two
paths spread or close the fingers around a stationary center. With Chromium's
page pinch zoom disabled, all six paths matched their initial and final scroll
positions and all 22 held samples. The comparison includes an interior starting
offset to expose movement in either direction.

With page pinch zoom enabled, the spreading fingers changed Chromium's visual
viewport scale to 1.12. The final horizontal scroll offset changed from 48 px
in the controlled run to 53 px. Closing the fingers changed the final offset
from 53 px to 45 px with the page scale at its 1.0 minimum. The evidence records
these browser-host page zoom results separately from Scroll Area panning.
[Pinch inputs and measurements](screenshots/scroll-area-fling/pinch-evidence.json)

## Windows ownership of simultaneous touches

The same Win32 touch injection produced 16 matching held samples across four
short simultaneous starts with three or four contacts. The view stayed at
`[50, 100]` through release in both fixtures. Chromium received zero document
touch events. A two-finger control delivered seven document touch events and
advanced both views to `[50, 130]`, with all five held samples matching.

Longer simultaneous three- and four-finger swipes transferred foreground
ownership from Chromium to the Windows shell at the fourth frame, with the
fingers 27 px above their starting positions. The input guard stopped each
replay at that frame. Windows documents that its touchscreen shortcuts can
reserve three- and four-finger interactions. Component behavior when Windows
delivers these simultaneous starts with its shortcuts disabled still needs a
paired native and browser capture.
[Windows touch gestures](https://support.microsoft.com/en-us/windows/hardware/input-devices/touch-gestures-for-windows)
[Input, scroll states and foreground evidence](screenshots/scroll-area-fling/windows-gesture-ownership-evidence.json)

The newer Windows synthetic-pointer API produced the same input routing on
this desktop. In the matching two-finger control, Windows DX12 and Chromium
advanced from y=100 to y=130 at the same held samples. A native observer
recorded five sequence events, and Chromium recorded seven DOM touch
events. Both observers recorded zero events in the four short simultaneous
three- or four-contact cases, with all 16 held samples remaining at y=100.

Twenty DevTools variations of the same two-finger control all settled at
y=100. They include grouped and split packets, with and without touch
emulation, and both pinch settings. This control calibrates the input path:
the measured Win32 sequence remains the reference for multi-contact
delivery on Windows.
[Modern injection and DevTools control results](screenshots/scroll-area-fling/windows-gesture-ownership-evidence.json)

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

## Inertia after lifting multiple fingers

The component previously fitted the motion of the centroid. The same centroid path
produced the same 87 px endpoint whether the final finger was faster, slower, or moving
at the same speed. Lifting the faster finger first also cleared the slower finger's
history, and releasing opposing or stationary final contacts caused unintended flings.

Each active finger now carries its own hardware-timed sample history. Membership changes
rebase the centroid while preserving that history. If a lifting finger's velocity
points against a remaining finger's, the gesture discards the estimates. The last
released contact supplies the fling velocity. On a two-finger release in one Win32 frame,
the renderer retains the first release notification's ID so the component can identify the
remaining release. Up frames do not contribute motion samples. A stationary or stale
last contact stays at the direct-pan offset.
[Chromium's release handling](https://github.com/chromium/chromium/blob/main/ui/events/gesture_detection/gesture_detector.cc)
[Win32 injection timestamps](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-injecttouchinput)

Across Nova and Vega in both color modes, Windows settled at 125 px with the faster
last contact, 87 px with equal speeds and 65 px with the slower last contact. Lifting
the faster contact first now carries the remaining finger's history to 65 px.
Opposing, stationary and stale releases stop at their direct-pan offsets of 27, 42
and 57 px respectively. The old Windows build overshot those first two cases.

All 28 paths pass the release behavior checks with Chromium prediction disabled.
The full endpoint comparison recorded 16 exact matches and a 61 px maximum gap.
With default prediction, five endpoints match exactly and the largest gap is 30 px.
On the faster-last path, Chromium without prediction settled between 106 and 186 px
under the same scripted input. The endpoint evidence keeps that variation visible.
[Measured release offsets](screenshots/scroll-area-fling/sequence-fling-evidence.json)

```powershell
node reference/capture-scroll-area-fling.mjs --sequence-fling
node reference/capture-scroll-area-fling.mjs --sequence-fling --without-prediction
cargo build --release --locked --features dx12 --example scroll_area_focus
./tools/capture_scroll_area_touch.ps1 -Executable target/release/examples/scroll_area_focus.exe -SequenceFling
python tools/compare_scroll_area_fling.py --sequence-fling
python tools/compare_scroll_area_fling.py --sequence-fling --without-prediction
```

## Wheel input during touchscreen scrolling

When a recognized touch pan or its inertia owns scrolling, Chromium delivers wheel input
to raw listeners and skips generating the default wheel gesture. That applies to other
viewports in the same window as well. An unrecognized contact and a completed fling both
allow ordinary wheel scrolling.
[Chromium wheel-to-gesture routing](https://chromium.googlesource.com/chromium/src/+/main/components/input/mouse_wheel_event_queue.cc)

Native Scroll Area previously sent the viewport's wheel delta into an immediate offset
assignment. In the original vertical trace the wheel cut the fling short and moved the
viewport to 129 px. Chromium continued to the uninterrupted 274 px. The window registry
now records the recognized touch pan and tracks the live fling. Viewport wheel handlers
skip their default scroll while either is active, leaving the delta available to raw
handlers. Release, cancellation, hiding, and retirement retire the pan owner.

Base UI's scrollbar listener directly sets an axis offset when it handles a wheel. Those
assignments and other explicit position updates shift the active motion by the applied
distance. The existing Motion curve carries on from the new offset. The horizontal rail can
move its own axis while vertical inertia continues. The window registry can still interrupt
that inertia on the next touch.
[Base UI 1.6.0 scrollbar listener](https://github.com/mui/base-ui/blob/v1.6.0/packages/react/src/scroll-area/scrollbar/ScrollAreaScrollbar.tsx)

Windows and Chromium matched all 32 settled paths with prediction disabled across
Nova and Vega in light and dark mode. The original viewport finished at 274 px with
a wheel during its fling. Applying that wheel to the vertical rail finished at
234 px, while the horizontal rail moved to x=40 px and retained the vertical 274 px
endpoint. A second viewport kept y=100 px during the first viewport's fling and moved
to 60 px when the wheel arrived after completion. Chromium's default prediction
produced a maximum 8 px offset difference in this matrix.
The Windows recorder lets the mouse move publish its target before sending the wheel.
Four additional vertical-rail runs reached the same 234 px endpoint.
[Wheel delivery and settled offsets](screenshots/scroll-area-fling/mixed-wheel-evidence.json)

```powershell
node reference/capture-scroll-area-fling.mjs --mixed-wheel
node reference/capture-scroll-area-fling.mjs --mixed-wheel --without-prediction
cargo build --release --locked --features dx12 --example scroll_area_focus
./tools/capture_scroll_area_touch.ps1 -Executable target/release/examples/scroll_area_focus.exe -MixedWheel
python tools/compare_scroll_area_fling.py --mixed-wheel
python tools/compare_scroll_area_fling.py --mixed-wheel --without-prediction
```
