# FieldLabel metadata, association and descendant focus

The pinned FieldLabel recipe inherits Label, but its named Field-group disabled
selector only changes opacity. It does not add pointer-events-none for that named
group. Applying FieldContext.disabled to set_enabled on the whole label root
incorrectly disabled otherwise enabled nested controls, removed them from Tab
traversal, and overwrote the caller's explicit root availability.

FieldLabel now retains physical hover, keyboard focus and root availability while
metadata changes. Native descendants still resolve their own authored disabled flags
and physical FieldSet ancestry. Plain labels fade through the existing opacity
surface. A label wrapping a Field keeps the source's distinct opacity behavior.
Reconfiguration retains custom children and their event handlers.

A separate actual-window regression caught missing wrapped focus paint. The source
has-[:focus-visible] border/ring rule does not depend on Field metadata. An enabled
nested button can therefore keep the outer focus border/ring while the Field's
data-disabled flag is true. Removing the metadata guard from that focus predicate
fixes the root cause; it does not force focus onto disabled native controls.

## Independent evidence

The official browser fixture uses unchanged pinned Field, FieldContent, FieldLabel,
FieldSet, Input and Button wrappers. It covers direct, content and wrapped labels
in Nova/Vega and light/dark: 12 scenes, 108 metadata/native-disability states and
432 control state readings. It clicks actual label text and the nested button,
records focus and activation counts, and sends real Tab/Enter. Direct/content labels
use explicit associations; the wrapped label uses the first implicit native control.
All source files and the reference dependency lock are hash verified.

Three permanent Release regressions cover the source/axis matrix, every control's
native disability and focus capability, node identity, explicit root availability
and reconfiguration. Both behavioral regressions failed before the root-gate fix.
The real-window driver repeats all 12 scenes, 216 pointer attempts and 12 keyboard
sequences. Mouse activation leaves focus on the nested button, while label-text
activation focuses the associated input. Actual disabled controls remain suppressed.

The visual regression samples the wrapped border and outer ring in all four themes
while the enabled button has keyboard focus under disabled Field metadata. All
eight samples failed before the focus fix, and pass afterward with the existing maximum
per-channel difference of 2. These checks compare corresponding local paint points,
not whole images or layout geometry. Browser PNG hashes prevent stale references.

The focused editor's repeating caret clock intentionally prevents whole-window idle.
The driver reads committed focus/state during those intermediate observations, then
uses the ordinary presented-idle barrier after Tab reaches the button for final
paint. It adds no timer, sleeps, disabled animation or production special case.

Durable results and selected frames are in
[screenshots/field-label.json](screenshots/field-label.json). Full raster/geometry,
wrapped hover descendant selectors and arbitrary custom content remain separate
fidelity gates. The subsequent [Label pointer checkpoint](label-pointer.md) verifies
the generic disabled-group pointer, explicit child override and physical portal paths.
No component status is promoted and the App has not migrated.


## Descendant focus and layout

The earlier focus predicate followed controls registered with LabelLink.
An independently focusable child inside a wrapped Field could receive
keyboard focus without activating the wrapper border or ring. FieldLabel
now reads the committed focus-visible owner and resolves the current
physical source ancestry. This covers arbitrary keyboard-focusable
children and retained hierarchy changes, including a descendant whose
focus visibility changes on the same owner. LabelLink keeps the existing
editor pointer-focus policy. Disabling the Field metadata alone leaves
an independently enabled descendant eligible for the outer ring.

The native paint surface fills the label's authored bounds. Its internal
opacity and content hosts follow static positioning, so the wrapper's
absolute descendants get their containing block from authored roots.
Empty caption and content slots leave the flex layout. Reconfiguration
can restore either slot without replacing the widgets.

The [Switch composition receipt](screenshots/switch-field-label/summary.json)
covers an unrelated button, an ordinary Switch, an invalid Switch, a bare
FieldLabel and a standalone invalid Switch. Keyboard focus on the ordinary
Switch draws both its own focus ring and the wrapping label's ring in the
pinned browser. The invalid Switch keeps its destructive border and ring.
The wrapped label's outer ring follows keyboard-visible focus, then clears
when it leaves the label or becomes pointer focus. The comparison includes
both light and dark Nova/Vega windows.


All 32 settled states match in the four browser and DX12 window pairs.
The maximum layout difference is 0.01 logical px. Across the sampled
switch regions and straight wrapper edges, the highest region mean is
1.01 RGB levels and the largest individual channel difference is 25 at
an antialiased edge. The peer button uses the same authored width in both
fixtures. The 12 earlier FieldLabel scenarios also match their 108
recorded states and reproduce all eight outer-ring and border samples.

- [Browser peer focus](screenshots/switch-field-label/browser-nova-light-peer.png) · [Native peer focus](screenshots/switch-field-label/native-nova-light-peer.png)
- [Browser checked Switch](screenshots/switch-field-label/browser-vega-dark-checked.png) · [Native checked Switch](screenshots/switch-field-label/native-vega-dark-checked.png)

```powershell
cargo build --release --locked --features dx12 --example switch_field_label
python tools/capture_switch_field_label.py --exe target/release/examples/switch_field_label.exe
```
