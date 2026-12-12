# Native Sonner

The pinned shadcn Base registry exports `Toaster` from its Sonner wrapper. The native
component renders directly on gfx_ui and exposes a Sonner manager. Install it with
`cargo gfx-ui-shadcn add sonner`.

```rust
use gfx_ui_shadcn::sonner::{SonnerOptions, ToasterProps, toast};

toaster.configure(ctx, &theme, None, ToasterProps::default())?;
let id = toast().success(
    "Replay saved",
    SonnerOptions {
        description: Some("Historical data is ready.".into()),
        ..Default::default()
    },
);
```

Pass a `SonnerManager` for an independent event source. Set a Toaster ID and a
matching notification `toaster_id` to route notices. `Toaster::entries` observes the
currently mounted active rows. The manager also exposes current notifications and
history. A same-ID update retains its row and insertion order. Once a row closes,
reusing its ID creates a fresh row, with its own async and close identity. Entry observers
may publish during manager replacement. Their callbacks run after the row borrow ends.

## Geometry and input

- Sonner 2.0.7 uses a 356 px desktop column with a 24 px inset and a 14 px gap. At
  widths through 600 px the layout switches to its mobile offset. The same pinned
  mobile RTL position calculations can overlap the left and center columns.
- The stack scales older cards around their centers when collapsed and keeps their
  own measured heights for expansion. The row pose is a subtree view transform: its
  ordinary controls, text and caller-owned dynamic children share the same affine. Rows above the visible limit retain their
  data and become eligible when newer entries retire.
- Windows resolves the reference's system font to Segoe UI. The 13 px title uses its
  semibold face and the description uses regular weight. The wrapper supplies the
  theme's popover tokens and radius. Rich colors follow Sonner's state palettes.
- The Toaster reserves one native frame callback for the earliest expiry or removal.
  Hover, pointer interaction and an explicit host suspension retain the remaining
  time. Geometry changes request the renderer's coalesced hit refresh. The transform
  binding alone only updates paint. Refreshing the real hit path lets an entering toast
  suspend expiry under a stationary pointer. An always-expanded presentation still has
  a running timer.
- Motion owns the authored 400 ms transitions, 200 ms swipe exit and focus effects.
  Sonner's 200 ms row retirement applies independently of reduced motion. The focus
  ring is paint-only, including over the close circle and action controls.
- Alt+T expands and focuses the list. Escape collapses it without dismissing a row.
  The action handler can keep a notification open. Cancel closes after its handler,
  while automatic expiry and explicit dismissal have distinct callbacks.
- `SonnerManager::custom` mounts a caller-owned native widget using a dynamic child
  transaction. Unstyled content fills the flex-only native wrapper so a caller's
  percent-width root resolves against the notice, including after a resize. Styled
  content retains the official intrinsic content column. `SonnerManager::promise` returns a task to poll on the UI thread.
  A stale task cannot publish into a replaced notification.

## Verification

`node reference/capture-sonner.mjs` uses the hash-pinned wrapper and the Sonner 2.0.7
and next-themes 0.4.6 browser dependencies from a separate reference lock. Run
`npm ci --prefix reference/sonner-deps --legacy-peer-deps` before capturing. The base
reference lock retains the exact bytes used by prior captures. The Sonner reference
checks close, promotion, an action that keeps the notice, Cancel, Escape, swipe
and hover expiry. `examples/sonner.rs` drives the corresponding real DX12 windows.
Set `SHADCN_CAPTURE=1` and `SHADCN_SONNER=nova-light-820`. The
`SHADCN_SONNER_PLACEMENT=1` pass covers the RTL multi-position layout and rich
colors. `SHADCN_SONNER_MOTION=1` verifies the live transitions and loader lifetime.
The settled matrix covers 72 states and 480 row and part bounds with a maximum observed
coordinate difference of 0.02149 px.

[Native screenshot](screenshots/native-sonner-nova-light-820-updated.png) ·
[Chromium screenshot](screenshots/browser-sonner-nova-light-820-updated.png) ·
[Comparison data](screenshots/sonner-comparison.json)

## Windows desktop acceptance

The focus regression run passed 35 native DX12 windows, including eight additional
windows that start with an outside control focused. The settled and placement
matrix matched layout and visibility in 72 states and 480 part rectangles.
The largest geometry difference is 0.021484 logical px. Six animated custom
stack profiles passed 66 row-state and 132 exact sampled-pixel checks. The
separate live Motion window verified swipe dismissal, hover pause, expiry and
loader lifetime. Four native modal profiles and two Chromium profiles verified
Copy, Close and background isolation throughout the modal lifetime.

### Focus after removing a notification

The viewport previously saved every outside control it saw, even between the
removal of a focused notification and reentry into the same stack. That replaced
an empty origin with a button clicked later. Sonner retains the original return
target across that removal. The native viewport now distinguishes a disappearing
row from an ordinary blur. It keeps the original target through the gap, including
an empty origin. Dismissing a stack while focus is already outside leaves that
control alone.

The standard sequence starts on the document, closes the front row, clicks
outside, and reenters with Alt+T. Removing the last notification should leave
the document focused. Set `SHADCN_SONNER_FOCUS=1` for the companion case.
It focuses an outside button before entering a fresh stack, then presses Escape
and closes the last notification. The button should regain focus.

[Earlier 27-window evidence](screenshots/sonner-windows/evidence.json) ·
[Native stack](screenshots/sonner-windows/native-sonner-nova-light-820-updated.png) ·
[Chromium stack](screenshots/sonner-windows/browser-sonner-nova-light-820-updated.png)

## Further parity coverage

Custom icon and style overrides, intrinsic sizing of arbitrary unstyled content,
touch, operating-system visibility and assistive live announcements retain
separate verification needs. RTL aligns the native blocks and controls. Terminal
punctuation in Latin text follows the native paragraph direction and can appear
in a different visual position.

The isolated custom-stack regression, actual animated native acceptance and exact
App-compatible dependency baseline are recorded in [sonner-custom-stack.md](sonner-custom-stack.md).

The global viewport is an explicit native modal branch. Active modal isolation preserves
notification actions while continuing to hide ordinary background UI; see
[sonner-modal.md](sonner-modal.md).
