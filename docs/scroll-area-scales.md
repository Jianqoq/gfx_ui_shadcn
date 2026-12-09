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
