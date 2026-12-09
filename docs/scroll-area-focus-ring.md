# Scroll Area keyboard focus ring

The pinned viewport transitions its outside focus shadow with the standard CSS
curve `cubic-bezier(0.4, 0, 0.2, 1)` and 150 ms duration. Its computed outline
style is `none` in the captured modes. The visible indication is the shadow.
It grows from zero spread and transparent color to 3 px with the theme ring color
at 50% alpha. Tab transfer away reverses the shadow. Clicking into the viewport
focuses it without drawing the keyboard ring.

The native viewport previously applied its final 3 px ring as soon as focus changed.
The failed-first Release regression reached 3 px at 75 ms while Chromium's sampled
spread was 2.32668 px. The viewport now uses the shared Motion shadow interpolation
for spread and premultiplied Oklab color. The two values publish together onto the
existing outside-only Rect ring, preserving the viewport's radius and keeping its
geometry independent of the animation. Reversing midway uses the same CSS reversal
rule as the other components. The instant policy applies endpoint values. Code Block
and the bare Sidebar viewport supply their own focus treatment through their
composite surfaces and configure the scroll viewport without this Motion track.

The recorder focuses with Tab and pauses the actual browser or native transition
at the captured times. It records loss of focus and mouse focus as well. The
pixel comparison checks the four-pixel bands outside the straight edges and 20 × 20 px
patches around the rounded corners. It checks viewport size, position and focus
ownership in each frame.

The 96 DPI Windows DX12 comparison covers Nova and Vega in light and dark mode.
Across 36 frames, the largest difference was one 8-bit RGB code value in 102,528
straight-edge pixel pairs and two in 57,600 rounded-corner pairs. The Chromium
midpoint spread was 2.32668 px with an opacity of 0.387781. The native snapshots
retain the input method and actual viewport geometry for every phase.
[Capture hashes and measurements](screenshots/scroll-area-focus-ring/evidence.json)

![Native Nova light ring after 75 ms](screenshots/scroll-area-focus-ring/native-nova-light-75ms.png)
![Chromium Nova light ring after 75 ms](screenshots/scroll-area-focus-ring/browser-nova-light-75ms.png)

```powershell
node reference/capture-scroll-area-focus-ring.mjs
cargo build --release --locked --features dx12 --example scroll_areas
$env:SHADCN_CAPTURE = "1"
$env:SHADCN_SCROLL_CASE = "styled-focus-ring"
foreach ($style in "nova", "vega") {
    foreach ($mode in "light", "dark") {
        $env:SHADCN_STYLE = $style
        $env:SHADCN_MODE = $mode
        & ./target/release/examples/scroll_areas.exe
    }
}
python tools/compare_scroll_area_focus_ring.py
```
