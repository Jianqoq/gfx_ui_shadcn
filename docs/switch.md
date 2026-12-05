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

Switch remains in progress. Authored root replacement and the installed
RTL recipe still need parity work.

```powershell
cargo test --release --locked --features dx12 --test switch_surface
cargo build --release --locked --features dx12 --example switch_surface
python tools/capture_switch_surface.py --exe target/release/examples/switch_surface.exe
```
