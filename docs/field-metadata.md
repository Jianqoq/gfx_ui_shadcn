# Field metadata and native control availability

The official Field is a div with role=group and data-disabled styling metadata.
It is not an HTML fieldset or an inert container. Disabling its entire native root
incorrectly removed independent descendants from pointer targeting, Tab traversal
and accessibility activation. The failure also affected a nested, explicitly
non-disabled Field. A second regression showed that Field configuration overwrote
a caller's explicit root availability even when its metadata was false.

Field now only publishes its metadata context. It never calls set_enabled on its
root. Input/Button and other actual native control adapters continue resolving
physical FieldSet ancestry themselves. Arbitrary span/div controls remain usable
inside a disabled native FieldSet, as the browser requires. This fixes the root
cause rather than special-casing individual children.

FieldContext::text_state and checkable_state remain explicit conveniences: a caller
who uses them authors disabled/invalid flags on that particular control. Unrelated
controls and nested Fields do not implicitly consume the context. FieldProps::fieldset
remains an explicit context composition; it does not replace native scope resolution.
Reconfiguration detaches old metadata sources, preserves the retained context and
node identity, and does not overwrite a caller's independent set_enabled choice.

## Source attributes and conditional parts

Field publishes the configured orientation and the active disabled and invalid metadata on
its native root. The responsive orientation keeps its source value when the container changes
between rows and columns. All ten Field parts publish their source slots, including the shared
`field-label` slot used by both FieldLabel and FieldTitle.

FieldError's visible flag already removed the alert from native paint and layout. Source
selectors use a separate registry, so a hidden alert with a caller-supplied `field-content`
alias could still affect its parent's alignment. FieldError now uses the same content decision
for both visibility and source presence. The existing native owner and caller attributes are
available again when feedback returns.

The separator publishes `data-content` and includes its content slot when there is authored
content. An unconfigured FieldSet legend is absent from the source tree. Configuring it publishes
the Legend or Label variant and preserves the authored legend's identity.

Run `node reference/check-field-slots.mjs` to capture the three phases in visible Chromium.
The [browser result](../tests/fixtures/field-slots-browser.json) records source slots, changes in
orientation and metadata, and the 8px Nova gap when the error is absent. The native regression also
checks that a caller's replacement slot wins on a rendered part and cannot revive an omitted alert.
Fresh Windows captures passed the existing Nova and Vega matrix in both color modes, with 36
interaction states, 108 pointer attempts and four Tab and Enter sequences.

## Description spacing

Use `DescriptionPosition::default()` for the source recipe. The old position hint was fixed at
configuration time, so showing or clearing a validation message could leave the description
with the wrong top margin.

The automatic recipe reads committed source siblings. A preceding element with
`data-variant="legend"` gives a −6px top margin. The second-to-last description otherwise gets
−4px, and other positions use 0px. Elements hidden with display styling still count as
siblings. A FieldError that returns no content is absent from that count. The FieldSet's
anonymous native content wrapper preserves the legend and description's source adjacency.

The automatic margin resolves existing siblings during widget preparation and rechecks
committed changes before layout. It only updates when source structure or attributes change.
A caller's later margin setter owns the layout property. The browser capture records 12 spacing
states across Nova and Vega, including live legend variants and the FieldSet case.
[Browser results](../tests/fixtures/field-slots-browser.json)

The Nova and Vega Windows examples now use the automatic position. Both passed the
label activation, disabled fieldset and responsive resize sequences. Their 88 captured
layout coordinates match the earlier explicit-position baseline.

## Description links

FieldDescription applies the browser's direct-child anchor recipe to native TextLink
children. A direct link uses a 4px underline offset and the primary color on hover. A link
inside an authored element keeps its inherited foreground and any applicable outer prose rule.
The native convenience content host is transparent to the source selector, so callers can
insert links through its ordinary dynamic-children API.

The description registers the rule on its native root for the lifetime of the part.
Topology changes use the existing prose registry, and a theme color change repaints the
existing link. The browser capture checks both recipes and color modes, live primary color,
pointer activation, Enter, Space and Tab. [Browser results](../tests/fixtures/field-slots-browser.json)

The Windows DX12 fixture first measured a zero-length underline on the direct link.
After the fix, all four profiles show a continuous 77px underline on the direct link
and no underline on the nested link. The hovered and recolored links each contain
145 pixels matching the browser's exact primary color. The same runs verify stable
link geometry, pointer and Enter activation, Space behavior and Tab order. The four
EmptyDescription link profiles also pass with the shared harness.

## Error list direction

The source list keeps a physical 16px left margin and draws each outside disc at its
inline start. FieldError previously anchored its marker at the physical left, so changing
the paragraph to RTL moved the text but left the marker on the opposite side. Each retained
row now binds its marker position to the nearest layout direction. The default disc spans
the 5px extent measured in the installed browser recipe.

The browser and Windows fixture changes direction with the same rows mounted. It compares
list bounds and row identity, a wrapped English message and a Hebrew message, and the
painted marker's side and bounds. Nova and Vega in both color modes agree on 64 feedback
states and 92 row states. The 12 direction phases have identical painted marker bounds
and a maximum 1px difference at the measured line edges.
[Capture script](../reference/capture-field-error-rows.mjs)

## Evidence

The independent reference/field-metadata.tsx scene uses unchanged, pinned official
Field, FieldSet, Input and Button wrappers. Nova/Vega and light/dark yield four
scenes with nine state transitions each. Six controls cover independent Input and
Button, a span control, an explicitly metadata-bound Input, and nested Input/Button.
It records actual browser focus, effective disability and real mouse/Tab/Enter
outcomes. Source files and the reference dependency lock are SHA-256 verified.

The shared native fixture runs those same transitions through actual components.
Three permanent Release regressions verify source coverage/hashes, all 216 control
states, retained identity, explicit root availability and metadata source replacement.
The first two behavioral regressions failed before the production change.

The newly built field_metadata example also repeats every scene in actual Windows
windows: 36 states, 108 raw pointer attempts (including disabled targets), and four
Tab/Enter sequences. There are zero differences. Raw pointer input is intentional:
a semantic click helper rejects disabled targets before dispatch, so it cannot prove
native input suppression. The fixture never substitutes booleans for real input.

The durable evidence and selected settled frames are in
[screenshots/field-metadata.json](screenshots/field-metadata.json). The scope excludes
full raster equality, Field geometry and Label pointer-events-none behavior. Label
and FieldLabel have distinct rules. The subsequent [FieldLabel checkpoint](field-label.md)
removes its incorrect root gate and verifies native focus/actions and wrapped focus
paint. The standalone Label's generic disabled-group selector really does use
pointer-events-none. The subsequent [Label pointer checkpoint](label-pointer.md)
now verifies pointer-only behavior, physical portals and explicit child overrides;
cursor inheritance, arbitrary content and complete component fidelity remain open. No component is promoted to
verified, and this checkpoint does not claim completion of the whole port or App migration.
