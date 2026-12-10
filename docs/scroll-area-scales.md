# Scroll Area at different backing scales

The regular ScrollBar previously rounded a pointer assignment on the physical pixel grid.
At 125%, the first vertical thumb moved the viewport by 85.6 logical px in native DX12.
Chromium moved it by 86 logical px. A press on the additional track produced 290.4 px
natively and 291 px in Chromium. Both runtimes received the same logical pointer positions.

ScrollBar presses and drags now use the same signed logical-pixel rounding as native
focus reveal. Chromium's half ties go toward the greater integer for both signed
horizontal and vertical values. The same rule applies to each ordinary wheel listener's
assignment. For example, two listeners receiving about 26.667 CSS px each produce
54 px at 150%. Each listener starts from the offset assigned by the preceding one.

## Desktop reproduction

The test computer reported one 96-DPI monitor. The fixture applies each requested
backing scale to an isolated Windows DX12 window through the renderer's surface API.
Automation exercises its normal hit testing and input handlers. Each capture verifies
the physical framebuffer dimensions and the logical root dimensions. An actual
Windows monitor DPI change remains a separate platform check.
[Microsoft's WM_DPICHANGED reference](https://learn.microsoft.com/en-us/windows/win32/hidpi/wm-dpichanged)

The Chromium recorder checks devicePixelRatio and reads the actual DOM wheel delta.
It requests an input yielding 40 logical px at every scale and also records a
smaller wheel event whose input delta can be fractional. Both windows
receive the corresponding logical inputs. The state comparison reads viewport offsets,
thumb bounds and backing dimensions.

The 32 Windows DX12 windows covered 320 states across Nova, Vega, light and dark,
both scrollbar axes, and four backing scales. All states matched within the geometry
tolerance of 0.025 logical px. The viewport offsets and thumb origins matched exactly.
The largest thumb-length difference was approximately 0.015 logical px.
The 204 earlier windows reproduced all 1,436 comparison states with their previous raw results.
[Capture hashes and comparison](screenshots/scroll-area-scales/evidence.json)

```shell
node reference/capture-scroll-area-scales.mjs
cargo build --release --locked --features dx12 --example scroll_area_duplicate
# SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_DUPLICATE_AXIS=vertical|horizontal, SHADCN_DUPLICATE_DPI=100|125|150|200
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-scales-browser.json
```

## Changing the backing scale in one mounted window

The DX12 fixture applies 100%, 125%, 150%, 200%, and 100% in sequence.
Chromium applies the same scales to the original page through DevTools.
Before each change, the viewport has keyboard focus and a 40 logical px
scroll offset. The capture checks that focus, scroll position, and both thumb
bounds survive the change. It then drags the additional thumb by 18 logical px.
Each scale has the same 540 × 320 logical viewport, with the actual framebuffer
dimensions verified from the captured image.

All 40 stages across eight windows matched Chromium in focus, exact scroll
offsets, and backing dimensions. Vertical drags ended at 126 px and horizontal
drags at 127 px at every scale. Thumb origins matched exactly. The largest
thumb-length difference was 0.01515 logical px. This capture covers a live
renderer surface change on one monitor. A Win32 window move between displays
with different DPI remains a separate platform check.
[Live scale measurements](screenshots/scroll-area-scales/live-transitions-evidence.json)

```powershell
cargo build --release --locked --features dx12 --example scroll_area_duplicate
$env:SHADCN_CAPTURE = "1"
$env:SHADCN_DUPLICATE_DPI = "transitions"
foreach ($style in "nova", "vega") {
    foreach ($mode in "light", "dark") {
        foreach ($axis in "vertical", "horizontal") {
            $env:SHADCN_STYLE = $style
            $env:SHADCN_MODE = $mode
            $env:SHADCN_DUPLICATE_AXIS = $axis
            & ./target/release/examples/scroll_area_duplicate.exe
            if ($LASTEXITCODE) { throw "Native scale transition failed" }
        }
    }
}
node reference/capture-scroll-area-scale-transitions.mjs --compare-native
```

## Changing backing scale during a thumb drag

The mounted fixture moves the additional thumb by 9 CSS px, changes the
backing scale with the button still pressed, then moves the thumb another
9 CSS px and releases it. Windows and Chromium keep the same offset
through the scale change and agree on the final position. Starting at
40 px, vertical drag reaches 83 px before the scale change and 126 px at
release. Horizontal drag reaches 84 px and then 127 px. The scale change
preserves the focus state established by pressing the thumb.

The 40 stages include 32 changes across eight Windows DX12 windows. Both
thumbs keep matching origins. The largest length difference is 0.01515
CSS px. The focus-first run also passed again on all 40 stages.
[Held-thumb comparison and capture hashes](screenshots/scroll-area-scales/live-transitions-evidence.json)

For the native loop above, set `SHADCN_DUPLICATE_HELD_DRAG=1` in addition to
`SHADCN_DUPLICATE_DPI=transitions`. Compare the captures with:

```powershell
node reference/capture-scroll-area-scale-transitions.mjs --held-drag --compare-native
```

This run verifies capture retention through changes to the renderer's
backing surface on one display. Windows-issued DPI changes and window
moves between displays remain separate platform checks.
