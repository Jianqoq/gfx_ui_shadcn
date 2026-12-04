# Card font fallback on Windows

The installed shadcn Card runs in Chromium with its default optical-size behavior.
A separately named browser capture authors `font-optical-sizing: none` to isolate
that variable. Both use the same Inter file. The native window records the actual
faces selected by its glyph buffer and captures the painted text. The comparator
checks text size and line height, and measures text box and ink bounds.

## Baseline

The [source-bound report](card-font-fallback-baseline.json) records renderer
`52b4acf5345d3948abd447507e097f969175c5ae` and official Cosmic Text
`5ea7aae78611652a6c88ba84d8ef3e3099fb32cf`. It covers 32 Nova/Vega light and
dark scenes, 64 text boxes and six separate native locale controls.

- All text boxes have identical geometry and every native row produced visible
  ink without missing glyph IDs. The largest advance difference is 8.3106 logical
  pixels in the mixed-script sample. The maximum measured ink-width difference
  is 8 pixels at 1×.
- At 16px, Latin Title advance is 117.8125px in default Chromium and 118.8594px in
  native. The optical-none browser reports 118.859375px.
- The Arabic Title uses Dubai Medium in native and Segoe UI Semibold in Chromium.
  Its advances are 100.4416px native, 107.0781px in default Chromium and 107.1406px
  in the optical-none browser. The 400-weight Arabic description uses Segoe UI
  and matches its source advance in both renderers.
- With system language `en-US`, the Japanese description uses
  `MicrosoftYaHeiUI`. Supplying `ja` once at native window initialization selects
  `YuGothic-Regular`, the actual face reported by Chromium for the same Japanese
  text. The Japanese title already uses `YuGothic-Medium` in both renderers.
- Browser optical sizing leaves its family set unchanged in all 64 rows. Exact
  family strings match in 28 rows under both optical conditions. The Japanese
  Title demonstrates that a differing family label can still name the same
  PostScript face, so the report also records actual face names.

## Native window language

Document language is set before any widget prepares text. The crate pins gfx_ui
renderer `81101f9e07a73f327a64df185b78f84a69479192`, so a native host can opt in
by calling `Window::with_text_locale("ja-JP")` while setting up its window. The
same window font system serves its Card and Portal children. An omitted language
uses the window's system default.

The official Cosmic Text fallback looks up Japanese under the exact key `ja`.
The renderer maps `ja-JP` to that key and retains the loaded system and embedded
font database. This fixes the missing document-language input at window creation.
The native controls assert both the requested tag and the resolved fallback key,
then compare the selected Japanese description face with Chromium.

The [window-language report](card-font-fallback-window-locale.json) covers 38
fresh DX12 windows on that revision. Without an override, all 64 text boxes
still match the browser exactly and no native glyphs are missing. Both the
`ja` and `ja-JP` controls select `YuGothic-Regular` for the Japanese
description, matching Chromium. The system-default control selects
`MicrosoftYaHeiUI` for the same text on the validation machine.

## Ownership and remaining fidelity

Card already supplies the official title/description typography and line boxes.
Window language belongs to its font system, including its Portals. It changes
the script-level fallback key. Static 500-weight fallback still varies between
the Windows Chromium font policy and Cosmic Text. The pinned Cosmic fallback
iterator filters its script and common candidate lists for exact or variable
weight before searching other faces. Per-subtree language and
[optical sizing](cosmic-text-optical-sizing.md) also require separate verification.

The captures use the original Card typography and the installed system fonts.
The browser capture expects those fonts on the validation
machine. Font fallback does not establish complete Card raster parity.

Reproduce the browser with:

```powershell
node reference/capture-card-font-fallback.mjs
node reference/capture-card-font-fallback.mjs --optical-none
```

The `card_font_fallback` Windows example uses `SHADCN_STYLE` (`nova` or `vega`),
`SHADCN_MODE` (`light` or `dark`) and `SHADCN_CARD_FONT_CASE` (a fixture ID).
Run `cargo run --release --locked --features dx12 --example card_font_fallback`
for each combination. Capture all 32 default windows with
`SHADCN_CARD_FONT_NATIVE_LOCALE` unset. With Nova/light, additionally set it to
`case` for `han-default`, `han-zh`, `han-ja`, `arabic` and `devanagari`, then to
`ja` for `han-ja` to pass `ja-JP`. Run
`python tools/compare_card_font_fallback.py` to compare the exact measurements
and PNGs in `artifacts/card-font-fallback` and verify all six locale controls.

[Official Cosmic Text fallback iterator](https://github.com/pop-os/cosmic-text/blob/5ea7aae78611652a6c88ba84d8ef3e3099fb32cf/src/font/fallback/mod.rs)
