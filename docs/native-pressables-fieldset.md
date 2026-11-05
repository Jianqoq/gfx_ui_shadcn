# Native pressable FieldSet scopes

The pinned Base parts do not all use the same disabled-button policy. Accordion and
Collapsible Trigger request `focusableWhenDisabled: true`: their authored disability
sets aria-disabled while leaving the native button focusable. An actual disabled
HTML FieldSet still disables those native buttons. Toggle and the default Dialog
action render ordinary native buttons and inherit FieldSet disability in addition
to their authored flags. Collapsible's explicit disabled=false overrides its Root,
but cannot override disabled HTML ancestry.

The root cause was missing per-button native scope resolution. The old generic
FieldSet hit gate could suppress a click, masking the fact that the button's own
interaction handle, focus capability and disabled styling were still enabled.
This is a root-cause fix at each actual native button, using the shared scoped
FieldSet reader. First legends escape their own FieldSet but still inherit an
outer disabled FieldSet. Application-owned Root, Item and disabled sources are
never overwritten. Independent Root controllers retain their own source semantics.

For the disclosures, authored aria-disabled continues to control semantic disability
and the source pointer guard. Only inherited FieldSet disability changes the native
interaction handle. In particular, inherited disability alone must not apply
Accordion's aria-disabled opacity; the Collapsible wrapper has no disabled opacity.
For Toggle, the resolved native flag also drives the source :disabled recipe.
The default unstyled DialogButton now resolves its actual native scope just as a
Dialog action rendered through the shared Button already did. Scope ownership is
validated before new Toggle/DialogButton bindings replace live ones.

## Accepted Toggle callbacks

A separate source mismatch was found while tracing the native button path. Base
checks availability before dispatch, then commits an accepted change even when an
onPressedChange or onValueChange callback synchronously disables Item or Root.
The previous native adapter rechecked availability after callbacks and incorrectly
canceled these accepted proposals. Toggle and ToggleGroup now separate initial
availability from post-callback lifetime/generation checks. Cancellation, errors,
retirement, owner replacement and newer explicit controlled publications retain
their existing precedence. No unavailable button begins a new proposal.

The browser probes use React flushSync to make callback disability observable
before the Base handler returns. Standalone Toggle and all four Item/Group callback
and Item/Root disability combinations still commit the accepted pressed state.
Native unit regressions cover these cases plus the existing cancellation and
lifetime cases. The older tests that expected disabling to cancel were corrected
to the independently observed official behavior.

## Evidence and limits

`reference/capture-pressable-fieldset.mjs` uses the hash-verified pinned official
wrappers and Base implementation. It captures Nova/Vega, light/dark, inherited and
explicitly enabled Collapsible Trigger: eight scenes, 72 property states and 576
button readings. The matrix covers own, inner, outer and both disabled FieldSets,
re-enabling, the first-legend exception, native versus ARIA disability and focus.
It also records 40 accepted-callback probe outcomes and eight real browser
pointer-focus/Tab sequences for authored ARIA-disabled disclosures.

`tests/pressable_fieldset.rs` compares real native interaction handles independently
of ancestor gates, then checks the prepared semantic focus/disabled flags. The
native example and capture/compare tools repeat all 72 property states in actual
windows, and use actual pointer focus and Tab input for each source sequence.
The native capture reads its fixture explicitly after presented idle: an authored
inner change under an already-disabled outer FieldSet need not repaint production
content. It must not report a stale authored flag simply because paint stayed equal.

The final actual-window report is [native-pressables-fieldset.json](screenshots/native-pressables-fieldset.json).
This is scoped availability/interaction evidence, not complete raster or component
parity. Non-native render props, remaining actual portal boundaries, the old generic
FieldSet/Field/FieldLabel gates and full Trigger/Toggle compositing/visual acceptance
remain separate work. No component status is promoted by this checkpoint. The
Motion driver and published dependency pins remain unchanged.

The final capture passes all eight actual windows / 72 states / 576 button readings
and eight native pointer-focus/Tab sequences with zero recorded scope differences.
The source oracle SHA-256 is `ed45497bcb37b04ae555930cb1bf8c3d210426df9fc9f060e63ef53c703a822e`;
the final native binary is `9ac0e652383f1c31decb3710e1f53bf0d834700750ad7c844e7441a9c138d63a`.
Settled light/dark frames are retained beside the report. All 767 workspace Release
tests pass (three existing ignores across 75 suites), with formatting and strict
workspace/all-target Release Clippy. The existing Nova/Vega Toggle and ToggleGroup
real-window pointer/keyboard scenarios also pass unchanged; see the
[ordinary toggle regression record](screenshots/pressable-fieldset-toggle-regression.json).

The subsequent [portal/FieldSet checkpoint](portal-fieldset.md) covers default
Dialog, Popover, HoverCard and Tooltip physical boundaries and removes the old
whole-FieldSet content gate. Field/Label pointer-only rules remain separate work.
