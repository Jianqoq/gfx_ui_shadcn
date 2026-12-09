# Native Toggle Group

The pinned `ToggleGroup` and `ToggleGroupItem` exports use the native direction,
toggle and focus primitives. The group owns the ordered selection. Individual
items retain their native identity during value updates, reordering and layout
changes. Roving keyboard focus is independent of selection. Controlled
changes, item and group vetoes, disabled scopes and custom content use the
same retained item path.

## Windows desktop acceptance

The current DX12 build passed 50 real windows across Nova and Vega, light and
dark. The current Chromium capture reproduced the locked value, Toolbar,
layout and availability reports. The native matrices cover 52 value states,
164 Toolbar phases, 228 availability phases and 64 settled layout
checkpoints. The ordinary profiles also verify item and group vetoes, single
and multiple selection, RTL arrows, disabling, hiding and retained reorder.

The Toolbar profiles exercise horizontal, vertical and RTL keyboard
navigation and preserve normal contrast on focusable aria-disabled buttons.
Live layout checks cover changing spacing and size in both orientations
without replacing the selected item's native identity.

More custom descendants, cross-state transition combinations and full RTL
raster comparison retain separate verification needs. The Toolbar scope
covers its Root, Group and Button composition with Toggle Group.

[Current evidence](screenshots/toggle-group-windows/evidence.json) ·
[Native values example](screenshots/toggle-group-windows/native-toggle-group-values-vega-dark.png) ·
[Chromium values example](screenshots/toggle-group-windows/browser-toggle-group-values-vega-dark.png)
