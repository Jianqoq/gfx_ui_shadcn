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

## Current language-matched comparison

With renderer `d22b7a3553bcb0ad885f5566a1186dbe4932ff27` and the prepared Inter
theme, the matrix captures each of 32 Nova/Vega light/dark browser scenes twice
in native windows. The first pass uses the platform language, and the second
uses the same language tag as the browser document. A separate Japanese
window verifies that `ja-JP` retains the `ja` selection. Across the 65 native
windows, all compared text boxes coincide, and every row has visible ink
with no missing glyphs. Matching the document language raises the number of
matching family sets from 28 to 32 out of 64. The comparison validates the
prepared Inter instance before treating its family as Inter and reports the
actual PostScript names independently.

The original Latin 16px title is now within 0.007813 logical px of default
Chromium. Japanese regular text uses `YuGothic-Regular` under both `ja`
and `ja-JP`. Chinese and Japanese sample advances can be numerically equal
with a different physical face, so matching line geometry alone is insufficient.

The Arabic 16px/500 title still measures 100.386932px with Dubai Medium in
native, versus 107.078125px with Segoe UI Semibold in Chromium. The pinned
Cosmic Text iterator filters named script and common fallback faces by exact
or variable weight. With Segoe UI present at 400 and 600, the 500 request
falls through to a candidate outside its preferred common family. The same
native text prepared with explicit Segoe UI Semibold for the Arabic runs,
while retaining Inter for the space, measures 107.078125px. Its screenshot
ink is 106 physical pixels wide, versus 107 in Chromium. [Pinned Cosmic Text
fallback iterator](https://github.com/pop-os/cosmic-text/blob/5ea7aae78611652a6c88ba84d8ef3e3099fb32cf/src/font/fallback/mod.rs)

The current official main revision checked on 2026-12-04 still applies the
same filter to the named script and common lists. [Official main fallback
iterator](https://github.com/pop-os/cosmic-text/blob/b07cb90a872cb9fec7fea1c72d734f81907fe3ad/src/font/fallback/mod.rs)

In the mixed sample, matching Chromium's selected families in authored spans
reduces the title advance difference from 6.6777px to 0.0078px and the description
difference from 8.3105px to 0.0225px. Both visible text extents then have
the same measured width and height. These diagnostic runs used the normal
native shaper, line layout and painter. They isolate face choice as the
cause of the tested advance differences. The component source and its
production font policy remain unchanged in this checkpoint.

## Windows platform and browser policy

A DirectWrite `MapCharacters` control returned Segoe UI Semibold for the
Arabic 500 request with both `ar` and `en-US`. It returned Nirmala UI for
Devanagari and Segoe UI Emoji for the emoji ZWJ sequence. For the Han sample
at weight 500 it selected Microsoft YaHei UI at 400 for `zh-CN`,
Yu Gothic UI Semibold at 600 for `ja-JP` and `en-US`. Chromium selected
Microsoft YaHei, Yu Gothic Medium, and Noto Sans SC respectively. Legacy
Blink font choice and its DirectWrite branch are separate parts of its
Windows policy. [DirectWrite MapCharacters](https://learn.microsoft.com/en-us/windows/win32/api/dwrite_2/nf-dwrite_2-idwritefontfallback-mapcharacters) ·
[Blink Windows fallback](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/platform/fonts/win/font_cache_skia_win.cc)

The remaining gap is ordered fallback selection using the font request,
glyph coverage and language together. Card's recipe supplies the pinned
typography and leaves font selection to shared native text. A complete
solution also has to preserve primary-font spaces, script clusters,
emoji presentation, cursor ranges and explicit caller styles. Per-subtree
language and general raster equivalence remain open. This evidence does
not promote the Card acceptance status.

Reproduce the browser with:

```powershell
node reference/capture-card-font-fallback.mjs
node reference/capture-card-font-fallback.mjs --optical-none
```

Then build and capture the native comparison:

```powershell
cargo build --release --locked --features dx12 --example card_font_fallback
python tools/capture_card_font_fallback.py --exe target/release/examples/card_font_fallback.exe
python tools/compare_card_font_fallback.py
```

The report in `artifacts/card-font-fallback/comparison.json` contains
platform and matching-document metrics and the regional Japanese control.
Existing frozen baseline reports retain their original software and inputs.
