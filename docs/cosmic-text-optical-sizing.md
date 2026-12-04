# Official Cosmic Text optical-size boundary

This is an open fidelity requirement, not a resolved component issue. Keep official
Cosmic Text and the default browser source unchanged. No dependency fork, geometry
compensation or font-asset replacement is used.

## Reproduction and evidence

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

The four profiles contain 48 retained states and 96 text rows per condition. Default
font declarations and full-width box/line geometry agree exactly. Default Inter ink
width differs by 9px in the 24px title case; the maximum is 14px in the 28px title.
The latter native width is 224px and default browser width 210px. Disabling browser
optical sizing reduces the matrix's maximum ink-width difference to 2px.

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

## Completion status

The matched optical-none condition isolates component leading and is labelled in the
report. It is not evidence that default optical-auto font parity is complete.
`text-style-comparison.json` preserves `default_auto_ink_bound_passes: false`.
The existing [Empty evidence](empty.md) independently records this same upstream
boundary. Broader font/raster review and the full registry remain in progress.

[Default browser, 24px](screenshots/browser-text-style-nova-light-resized.png) ·
[Explicit optical-none, 24px](screenshots/browser-text-style-optical-none-nova-light-resized.png) ·
[Actual native, 24px](screenshots/native-text-style-nova-light-resized.png)

## Current-version revalidation — 2026-11-08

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
it currently fails with the native 224px / browser 210px title. The ordinary comparator retains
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
The independently recorded Portal failure (Inter 18px/500: browser 123.328125px,
native 125.4287109375px) therefore remains an explicit fidelity gap. See
[Portal evidence](portal-text-inheritance.md); no registry acceptance status is promoted.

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
