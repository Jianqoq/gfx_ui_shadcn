# Native Inter optical sizing

## Default window integration

The bundled theme's `FONT_FAMILY` selects prepared optical Inter faces on a grid
of 64 samples per logical pixel. Use that family as `WindowConfig.default_font`
and load `FONT_INTER` as usual. The original face covers the 14px optical minimum
and smaller sizes. The 32px face covers sizes above Inter's optical maximum.
In-range values resolve to the nearest grid sample with a maximum size-coordinate
error of 1/128 logical px. This bound is on the optical size coordinate. Layout
and line height continue to use the caller's exact font size. An explicit
`Family::Name("Inter")` selects the original face.

Cosmic Text supplies weight as the only runtime variation axis. Each prepared
face uses an [OpenType avar v2 table](https://learn.microsoft.com/en-us/typography/opentype/spec/avar)
to encode its optical coordinate while sharing the original outlines, glyph
variation, metrics and layout tables with the other faces. The renderer's
ordinary shape and paint paths consume the selected face with the caller's
weight. Measurement, inline runs, editing and glyph drawing use the same face
identity. No per-layout font instantiation or dependency fork is needed.

The Windows DX12 recheck with the 1,152-face collection matches all 288 boxes
in the original 48-state Chromium reference. All 96 text rows, including the
eight 28px rows, differ by at most one physical pixel in horizontal ink width.
The measured glyph faces are present for every row, and the optical-none
control remains separate. [Current comparison and hashes](screenshots/text-style-prepared-fonts/evidence.json)

The renderer registers the collection when initializing the window's font system
and excludes its aliases from ordinary fallback. The 1,152-face collection
occupies 4,480,068 bytes, versus 3,584,744 bytes for the earlier six-face asset.
In an isolated release FontDB benchmark on Windows with resident font bytes,
registration took 0.8802ms median and 1.0389ms p95 over 80 samples. Repeated face
queries averaged 1.674µs over 20,000 queries. The six-face control measured
0.0037ms, 0.0045ms and 0.075µs respectively in the same run. These measurements
exclude file access, shaping and window startup.

Regenerate `assets/Shadcn-Optical.ttc` and the Rust face index with
FontTools 4.63.0 and `python tools/generate_inter_optical.py`.
The collection SHA-256 is
`a392ddfaa6ab3767c93d656ed55d964464dab15555cf5ac71fb24700cecad4e1`.
The generator checks shared glyph table offsets and original normalized variation
coordinates at four weights. Both the Git crate and CLI-installed source embed
the same asset. The original font, weight axis, character mapping, glyph IDs
and bundled OFL are preserved.

### Prior six-face validation

With the earlier six-face DX12 release, all 288 measured typography boxes match
the unmodified Chromium reference. The 96 text rows have at most 1 physical
pixel of horizontal ink-width difference. The 30 actual Card states match
all vertical coordinates and reduce the maximum Badge horizontal offset
to 0.015625 logical px. Default Chromium comparison also passes 136 Card
structure boxes, 108 Empty boxes, and 168 Label typography boxes, with
maximum differences of 0.013672, 0.033211 and 0.041016 logical px
respectively. Another 24 physical Portal states pass the original 0.02px
threshold with a maximum difference of 0.008789px. Scope is the shipped
size set and tested Windows scenes.
## Original fidelity gap

Pinned Cosmic Text: `5ea7aae78611652a6c88ba84d8ef3e3099fb32cf`.
Both the browser and native reference load the exact same `assets/Inter.ttf`.
Its fvar table declares opsz min/default/max 14/14/32 and wght 100/400/900.

Run the text_style source/native matrix and compare its two independent conditions:

```text
node reference/capture-text-style.mjs
node reference/capture-text-style.mjs --optical-none
python tools/compare_text_style.py
```

The default capture uses untouched optical:auto. The second capture explicitly authors
optical:none on the reference application's host and keeps separate filenames, JSON,
source hashes and screenshots. Native is unchanged between comparisons.

The four original profiles contained 48 retained states and 96 text rows per condition.
Default font declarations and full-width box/line geometry agreed exactly. Before native
optical sizing, Inter ink width differed by 9px in the 24px title and 14px in the 28px
title. The latter painted 224px natively and 210px in default Chromium. On that
native baseline, disabling browser optical sizing reduced the maximum difference to 2px.

Chromium reports Inter-24pt-Medium / Inter-28pt-Medium for the enlarged default source
text, while native retains the underlying Inter-Regular font ID. Those names alone
are not a glyph-fidelity test; the independently changed browser axis policy and
actual screenshot widths provide the causal isolation.

## Native boundary

The pinned official [Font::new](https://github.com/pop-os/cosmic-text/blob/5ea7aae78611652a6c88ba84d8ef3e3099fb32cf/src/font/mod.rs#L125)
creates its variation location from wght only. Its
[font cache](https://github.com/pop-os/cosmic-text/blob/5ea7aae78611652a6c88ba84d8ef3e3099fb32cf/src/font/system.rs#L380)
is keyed by face ID and weight, without an optical-size input.
[CSS optical sizing](https://drafts.csswg.org/css-fonts/#font-optical-sizing-def)
permits the browser to select opsz from the effective font size.

A complete solution must route the same optical coordinates through shaping,
measurement, line breaking, glyph caching and rasterization. Rescaling a Text box,
changing font weight or substituting a fixed font would not implement that contract.

## Historical validation status

On the original native font path, the matched optical-none condition isolated
component leading and is labelled in the
report. It is not evidence that default optical-auto font parity is complete.
`text-style-comparison.json` preserves `default_auto_ink_bound_passes: false`.
The earlier [Empty evidence](empty.md) independently recorded the same upstream boundary.

[Default browser, 24px](screenshots/browser-text-style-nova-light-resized.png) ·
[Explicit optical-none, 24px](screenshots/browser-text-style-optical-none-nova-light-resized.png) ·
[Actual native, 24px](screenshots/native-text-style-nova-light-resized.png)

## Earlier revalidation — 2026-11-08

The exact published component 7397bff4cfa348cfd3933f7404d6f754cc3926f4 and renderer
ad2421602bdffedea2c48f9020eeb24ad60aebda reproduce the gap in four fresh native windows.
All 48 retained phases, 288 part boxes and 96 text rows still match declarations and full-width
geometry; the 28px title still paints 224px against the unchanged default browser's 210px.
The separately labelled optical-none maximum remains 2px. This is an unresolved default-source
fidelity requirement, not a test exemption that promotes Card, Empty or the registry.

Official Cosmic Text main b07cb90a872cb9fec7fea1c72d734f81907fe3ad was checked directly.
Its Font::new still accepts face ID and weight, and its font cache/get_font still key on face ID
and weight. The checked API has no optical-size argument. Advancing to that commit alone cannot
supply the missing coordinate. Neither the pinned dependency nor the official font asset changes.

[The current source/executable-bound evidence](screenshots/text-style-current-native.json)
preserves the new native captures separately from earlier checkpoint reports. The red acceptance
command is the regular comparison followed by requiring default_auto_ink_bound_passes to be true;
it failed at that revision with the native 224px / browser 210px title. The comparator retains
both independent browser conditions rather than accepting optical-none as the default source.

## Official API and issue recheck — 2026-11-09

The official default-branch src/font/mod.rs blob
26564ab8c0aa280cea7b2f57c1df341a12fa9d8a still constructs a location using only wght.
Font::new accepts database, face ID and weight; the cached font identity has no optical
size coordinate and Attrs has no public variation-axis input. Rechecking the public
API did not reveal a supported way to route opsz through the existing official shaping
and rasterization path. This observation does not justify switching to a fork.

[Issue 229](https://github.com/pop-os/cosmic-text/issues/229) is closed, but the linked
[PR 371](https://github.com/pop-os/cosmic-text/pull/371) concerns kerning and ligature
features. Its closure is not evidence that optical-size variations were implemented.
[Issue 406](https://github.com/pop-os/cosmic-text/issues/406), concerning variable
axes including optical size, remains open at this check. Limited pull-request searches
for opsz and font variations returned no matching result; that search alone cannot
establish absence of every possible upstream fix.

The component and renderer continue using the pinned official dependency. The default
browser oracle, its optical:auto behavior and comparison thresholds stay unchanged.
At this earlier checkpoint the Portal measurement was 123.328125px in
Chromium and 125.4287109375px natively at Inter 18px/500. The current
[Portal evidence](portal-text-inheritance.md) traces how the prepared face
addresses that case.

## Card advance isolation — 2026-12-04

On the 16px, weight-500 Card title, the advance of `Market is ` up to the Badge
is 74.734375px in the native layout and 74.0625px in default Chromium. Explicitly
setting Chromium to optical coordinate 16 reproduces its default advance, and
coordinate 14 reproduces its optical-none result of 74.734375px. A temporary
direct HarfRust measurement of the original bundled Inter font gives 74.734375px
at the default optical coordinate 14 and 74.046875px at coordinate 16. Changing
that coordinate accounts for the measured horizontal difference to within one
Chromium layout unit (1/64px). This isolates shaping advance for this text;
pixel output and automatic coordinate selection across fonts still need verification.

The official main ref resolves to `b07cb90a872cb9fec7fea1c72d734f81907fe3ad`.
Its font constructor selects only weight, and the cache key remains face ID plus
weight. Issue 406 is open. [Official constructor](https://github.com/pop-os/cosmic-text/blob/b07cb90a872cb9fec7fea1c72d734f81907fe3ad/src/font/mod.rs) ·
[Official cache](https://github.com/pop-os/cosmic-text/blob/b07cb90a872cb9fec7fea1c72d734f81907fe3ad/src/font/system.rs) ·
[Upstream issue](https://github.com/pop-os/cosmic-text/issues/406).

## Native optical instance experiment — 2026-12-04

The probe runs the actual Windows DX12 examples against unchanged Chromium
captures on shadcn `edba62a34be03ee45873119bd84326e036520c6f` and renderer
`4d795f268cae8fb0824cd9b1553782dbe7c7336e`. Its input is the bundled Inter
with SHA-256 `29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031`.
FontTools 4.63.0 and HarfBuzz 8.2.2 independently fixed the optical axis while
retaining the full character map, glyph IDs, and variable weight axis. Test-only
family names allowed the original and instanced faces to coexist. The ordinary
Cosmic Text buffer, wrapping, baseline, glyph preparation, and DX12 paint code
processed each face.

In the Card test, only the 16px title selected the optical instance. Each of
the three conditions ran 10 physical windows and 30 states, including width
changes with retained focus, pointer and keyboard activation, LTR/RTL, and
both palettes and styles.

| Inter in the Card title | Maximum Badge x difference | Maximum vertical difference |
| --- | ---: | ---: |
| Original face | 0.671875px | 0px |
| FontTools instance at 16 | 0.015625px | 0px |
| HarfBuzz instance at 16 | 0.015625px | 0px |

The typography test selected 16, 18, 24 and 28 optical instances as the real
title and label changed size. Each native condition measured 48 states and
96 actual text rows against the default Chromium reference. The capture
preserved the retained widget IDs and ran resize, palette, serif and reset
actions. All measured boxes and line heights matched. The ink-width check
uses the same screenshot threshold as `tools/compare_text_style.py`.

| Inter logical font size | Rows | Original max ink-width error | Instanced max ink-width error |
| --- | ---: | ---: | ---: |
| 14px | 24 | 1px | 1px |
| 16px | 16 | 2px | 0px |
| 18px | 16 | 2px | 1px |
| 24px | 8 | 9px | 1px |
| 28px | 8 | 14px | 1px |

Serif controls had 0px of ink-width difference in both native conditions.
The ink result measures the horizontal colored extent of the screenshots.
Individual antialiased pixels and other platforms are outside that comparison.
The local reference and measured output are under
`artifacts/card-optical-sizing`.

For this font, retaining the full face produced 634,156 to 640,404 bytes per
HarfBuzz instance. Twenty release-mode runs per coordinate measured medians
of 31.908 to 53.403ms and a maximum of 58.008ms on the Windows test host.
The process already had the source face in memory. File I/O, database
registration, and later shaping are outside those timings. FontTools took
1.21 to 1.59 seconds per coordinate during the one-time cross-check. The
released `hb-subset` 0.3.0 Rust wrapper failed to build on MSVC with a Unix
path import and signedness errors. Its bundled upstream C API compiled
successfully and supplied the HarfBuzz measurements.
[HarfBuzz axis instancing](https://harfbuzz.github.io/harfbuzz-hb-subset.html#hb-subset-input-pin-axis-location) ·
[FontTools partial instancing](https://fonttools.readthedocs.io/en/latest/varLib/instancer.html).

Cold font-instance construction at these costs needs to happen ahead of
layout or on a worker. A runtime instance cache also needs to preserve
the source face's fallback behavior during custom and fractional font-size
changes. An official shaping-level axis API would let resolved coordinates
flow through the `FontSystem` key, glyph identity, and Tileink's scaler.
Tileink's current glyph key contains face, weight and size, and its scaler
applies only `wght`. The demonstrated native instances carry both shaping
and drawing through the same face bytes. This experiment informed the
preloaded production instances described above.
