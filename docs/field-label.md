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
