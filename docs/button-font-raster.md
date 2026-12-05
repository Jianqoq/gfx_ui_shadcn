# Button text rasterization

The matrix captures 192 Button labels in Nova and Vega, in light and dark themes.
Each combination covers all six variants, four Button sizes and two device-pixel
origins. It uses the pinned shadcn source, the same Inter text at weight 500 and
the actual Windows DX12 renderer. The largest measured root or label geometry
difference is 0.012 logical px.

| Profile | Composition | Colored edge pixels in 160 neutral samples |
|---|---|---:|
| Chromium default | Browser-selected LCD output | 74,816 |
| Chromium grayscale | `--disable-lcd-text` | 0 |
| gfx_ui grayscale | Normal Windows UI configuration | 0 |
| gfx_ui RGB | Explicitly requested LCD output | 76,852 |
| gfx_ui raw | Grayscale with direct sRGB coverage | 0 |

Chromium's default screenshot contains colored LCD edges on this machine.
Matching LCD modes puts dark Destructive ink within 1.6% of Chromium across the
matrix. Matching grayscale modes puts it within 4.0%. The dark Link remains
8.1–10.6% lighter in gfx_ui under matched grayscale. The native grayscale edges
have a lower normalized fraction of partial coverage for these cases. The ink
and edge measurements describe this fixture and measure different properties.

The raw native capture isolates composition. Applying the pinned shader's
single coverage transfer predicts the rendered grayscale samples within 0.00042
mean and 0.00625 maximum coverage error. This bounds any extra transfer in this
scene. The remaining grayscale difference can involve both the glyph mask and
each renderer's foreground-dependent coverage. Button remains in progress while
that difference is investigated.

An offline calculation fed the native raw masks through the same transfer with
luminance computed in linear light, encoded as sRGB and quantized into eight
bins, following the structure of Skia's grayscale correction. It reduced the dark Link gap to 4.9–7.6% and
increased the light Destructive gap from about 1.7–2.5% to 7.1–8.6%. Dark Link,
Ghost, Outline and Secondary still had about 5–8% less ink with the same
predicted transfer. The comparison leaves the renderer's current policy in
place. [Skia mask correction source](https://skia.googlesource.com/skia/+/4135cf0b57c2ef71b60ecf973d93eab37032f4f7/src/core/SkMaskGamma.h)

## Nova dark captures

- [Chromium default](screenshots/button-font-raster/browser-default-nova-dark.png)
- [gfx_ui RGB](screenshots/button-font-raster/native-rgb-nova-dark.png)
- [Chromium grayscale](screenshots/button-font-raster/browser-gray-nova-dark.png)
- [gfx_ui grayscale](screenshots/button-font-raster/native-gray-nova-dark.png)

The [summary](screenshots/button-font-raster/summary.json) records tool versions,
input hashes and all variant ranges. To capture the full matrix on Windows,
install the reference dependencies, then run these commands from the repository
root.

```powershell
cargo build --release --locked --features dx12 --example button_font_raster
python tools/capture_button_font_raster.py --exe target/release/examples/button_font_raster.exe
```

The runner prints the new artifact directory. It contains 20 raw window captures
and `comparison.json` with the per-label geometry, ink and model residuals.
