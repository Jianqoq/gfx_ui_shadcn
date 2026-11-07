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
