# Default native action focus

The pinned Base actions use real unstyled HTML buttons when no render component is supplied.
Tailwind's outline-color token and the browser's auto outline remain active. The native
DialogButton already owned focus input but omitted that independent foreground paint.

Default actions now bind two independent outline strokes to the shared visible-focus state:
the inner 2px stroke uses Neutral ring at 50% alpha on the border-box centerline; the white
2px contrast stroke has a 1px outward centerline offset. The inherited centerline corner
radius has a 3px minimum. These rules follow actual official captures and Chromium's
[outline painter](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/paint/outline_painter.cc).
The source changes dark tokens without setting a dark CSS color-scheme, so both token modes
retain the same white contrast stroke.

The renderer's RectOutlineLayer is general geometry, separate from outside-only rings and
shadows. It follows current surface projection and radius at paint time. Focus and theme
publications replace the tiny retained list; stable frames borrow it. There is no new layout
wrapper, text shaping, animation clock, widget reconstruction or per-frame list allocation.
Explicit caller outlines can replace the default property normally. Reconfiguration retires
old palette/disabled sources through the existing node-owned Bindings.

Same-owner pointer clicks preserve a keyboard-acquired visible-focus cue. A click that
actually transfers focus starts pointer modality; ordinary keyboard input reveals that
owner's cue again. The shared SDK fix corrects native input ownership instead of forcing
the button's skin to invent its own modality.

Reproduce official evidence with:
~~~powershell
node reference/capture-action-focus.mjs
~~~

The native_action_focus example exercises actual Tab, same-owner click, pointer transfer,
keyboard input, blur, and 0/3/8/20px radius changes. Four Nova/Vega Light/Dark profiles each
retain nine states. The comparison checks actual focus ownership, boxes, both solid-color
strokes, their interior half, and four corner regions. It does not claim whole-page glyph
raster equality, other platforms, arbitrary scaling, or complete Tooltip/64-component parity.

~~~powershell
cargo build --locked --release --features dx12 --example native_action_focus
python tools/capture_native_action_focus.py --exe <absolute Release executable>
~~~

The original failed-first evidence includes a screenshot probe showing the missing outline,
the DialogButton paint regression, and the SDK's same-owner pointer modality regression.
Semantic tests also cover live palette changes, disabled state, preserved shadows/rings and
source retirement. Formal component status changes only after each component's full acceptance.

Capture JSON is byte-addressed evidence. The shared evidence_json writer emits UTF-8 without
a BOM and structural LF bytes on every host, while preserving embedded source CRLF inside JSON
strings. Default Windows text output used CRLF; Git's LF policy then changed two capture files'
bytes and invalidated their recorded hashes. A failed-first Windows regression locks the writer
contract, and publication also checks each recorded capture hash against the actual Git blob.
This fixes serialization at its source; hashes are not relaxed or excluded.
