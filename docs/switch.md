# Switch surface and form

The former Switch used the painted track for pointer hits. The official
pseudo-element extends from the track's padding edge. The one-pixel border
makes the measured extension 11 logical px on each horizontal side and
7 px on each vertical side. An absolute, half-open hit area now participates
in native hit traversal and ancestor clips. The same Switch root owns
activation and focus. The visual and accessibility bounds stay at 32 × 18.4
px or 24 × 14 px. The disabled surface reports the forbidden cursor and
blocks pointer input. A disabled or read-only click leaves the value intact.

The track, thumb position and opacity use native Motion with the installed
recipe's 150 ms cubic-bezier(0.4, 0, 0.2, 1) timing. The thumb foreground
changes immediately, matching the thumb's transform-only transition. Vega
adds its 5% black shadow with 1 px vertical offset and 2 px CSS blur.
The public root, surface, thumb and props retain their existing types.

## Validation

Real Chrome and DX12 windows ran the same nine steps in Nova and Vega,
both light and dark. The 36 states agree on activation, focus, required
validity, submitted entries and the split between live Switch state and
the checkbox input after reset. The next Space restores the hidden input
without emitting a root change. Enter then emits one change and unchecks
the root. Both Switch sizes also have focused tests for hit bounds and
actual midpoint travel through native Motion.

The [comparison report](screenshots/switch-surface/summary.json) records 20
settled frame pairs and 100 control regions. The largest mean RGB error across a
region is 0.97 on a 255-level scale, and the greatest single-channel error
is 25 at the antialiased edges. Maximum measured geometry difference is
0.01 logical px.

- [Vega light browser](screenshots/switch-surface/browser-vega-light-focus.png) · [Vega light native](screenshots/switch-surface/native-vega-light-focus.png)
- [Vega dark browser](screenshots/switch-surface/browser-vega-dark-focus.png) · [Vega dark native](screenshots/switch-surface/native-vega-dark-focus.png)

The [FieldLabel comparison](field-label.md#descendant-focus-and-layout)
verifies the pinned focus cascade with a wrapped Field, a bare Label and an
unrelated native button. Both the wrapped label and a keyboard-focused
Switch draw their own rings. Invalid Switches retain their destructive
ring throughout the sequence.

## Inline direction

The former thumb always began at the left inset and translated toward the
physical right. The nearest authored layout direction now chooses the
flex row's inline start. The installed RTL utility independently changes
the sign of the checked translation. Only the translate property
transitions, using the same native Motion track as an ordinary toggle.
A Base UI DirectionProvider supplies context without setting a visual
direction. Native Switches read authored direction through
`LayoutDirectionProvider`.

The pinned [shadcn RTL transformer](https://github.com/shadcn-ui/ui/blob/24a16429815cc4d691f38b49d0f4ffc11a9daef4/packages/registry/src/transformers/transform-rtl.ts)
adds the negative RTL variant for both sizes. Its Tailwind selector can
match an outer RTL declaration through an explicit inner LTR override.
That inner control keeps its left inline start and can paint its checked
thumb outside the track, matching the observed browser recipe.

The [direction comparison](screenshots/switch-direction/summary.json)
covers 28 settled states in four Nova/Vega light/dark browser and DX12
window pairs. It verifies the context-only change, a live RTL change with
the control focused and checked, Space, a click in the expanded hit area,
the disabled small Switch and return to LTR. Maximum geometry difference
is 0.013 logical px. A focused regression checks inline reanchoring and
compares both native thumb positions at 75 ms with Chromium samples. The
settled paint comparison samples 70,392 pixels with a maximum single-channel
difference of 23.

- [Nova light browser](screenshots/switch-direction/browser-nova-light-layout-rtl.png) · [Nova light native](screenshots/switch-direction/native-nova-light-layout-rtl.png)
- [Vega dark browser](screenshots/switch-direction/browser-vega-dark-rtl-space.png) · [Vega dark native](screenshots/switch-direction/native-vega-dark-rtl-space.png)

Switch remains in progress. Authored root replacement still needs parity work.

```powershell
cargo test --release --locked --features dx12 --test switch_surface
cargo build --release --locked --features dx12 --example switch_surface
python tools/capture_switch_surface.py --exe target/release/examples/switch_surface.exe
```

```powershell
cargo test --release --locked --features dx12 --test switch_direction
cargo build --release --locked --features dx12 --example switch_direction
python tools/capture_switch_direction.py --exe target/release/examples/switch_direction.exe
```
