# Sonner custom content and stack transforms

This candidate is based on component revision
`66205215a3e8aac3c22eef2a21e4ffd3382066be`. It deliberately retains renderer
`4dd503b26dbd26d32d9f0bafdcd336a3818e9e7b`, Tileink
`1fb6f7602bc99d5a19dfec421b19e56c532a059b` and Motion
`ed9807a0d35ecf6eb7270b73649fed67b7fce72f`. There is no public API, dependency
or lock change. App integration and its separate newer dependency candidate remain
under the existing HOLD.

## Root causes and invariants

The official Sonner 2.0.7 unstyled content uses block flow. The native translation
has an additional flex-only content wrapper. Without flex growth this wrapper can
collapse to zero width around a percent-width custom child. Unstyled native content
now grows into the notice; styled content keeps the official intrinsic column.
Callers can use a percent-width custom root without hard-coding 356 pixels.

The stack pose was previously applied only to the native root Rect. Its children
retained their original scale: a 338.2-pixel root could still paint a 356-pixel
custom child beyond its right edge. Marking the existing root as a view transform
propagates the same affine through ordinary and dynamic descendants. This uses the
existing renderer capability and Motion execution. It is a root-cause correction,
not clipping or a special offset.

Collapsed, expanded, collapsed again and promoted rows retain the same native row,
custom widget and text identities. All descendants share the row's affine. Existing
placement, expansion direction, scale origin and animation timing are unchanged.
No new peek-corner, notification-center or blur behavior is introduced.

## Verification

Two failed-first Release regressions record the zero-width percent child and
unscaled descendant. They now cover 820, 420 and 300-pixel model widths, subsequent
resize back to 820, scales 0.95, 0.90 and 1.0, and retained child identity.

`examples/sonner_custom_stack.rs` drives actual DX12 windows with the default
animated Motion policy. Six profiles cover Nova/Vega, light/dark, and desktop/narrow
windows. Each profile checks four phases, nested Rect/Text projection and identity.
The total is 66 row states and 132 exact solid-pixel samples checking the painted
inside and the area beyond the transformed row. Run:

```powershell
$env:SHADCN_CAPTURE='1'
$env:SHADCN_SONNER_CUSTOM='nova-light-820'
cargo run --release --features dx12 --example sonner_custom_stack
python tools/compare_sonner_custom_stack.py
```

Run the example for every profile listed by the pixel verifier before running that
verifier. The settled geometry tolerance is 0.035 pixels. The six native captures
are independent profiles; they do not claim whole-browser parity or a continuous
interactive-resize performance measurement.

The accompanying [validation report](screenshots/sonner-custom-stack-native.json)
binds the exact tested sources, executable, captures and dependency revisions.
Standard Sonner acceptance protects normal notices, action and cancel behavior,
keyboard focus, placement, dismissal, expiry and the live Motion path.

## Remaining scope

Sonner and the full 64-component port remain in progress. These corrections do
not close arbitrary custom style/icon fidelity, all intrinsic unstyled-content
cases, touch, platform visibility, full raster/DPR or assistive-announcement gates.
