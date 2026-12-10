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

## Default Windows document-language policy

The normal Windows shadcn theme now passes the reference `Inter, sans-serif`
script preferences to the renderer. The renderer keeps Inter for covered
graphemes. For missing Arabic or Han graphemes, the owning window's document
language determines the order of applicable installed families. Hebrew requests
prefer Arial in the tested Windows inventory. A missing family or unsupported
cluster falls through to the ordinary shaping path.
Cosmic Text and Taffy stay on their original official revisions.

The same-font comparisons use unmodified Chromium optical sizing with the
same language on both sides. Each source case runs with its documented
language, then also with the native default language on both sides. This
matters for Arabic. The Chromium `sans-serif` face is Segoe UI under `ar`
and Arial under `en-US`, even for the same string. Comparing a Windows
default-English Card with Chromium explicitly set to Arabic compares
different font policies.

With the final locked renderer in DX12, both language-matched groups agree on all 64
font family sets and text boxes. There are no missing glyphs across 65
native captures. Maximum advance difference is 0.023 logical px and
maximum screenshot ink width difference is one physical pixel.
The Arabic title under `ar` takes Segoe UI Semibold at its physical
weight of 600 for the requested 500. The English mixed sample uses
Arial and Noto Sans SC. Native glyph records confirm weights of 400 and
500 for the Noto variable face, even though its base PostScript name
includes Thin. The visible source text and glyph ranges remain the same
during measurement, painting and editing.

The expanded matrix adds Hebrew and Inter digits under both Hebrew and
platform-default English. Native and Chromium use ArialMT for Hebrew in all
eight title/description comparisons per language group. Inter supplies the
digits and spaces. Both language groups agree on 72 family sets and text boxes.
Across 73 actual native windows there are no missing glyphs, the largest
advance difference is 0.0224 logical px, and the largest ink-width difference
is one physical pixel. This policy also drives the
[RTL ItemDescription link](prose.md#evidence-and-remaining-fidelity).

Other scripts use the renderer's ordinary font matching path. The default
window language is an initialization setting. A Card subtree can supply its own
font fallback locale through the inherited native text style.

## Optical font and window-language baseline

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

## Current optical collection evidence

The capture verifier checks the shipped collection's PostScript face and its
1/64px optical coordinate before normalizing the reported family to Inter.
The old verifier expected the names and fixed size list from the earlier
six-face experiment. It rejected the current `ShadcnOptical16` face even when
the renderer and browser selected equivalent fonts. The corrected verifier
retains the strict face check and rejects a nearby but incorrect coordinate.

The current Windows DX12 rerun covers 73 native windows and 72 reference
scenes. Both the system-language and document-language comparisons matched
all 72 face-family sets and all text boxes. There were no missing glyphs.
Maximum advance difference was 0.0224 logical pixels, and maximum visible ink
width difference was one physical pixel.

## Local language in a Card

Declare the locale at the Card root, or at any native descendant that starts a
new language scope. CardTitle and CardDescription keep their existing default
font, weight, and line height as before.

```rust
ctx.provide_text_style(card.id(), TextStyle {
    fallback_locale: Some("ar".into()),
    ..Default::default()
})?;
```

A fixed `en-US` Chromium document with `lang=ar` on the installed Card uses
Segoe UI Semibold for the Arabic title, even though the page-level language
selects Arial. For the same 16px string, the two source advances are
107.078125px and 83.453125px. The equivalent Japanese Card uses Yu Gothic in
place of the English document's Noto Sans SC.

Renderer `33b476db2ffad22cea229641370c717b8d4e30c1` resolves the locale from
the nearest retained text scope before applying preferred script fallback.
The frame prepares glyphs and intrinsic metrics from the same declaration.
In the failed-first native test, changing a scope to `ar-SA` previously left
the real glyphs in Arial. The corrected test checks the switch on the same
Text, independent sibling and primary Inter text, direct size measurement,
and restoration of the parent locale when the declaration is cleared.

The scoped comparison passes all 36 Nova/Vega light/dark DX12 scenes against
the installed Chromium Card. All 72 text boxes and family sets match, and
both renderers use the same 107.078125px advance for the Arabic title. The
largest advance delta is 0.0224 logical pixels and visible ink widths differ
by at most one physical pixel. The matching window-locale groups also pass,
for 109 native windows across all three groups and the Japanese regional case.

## Languages in one Card paragraph

`TextSpanStyle::fallback_locale` selects the locale for an individual span.
`InlineNode::styled` accepts the same declaration in a Card's `InlineText`.
Spans with no locale continue to use the surrounding Text scope.

```rust
let arabic = InlineNode::styled("الحساب", TextSpanStyle {
    fallback_locale: Some("ar".into()),
    ..Default::default()
});
```

The installed Card reference puts two copies of the same Arabic word, one
Japanese span and one Simplified Chinese span in a single paragraph. Chromium
uses Segoe UI, Arial, Yu Gothic and Microsoft YaHei respectively. The native
fixture records the physical fonts on each authored span. A comparison of the
whole paragraph's font set would miss two spans exchanging fonts.

Renderer `655f68d9eb639e5c81917e3e007ab37220d37953` attaches the locale to
source ranges without consuming the caller's inline span metadata. The failed
baseline selected Arial for both Arabic spans. The native regressions verify
font selection on the retained text, scope changes, CRLF edits, left-of-caret
inheritance and restoring paragraph defaults with a full replacement.

The browser and native captures report visual order, per-span face, glyph
count and advance. The pinned Cosmic Text revision appends independently
shaped chunks of a right-to-left word in source order. The original Card
capture painted the slash after both Arabic words.

A dependency-only reproduction uses `ShapeWord::new` with `Level::rtl()`
and the UTF-8 word `الحساب /`. With Arial throughout, the returned glyph
source starts are `[13, 12, 10, 8, 6, 4, 2, 0]`. Giving the slash at byte 13
Consolas changes the order to `[12, 10, 8, 6, 4, 2, 0, 13]`. Each compatible
font run shapes in RTL order, and the engine appends the separate runs in
source order within the word. [Pinned Cosmic Text word shaping](https://github.com/pop-os/cosmic-text/blob/5ea7aae78611652a6c88ba84d8ef3e3099fb32cf/src/shape.rs#L818-L907).

The final DX12 run captured 113 windows. The four inline-language windows
cover both themes and both palettes. All 32 localized spans match Chromium's
physical PostScript faces and glyph counts. The eight text boxes coincide;
per-span advances differ by at most 0.014649 logical pixels, and the line ink
edges differ by at most one physical pixel each.

The original eight inline text boxes reproduce the visual order issue. The browser
run indices are `[0, 3, 2, 1, 4, 5, 6, 7]`; the original native run used
`[0, 3, 1, 2, 4, 5, 6, 7]`.

Renderer `8f60bce6c96ef033a9e00900331490e73ef15891` restores cluster order before laying out the affected
words. The capture samples the same prepared glyphs the painter draws. The strict
comparison matches all eight visual orders and retains matching fonts and
text boxes. Per-span advance differs by at most 0.014649 logical px and each
line ink edge differs by at most one physical pixel. The retained text and its
selection offsets use the original source.
[Strict Windows comparison](screenshots/card-rtl-word-order/evidence.json)

[Windows before](screenshots/card-rtl-word-order/native-before.png) ·
[Windows after](screenshots/card-rtl-word-order/native-after.png) ·
[Chromium reference](screenshots/card-rtl-word-order/chromium.png)

### Official upstream recheck

On 2026-12-07, the renderer's locked revision
`5ea7aae78611652a6c88ba84d8ef3e3099fb32cf` and
[official main `b07cb90`](https://github.com/pop-os/cosmic-text/blob/b07cb90a872cb9fec7fea1c72d734f81907fe3ad/src/shape.rs)
both fail the same two dependency-only Release regressions. They require only
the two Windows system fonts and use no gfx_ui layout or rendering.

- Shape `اب /` at `Level::rtl()` with the first five UTF-8 bytes in Arial
  and the slash at `5..6` in Consolas. The correct glyph start order is
  `[5, 4, 2, 0]`; both revisions produce `[4, 2, 0, 5]`. The all-Arial RTL
  and mixed-font LTR controls preserve the correct order.
- In one Buffer, set rich spans `Options `, `الحساب`, ` / `, `الحساب` and
  ` · Details` with the same fonts. Tag the two Arabic spans and the separator
  with distinct metadata. At 16px in a 400px row, inspect the physical x bounds
  of their non-whitespace glyphs. The slash must fall between the two words.
  On both unmodified revisions, the first forced-LTR `Wrap::Word` case places
  it after both words, matching the existing Card failure.

A local upstream test preserved the shaper's order within each compatible
font run and placed those runs in RTL visual order within the word. Both
regressions passed, including LTR and RTL paragraph bases with `Wrap::Word`
and `Wrap::None`. The runtime dependencies still reference the official
revisions. On 2026-12-10, the official remote still advertised `b07cb90`
as main, and both tests still failed when run against that exact revision.
[Unicode bidirectional reordering rules](https://www.unicode.org/reports/tr9/#Reordering_Resolved_Levels)

## Reproduction

```powershell
cargo build --release --locked --features dx12 --example card_font_fallback
python tools/capture_card_font_fallback.py --exe target/release/examples/card_font_fallback.exe
node reference/capture-card-font-fallback.mjs
node reference/capture-card-font-fallback.mjs --optical-none
node reference/capture-card-font-fallback.mjs --platform-language
node reference/capture-card-font-fallback.mjs --platform-language --optical-none
python tools/capture_card_font_fallback.py --subtree-language --exe target/release/examples/card_font_fallback.exe
node reference/capture-card-font-fallback.mjs --subtree-language
node reference/capture-card-font-fallback.mjs --subtree-language --optical-none
python tools/capture_card_font_fallback.py --inline-languages --exe target/release/examples/card_font_fallback.exe
node reference/capture-card-font-fallback.mjs --inline-languages
node reference/capture-card-font-fallback.mjs --inline-languages --optical-none
python tools/compare_card_font_fallback.py --subtree-language --inline-languages
```

To reproduce only the RTL order gate, run the three `--inline-languages` capture
commands above, then run
`python tools/compare_card_font_fallback.py --inline-only --require-inline-order`.
This checks the same four Nova/Vega light/dark profiles and saves
`artifacts/card-font-fallback/comparison-inline.json` independently of the full report.
The locked DX12 build passes the strict comparison against the existing
Chromium 158 reference. It retains the original browser fixtures.

The report in `artifacts/card-font-fallback/comparison.json` measures both
language-matched groups and the Japanese regional control. It checks visible
width, advance, selected families, text boxes and missing glyphs. It retains
the optical-none capture as an independent control. Physical PostScript
names remain in the report when a browser and font database give one face
different family labels. Existing frozen baseline reports retain their
original software and inputs.
