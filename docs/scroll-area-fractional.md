# Scroll Area fractional measurements

Base UI reads viewport `clientWidth`, `clientHeight`, `scrollWidth` and `scrollHeight`
as integer CSS pixel extents. It reads `offsetWidth` and `offsetHeight` for the rails
and for the actual thumb during pointer interaction. The corner takes the opposite
rail's integer thickness. Fractional padding and margins contribute to the geometry,
and the result of the proportional thumb calculation can be fractional.
[CSSOM View geometry](https://www.w3.org/TR/cssom-view/)

Native layout previously sent raw fractional extents to the source scrollbar math.
A 12.75 px vertical rail and an 11.25 px horizontal rail then reserved a 12.75 ×
11.25 px corner. Chromium reserves 13 × 11 px. The native rail still draws with its
authored thickness, and the scrollbar now uses the integer box size for corner
reservation, proportional length, translation and pointer travel.

The viewport keeps exact native layout measurements and allows fractional
programmatic offsets. Source visibility, overflow attributes and the viewport's
default Tab stop use the measured integer extents. A 100.25 px viewport with
100.375 px of content therefore keeps its fractional native scroll range and leaves
its default rails hidden.

A fixed-width horizontal rail supplies both inline insets. The containing block's
direction decides which edge anchors the rail. Native Scroll Area previously
assigned the CSS direction to the viewport and the content frame, leaving the
containing block with its default LTR direction. The RTL fixture put a 180.625 px
rail at x=38.25. Chromium positioned the same rail at x=82.625. The Scroll Area
root now shares the viewport's CSS direction, which lets Taffy resolve the
absolute insets using the authored RTL containing block.
[CSS absolute positioning rules](https://www.w3.org/TR/CSS22/visudet.html#abs-non-replaced-width)

The capture uses explicit fractional rails, a fractional viewport with an
automatically sized rail, and authored fractional thumb sizes. Each case records
programmatic scrolling and actual track presses and thumb drags on both axes.
LTR and RTL run under Nova and Vega in light and dark mode.

Windows DX12 matched all 168 states across 24 windows at 96 DPI. The maximum
box difference was 0.01315 CSS px, and both scroll coordinates matched exactly.
The two earlier direction matrices were rerun against the same executable and
matched all 464 states. [Capture evidence](screenshots/scroll-area-fractional/evidence.json)

![Native fractional rail in an RTL viewport](screenshots/scroll-area-fractional/native-nova-light-rtl-rails.png)
![Chromium fractional rail in an RTL viewport](screenshots/scroll-area-fractional/browser-nova-light-rtl-rails.png)

```powershell
node reference/capture-scroll-area-fractional.mjs
cargo build --release --locked --features dx12 --example scroll_area_direction
$env:SHADCN_CAPTURE = "1"
foreach ($style in "nova", "vega") {
    foreach ($mode in "light", "dark") {
        foreach ($direction in "ltr", "rtl") {
            foreach ($fixture in "rails", "viewport", "authored-thumb") {
                $env:SHADCN_STYLE = $style
                $env:SHADCN_MODE = $mode
                $env:SHADCN_DIRECTION_CASE = "$direction-$direction-$direction"
                $env:SHADCN_FRACTIONAL_CASE = $fixture
                & ./target/release/examples/scroll_area_direction.exe
            }
        }
    }
}
python tools/compare_scroll_areas.py artifacts/scroll-area-fractional-browser.json
```
