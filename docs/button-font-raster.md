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
| Chromium raw | Grayscale with unit text gamma and zero contrast boost | 0 |
| gfx_ui grayscale | Normal Windows UI configuration | 0 |
| gfx_ui RGB | Explicitly requested LCD output | 76,886 |
| gfx_ui raw | Grayscale with direct sRGB coverage | 0 |

Chromium's default screenshot contains colored LCD edges on this machine.
Matching LCD modes puts dark Destructive ink within 1.1% of Chromium across the
matrix. Matching grayscale modes puts it within 4.0%. The dark Link remains
8.1–10.5% lighter in gfx_ui under matched grayscale. The native grayscale edges
have a lower normalized fraction of partial coverage for these cases. The ink
and edge measurements describe this fixture and measure different properties.

## Isolating the text transfer

The Windows and Chromium platforms apply different text coverage corrections to
the same component colors. Native raw coverage predicts the rendered native
grayscale samples within 0.00046 mean and 0.00625 maximum error when the pinned
shader transfer is applied once. Against browser raw output, native integrated
glyph coverage is 99.55–101.05% over all 192 labels. The two raw profiles retain
the same Inter, geometry and paint as their respective default profiles.

A fixed dark Link label was also measured with only its foreground channel
changed. Chromium's grayscale profile returned about 339 units of normalized
ink at 191, 364 at both 192 and 223, and 390 from 224 through 255. With unit text
gamma and zero contrast boost it returned about 291 for all seven colors.
The browser bins luminance for mask pre-blending, so a one-channel-step change
can select a different coverage table. The observed 229 and 250 foregrounds
share a browser table, while the native transfer evaluates their luminance
continuously. The darker Link therefore has an additional grayscale weight
difference even though its CSS paint and layout agree and its raw glyph
coverage differs by at most 1.0% in this matrix.
[Skia mask tables](https://skia.googlesource.com/skia/+/4135cf0b57c2ef71b60ecf973d93eab37032f4f7/src/core/SkMaskGamma.h)

The dark Link retains its authored palette and uses the shared native text
policy. Button acceptance includes the measured raster difference between the
platforms alongside the matching geometry, authored colors and control behavior.

## Horizontal placement

The renderer now preserves the nearest quarter-device-pixel horizontal origin
in the glyph mask. The outer scene uses a physical-pixel translation and keeps
the fitted vertical baseline. This fixes the loss of the horizontal offset in
cached Text. Shadcn Button inherits the rule from Text.

The matrix pairs 96 labels at the two origins. It compares the change in ink
centroid with Chromium under the corresponding output mode.

| Pair | Previous median error | Current median error | Current maximum error |
|---|---:|---:|---:|
| gfx_ui grayscale / Chromium grayscale | 0.499 px | 0.037 px | 0.519 px |
| gfx_ui RGB / Chromium default | 0.501 px | 0.007 px | 0.038 px |
| gfx_ui raw / Chromium grayscale | 0.499 px | 0.034 px | 0.235 px |

Disabling fitting in the same layout reduced the grayscale median placement
error to 0.023 px. Its fractional samples had a median 1.69× the browser edge
uncertainty. Direct glyph-phase positioning keeps the matrix's native
grayscale edge uncertainty within 0.762–0.924× the corresponding browser
samples. The grayscale maximum centroid error still reflects differences in
how the masks and paint distribute ink across a few labels.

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

The runner prints the new artifact directory. It contains 24 window captures
and `comparison.json` with the per-label geometry, ink and model residuals.
