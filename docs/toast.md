# Native Base Toast

The pinned shadcn wrapper's thirteen exports have native counterparts in
`gfx_ui_shadcn::toast`. Install them with `cargo gfx-ui-shadcn add toast`. The
[runnable example](../examples/toast.rs) exercises the default Toaster, including a
notification with an Undo action.

```rust
use gfx_ui_shadcn::toast::{ToastKind, ToastOptions, toast};

let mut options = ToastOptions::new("Backtest saved");
options.content.kind = Some(ToastKind::Success);
options.content.description = Some("The replay is in your run library.".into());
let id = toast().add(options);
```

Configure a `Toaster` with a live `Theme` to render the default rows. A
`ToastProvider` can use a separate manager and a custom `ToastPortal` and
`ToastViewport`. Build individual `Toast` rows with their own native content and
use the title, description, action and close parts against the row's handle.

## State and timing

- Newest records paint and hit-test first while remaining in notification order for keyboard
  and semantic traversal. The paint projection lists the oldest row first so that a
  partially expanded older card cannot intercept a press on the newest. The limit
  suppresses older rows' paint and activation while retaining their state for promotion.
- The provider owns expiry. One native callback is reserved at the earliest active deadline.
  Hover and notification focus pause each record's remaining time. Persistent and loading
  records have no expiry. Resuming uses the remaining time and same-ID additions restart it.
- A record retains its native node across an update. A closing record accepts a single
  removal after Motion reaches its exit endpoint. An added replacement gets its own identity
  so old future results and old completion callbacks cannot update it.
- The same authored transform is used for the collapsed stack, expanded offsets and outgoing
  gestures. Motion executes the 500 ms transform and opacity tracks, 150 ms height change
  and 250 ms content fade. The viewport requests focus after native layout. F6 enters
  the notification region, Shift+Tab from the region returns to the previous control
  and Escape closes the focused row. Escape checks the live focus ancestry so a key pressed
  immediately after a focus change cannot act on a previously focused notification.
- The focus ring is paint-only so it cannot intercept clicks on the card. The close button's
  larger hit area resolves to the original button ID. It shares the surface's
  positioning-dependent clip check so the extension cannot target clipped pixels.
  Native acceptance covers clicks in the
  expanded target and swipe attempts starting on the button. Mark custom interactive
  descendants with `ToastHandle::ignore_swipe` to exclude them from swipe starts.
- A loading spinner only runs Motion while its loading content is visible. The stack state
  gates its timeline even when the native visibility event has yet to reach a newly mounted
  hidden spinner.

## Verification

Run `examples/toast.rs` with `SHADCN_CAPTURE=1` and set `SHADCN_TOAST` to
`nova-light-820`, `vega-dark-360` or another combination. Set
`SHADCN_TOAST_MOTION=1` to exercise the live transitions.
`node reference/capture-toast.mjs` captures the same sequence with the original
wrapper and locked Base UI package. `python tools/compare_toast.py` checks stack
bounds, eligible records and focus at the corresponding keyboard checkpoints. Nova and Vega,
light and dark, at 360 and 820 px cover 64 states and 160 measured bounds. All measured
coordinates matched. The separate native Motion pass checks loading, elapsed timeout, close
hit slop, overlapping swipe targets and Escape immediately after focusing a notification.

[Comparison data](screenshots/toast-comparison.json) ·
[Nova native](screenshots/native-toast-nova-light-820-updated.png) ·
[Nova Chromium](screenshots/browser-toast-nova-light-820-updated.png) ·
[Vega native](screenshots/native-toast-vega-dark-360-collapsed.png) ·
[Vega Chromium](screenshots/browser-toast-vega-dark-360-collapsed.png)

## Windows desktop acceptance

The current DX12 build passed nine native windows. The settled matrix matched
64 registration, input, focus and stack states. All 160 measured rectangles
agree within 0.000031 logical px and all 80 sampled card pixels match
Chromium exactly. The separate live Motion window passed loading-icon
lifetime, hover pause and expiry, the expanded Close hit target, swipe
exclusion on Close and Escape immediately after focusing a notice.

The Chromium fixture records settled frames after the original CSS transitions.
The locked browser primitive reports ResizeObserver delivery warnings while its
transitioning heights settle. Window-activation timer behavior, touch swipes,
anchored toasts, high-priority assistive announcements and full per-frame
and cross-platform review retain separate verification needs.

[Current evidence](screenshots/toast-windows/evidence.json) ·
[Native collapsed stack](screenshots/toast-windows/native-toast-vega-dark-360-collapsed.png) ·
[Chromium collapsed stack](screenshots/toast-windows/browser-toast-vega-dark-360-collapsed.png)
