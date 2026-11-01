# Native/browser typography evidence

The reference is the official installed Base registry at the pinned manifest revision, Nova or
Vega / Neutral / bundled Inter. The two user attachments map to native-fields.png first and
browser-fields.png second. Both use the same Inter font bytes; tests check the resolved native
font face, weight 500 and 106.06640625px shaping advance for the reference button label.

## Independently measured causes

1. Intrinsic measurement previously applied ceiling to each text leaf. Fractional advances and
   line heights now stay exact through layout and Text::measure_text_size. Paint fitting remains
   separate. A fractional line box is not itself a placement bug.
2. Button omitted bg-clip-padding. Its transparent border contributed to the layout/hit target
   and was incorrectly painted with the background. Padding-box clipping fixes the visible frame
   without reducing the control's size. The paired Nova field button now paints 126 x 30px on both
   paths, inside a 32px-high layout box. The real-window regression samples the transparent top
   and left edges, samples the filled interior, then presses the transparent edge.
3. FieldTitle incorrectly reused FieldLabel's 19.25px line height. The official installer removes
   the earlier leading-snug when merging the later text-sm utility, leaving FieldTitle at 20px
   in Nova and Vega. FieldLabel retains 19.25px. This recipe error reduced the Nova wrapped field
   from 65px to 64.25px and moved the following button 0.75px upward. The corrected native and
   browser metrics both place the following button at y=476.5.

## Shared baseline correction

At 1x scale, with the same Inter font and weight:

| Role | Size / line height | Former raster baseline | Shared native/browser baseline |
| --- | --- | --- | --- |
| Heading | 16 / 24 | 17 | 18 |
| FieldLabel | 14 / 19.25 | 14 | 15 |
| FieldTitle | 14 / 20 | 15 | 15 |

Tileink now rounds font ascent/descent before flooring upper half-leading and adding the exact
line top. `text_layout_runs` supplies this geometry to owned/retained text layout and gfx_ui's
underlines, carets and selection; `text_hit` uses the same visible lines. Glyph shaping offsets
are applied once, with the same origin for raster and outline text. The former Y truncation and
old UI hit path have been removed. Empty paragraphs retain their own editing line boxes.

Chromium rounds font ascent/descent before constructing ordinary inline line metrics. See the
primary [font-metric implementation](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/platform/fonts/font_metrics.cc)
and [inline metric construction](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/layout/inline/inline_box_state.cc).
Browser baseline evidence uses an offscreen inline baseline marker with the element's computed
font/line height, together with Canvas font metrics; it is not inferred from antialiasing pixels.
The reference capture records both measurements in browser-typography-metrics.json.

The installed-browser reference records 48 combinations of size, weight and line height,
including fractional and negative leading. The external native regression compares the actual
retained Text buffer through the same public line-placement view used by the renderer. All 48
baseline and box-height pairs agree; this does not assert identical antialiasing, optical sizing
or every font's platform metrics. The raw shaper's fractional values remain valid measurement
inputs; they are not compared directly to browser integer baselines. No component offset or
compatibility baseline mode is retained. Component statuses remain in_progress pending the full
visual/interaction review for all public parts.
