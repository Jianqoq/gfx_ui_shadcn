# Native text clarity

The first reported AlertDialog image was gfx_ui; the second was the actual pinned browser.
The native title contained 1,304 colored edge pixels, while the browser title had none.
A primitive-only Rect/Text fixture reproduced the issue without a popup, filter or animation.
It loads the same Inter file, 14/16px, regular/medium weights, light/dark backgrounds and exact
integer/fractional layout origins. It contains no render-context option overrides.

Two configuration causes were isolated independently:

- Native acceptance windows explicitly disabled the existing physical-pixel paint fitting.
  Cached antialiased local glyphs were bilinearly sampled again at half-device-pixel origins.
  Enabling only fitting removed the extra fractional-placement softening.
- Windows UI contexts inherited Tileink's low-level RGB masks. The actual browser popup uses
  neutral grayscale edges. Selecting only DirectWrite grayscale removed the native color fringes,
  but still failed the half-pixel sharpness regression until fitting was restored too.

Core now defaults WindowConfig to fitted UI paint and RenderConfig::text to grayscale on Windows.
Explicit unfitted/RGB/BGR choices remain real options. Stable, resize and independent capture
contexts use the same declared raster policy. Layout, hit/semantic coordinates, font file, size,
weight, glyph advances and coverage/color-transfer rules remain unchanged. Presentation scopes
suspend fitting during continuous fractional animation and restore it at completion.
No Taffy change, font-specific offset, synthetic weight increase or extra smoothing is involved.

The actual GPU regression failed first on 482 neutral colored pixels; with only grayscale it
still failed on the half-pixel copy. It now passes at 1x/1.25x/2x, both backgrounds, with identical
fitted glyph pixels and unchanged fractional layout bounds. Core passed 1,284 release checks,
formatting and strict all-target Clippy. The independent crate passed 294 release tests.

The primitive comparison verifies all eight native samples have no neutral color fringes;
both fractional copies retain the integral copy's exact ink and edge uncertainty. The light
14px/500 fractional sample changed from 0.48658 to 0.24706 normalized edge uncertainty, with
less than 1% total-ink drift against the real browser sample. The metric is a diagnostic of these
samples, not a universal perceptual score or a promise of pixel-identical glyphs.
The actual popup now has zero colored title pixels, matching the browser's neutral edges.

![Native before](screenshots/native-alert-dialogs-nova-light-default-media-before.png)

![Native fixed](screenshots/native-alert-dialogs-nova-light-default-media.png)

![Pinned browser](screenshots/browser-alert-dialogs-nova-light-default-media.png)

The portable source font's optical-sizing and wrapped-text intrinsic-width gaps remain separate
from this clarity fix; they are still tracked in the full component parity work.
## Horizontal glyph positioning

The later renderer fix passes the horizontal device-pixel phase to the glyph
mask while retaining the fitted baseline. In the primitive fixture the
half-pixel move shifts native ink by 0.494–0.495 px and Chromium ink by
0.500–0.505 px. Neutral edges and stable weight are still required. The
comparator now checks sharpness and actual horizontal movement. See the
[Button comparison](button-font-raster.md#horizontal-placement) for the wider
matrix.

Run the primitive comparison from the repository root.

```powershell
cargo build --release --locked --features dx12 --example text_clarity
node reference/capture-text-clarity.mjs
$env:SHADCN_CAPTURE = '1'
target/release/examples/text_clarity.exe
python tools/compare_text_clarity.py
```

Chromium serves the primitive scene at its own intercepted URL so a Vite hot
reload cannot replace it mid-capture. The capture checks all eight expected
labels. The renderer's Windows backend acceptance test compares the actual
GPU pixels of cached text with a directly positioned glyph run.
