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

## Disabled fill in a Field

The pinned Checkbox renders a span beside a native checkbox input. A
disabled standalone span keeps full opacity. Inside a Field, a native
disabled descendant makes every Checkbox in that Field half opaque,
including enabled siblings. An authored Field data attribute and an
aria-disabled span alone do not select that rule.

The previous surface always applied half opacity when its own Checkbox
was disabled. Checkbox now composites the whole root, including its ring
and indicator, from the Field's source state. Native and virtual form
inputs publish their effective disability separately from ARIA. Disabled
sources contribute to each authored ancestor Field. The projection caches
the result by native structure, source presence and disability revisions,
so ordinary render frames do not walk descendants. CSS-hidden inputs
continue to participate. Removed source nodes and portals follow their
own physical source topology.

The [Field opacity comparison](screenshots/checkbox-field-opacity/summary.json)
samples the checked fill across 28 Nova/Vega light/dark states. It covers
the independent disabled Checkbox, a disabled Checkbox or Switch input,
a disabled native Button or Input, the body of a disabled FieldSet, its
first Legend exemption and restoration. An enabled sibling fades for each
of the four disabled sources. Release regressions also check nested Fields,
source removal and reparenting, independent contributors and Portal boundaries.

Checkbox remains in progress for authored-root variants, transitions and
the remaining visual and interaction cases.

```powershell
cargo test --release --locked --features dx12 --test checkbox_surface --test switch_surface
cargo build --release --locked --features dx12 --example checkbox_surface --example switch_surface
node reference/capture-checkbox-surface.mjs artifacts/checkbox-surface target/release/examples/checkbox_surface.exe
python tools/capture_switch_surface.py --exe target/release/examples/switch_surface.exe
```