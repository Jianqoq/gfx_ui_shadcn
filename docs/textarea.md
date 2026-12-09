# Native Textarea

`Textarea::configure` uses the shared native editor in multiline mode. The
content-sized wrapper starts at a 64 px minimum. A wrapped placeholder
contributes to height while the value is empty. An explicit height or a
resize-handle drag constrains the viewport and preserves the editable
content's natural layout. The wrapper reuses native Label, Field and Form
relationships.

## Windows desktop acceptance

Nine current DX12 windows passed the editing, sizing and selection tests.
The editing window checks multiline insertion and a real 40 px drag of the
resize handle. The constrained cases check that scrolling preserves focus,
editing reveals the caret, and a shorter value clamps the offset. Eight
Nova/Vega light and dark profiles at 640 and 920 px matched all 56 measured box
and scroll-range values exactly. Selection backgrounds matched Chromium
pixel for pixel in all four theme and style profiles. After the browser focus
transition finished, 16 focus-ring samples matched within two RGB units.
The saved selection samples hide glyphs to isolate the highlight.

Ctrl+Home and Ctrl+End keep the caret visible in both implementations. Native
scrolls to the measured endpoints. Chromium stops 9 or 10 px from the top
and 10 px from the bottom in these constrained cases. Rich IME composition
presentation, platform scrollbar styling, general inherited styles, full
glyph raster and high-DPI captures retain separate verification needs.

[Current evidence](screenshots/textarea-windows/evidence.json) ·
[Native selection](screenshots/textarea-windows/native-vega-dark-textarea.png) ·
[Chromium selection](screenshots/textarea-windows/browser-vega-dark-textarea.png)
