# Separator

The standalone native Separator follows the pinned Base UI export. It uses one actual native
root and publishes the default horizontal orientation and `separator` role from initialization.
The regular `configure` call accepts a static `Orientation`. Pass `SeparatorProps` to
`configure_with_props` for a reactive orientation source or an independent accessible override.

The installed Nova and Vega component shrinks by zero, paints the theme border color and uses
a 1px rule. Horizontal rules use the parent width. A vertical rule has a 1px width and uses
cross-axis stretch with an automatic height. In a flex row that fills the cross-axis space.
In a flex column an empty vertical rule has zero height.

## Root composition

`SeparatorRender<W>` applies its recipe to a caller-supplied native root. `Rect` and `DynChildren`
are ready to use. A custom widget can implement `SeparatorSurface` to expose the Rect that
paints its root. The native example composes an actual Button this way and keeps its keyboard,
pointer and UI Automation activation.

Use the root's native property setters for explicit dimensions, alignment, color, name,
and interaction. Apply authored paint after `configure`. The standard orientation source changes
dimensions through the original bindings and retains explicit layout overrides and root identity.
A caller can override the root role or omit a decorative rule from accessibility.

The visual recipe reads the effective orientation data attribute. The source orientation
and its accessible override are separate inputs. Wrap the same native root in
`DataAttributes<SeparatorRender<W>>` to replace the marker or remove it with
`Attributes::without("orientation")`. An empty declaration set restores the component marker.
Ordinary preparation consumes the marker before the root's first layout. The final input check
catches changes published later in the same preparation pass and settles them before paint. A
weak owner binding prevents a retired wrapper from requesting layout after its attribute
provider has gone away. The regressions cover late publication and wrapper retirement.

Select's divider shares the Base role and orientation publisher. The
[Select recipe](select.md#authored-separator-roots) uses a fixed block size,
its own margins and default pointer pass-through.

## Verified evidence

The pinned browser and native DX12 scenes cover horizontal and vertical defaults, intrinsic and
fixed RTL rows, an empty vertical rule in a column, and six live states. Explicit marker
replacement, removal and restoration retain the node and independent accessible orientation.
The authored Button overrides the default role and slot and handles both click and Space.
Both scenes traverse the same three subsequent Tab stops.

The comparison checked 192 layout boxes across Nova and Vega in light and dark. The largest
difference was 0.029297px. The 136 line and adjacent background samples differed by at most
one RGB unit. The manual visual review covers the 1px rules and the authored 3px line.
Text rasterization in the surrounding fixture belongs to the shared native text renderer.

Windows UI Automation returned `ControlType.Separator` for the default and live rules, with
the expected accessible names, horizontal and vertical orientation, no keyboard focus and no
invoke action. The visually overridden rule remained semantically vertical. The decorative
rule was absent from UI Automation and the authored Button exposed `InvokePattern`.

Run `node reference/capture-separators.mjs` against the installed reference, then the release
`separators` example with `SHADCN_CAPTURE=1`, `SHADCN_STYLE=nova|vega` and
`SHADCN_MODE=light|dark`. Compare the captures with `python tools/compare_separators.py`.

![Official Nova Light Separator](screenshots/browser-separators-nova-light.png)
![Native Nova Light Separator](screenshots/native-separators-nova-light.png)
![Official Vega Dark vertical Separator](screenshots/browser-separators-vega-dark-vertical.png)
![Native Vega Dark vertical Separator](screenshots/native-separators-vega-dark-vertical.png)
