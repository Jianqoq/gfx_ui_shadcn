# Scroll Area wheel attachment

The source ScrollBar binds its wheel effect to whatever track its axis ref points to
when the effect runs. Each part owns one effect. If both tracks mount together, the
last track gets both listeners. A 40 px wheel on that track advances 80 px while the
earlier track receives neither listener. A track added later gets its own listener.
The earlier effect retains its original target.

The native implementation had routed the wheel through the part beneath the pointer.
With both tracks initially mounted it advanced 40 px from either track. It continued
to scroll from the earlier track after removal and again after remount. In Chromium,
the earlier effect remained attached to the discarded host throughout those actions.

Wheel effects now install after the mounted axis references settle. A change to a
part's own orientation or direction replaces its effect. A new shared ref alone leaves
existing effects attached. A part that returns null destroys its host identity. A
subsequent mount starts with a fresh host, including when the native widget was retained.

Each track observes its attached effects in registration order. The next effect reads
the offset left by the previous one and applies its own axis and direction. The viewport
publishes the resulting offset once. If no effect claims the event, ordinary wheel
propagation continues. Ctrl-wheel bypasses the rail listeners.

## Desktop reproduction

The fixtures cover the initial shared target, late mounting, removal, remounting,
cross-axis input, Ctrl-wheel and clamping at the edge. The original dual-track matrix
also compares the presented thumb positions after the wheel events. Each gesture runs
through real Chromium or DX12 pointer input.

All 152 states from the late mount and remount matrix match, including viewport offsets
and the presence of the extra track. The original 72 dual-track states also match,
including the 16 wheel cases that previously differed. Replaying the 1,212 earlier
states in 180 native windows reproduced the previous comparison results.
[Capture hashes and comparison](screenshots/scroll-area-wheel-bindings/evidence.json)

```shell
node reference/capture-scroll-area-wheel-bindings.mjs
cargo build --release --locked --features dx12 --example scroll_area_duplicate
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_DUPLICATE_AXIS=vertical|horizontal, SHADCN_DUPLICATE_MOUNT=late|remount
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-wheel-bindings-browser.json
```
