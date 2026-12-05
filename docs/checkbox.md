# Checkbox pointer surface

The pinned recipe paints a 16 × 16 px Checkbox. Its absolutely positioned
after pseudo-element extends beyond the padding edge by 12 px horizontally
and 8 px vertically. The one-pixel border leaves 11 px of extra hit geometry
on the left and right and 7 px above and below the painted box.

The previous native route only hit the rounded artwork and lost pointer
interaction in the extension. Checkbox and Switch now share the half-open,
transform-aware hit rectangle. The native root owns focus and dispatches a
single activation. The extension inherits pointer-events policy and ancestor
clips and stays outside layout measurement and the accessibility tree.

Base renders the default Checkbox as an aria-disabled span. Its expanded
surface remains present when disabled. A pointer press preserves previous
focus. Tab skips the disabled Checkbox, programmatic focus is available,
and Space leaves the value unchanged. The previous native availability
policy removed the disabled surface and cleared the current focus. Checkbox
now uses the shared nonnative availability policy and publishes semantic
disabled state.

The [comparison receipt](screenshots/checkbox-surface/summary.json) compares
real Windows DX12 and Chromium in Nova and Vega, light and dark. It checks
semantic bounds, the inside and outside of all four edges, the corner,
ancestor clipping, disabled and readonly clicks, focused keyboard activation
and actual change callbacks. The disabled span also receives programmatic
focus and ignores a subsequent Space. The shared Switch geometry has its
own release and actual-window regression.

The component remains in progress. In the standalone disabled fixture,
Chromium paints the checked fill at RGB 23/23/23 in light mode and
229/229/229 in dark mode. Native paint samples at the same spot are
139/139/139 and 120/120/120 because the native surface always applies
disabled opacity. Field-dependent opacity, motion and authored-root
variations also need parity coverage.

```powershell
cargo test --release --locked --features dx12 --test checkbox_surface --test switch_surface
cargo build --release --locked --features dx12 --example checkbox_surface --example switch_surface
node reference/capture-checkbox-surface.mjs artifacts/checkbox-surface target/release/examples/checkbox_surface.exe
python tools/capture_switch_surface.py --exe target/release/examples/switch_surface.exe
```