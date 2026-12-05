# Native form host

The native form host is shared by Input, Textarea, NativeSelect, Select, Slider, RadioGroup,
Checkbox and Switch. It closes the former
control-only gap: callers no longer have to independently collect values, find invalid controls,
reset text inputs or special-case Enter in each form. It uses gfx_ui primitives; no browser or
old component library participates in the implementation.

Password Input uses the same form adapter and always submits its real accepted value, not
its display/accessibility mask. External reset clears unfinished preedit and old undo history
even when the new value is identical. See [password Input](password-input.md).

## Interface and invariants

Build a Form and explicitly associate controls using its weak FormContext. The layout location
and the form owner are independent, as with an explicit HTML form association. Binding metadata
owns the successful entry name; an unnamed field can still fail validation. The same physical
native control has one live form owner. RadioGroup's separate typed submission packet remains a
standalone control readout, not an implicit second Form association.

    let owner = form.context();
    owner.bind(ctx, input.as_ref(), FieldProps { name: Some("note") })?;
    owner.bind(ctx, select.as_ref(), FieldProps { name: Some("fruit") })?;
    owner.bind(ctx, radio_group.as_ref(), FieldProps { name: Some("account") })?;

FormContext::data returns successful entries in actual native document order, retaining duplicate
names and their order. Binding order does not determine submission order. Disabled fields are
excluded; read-only text, Select and Radio fields are submitted but do not fail required
validation. Checkbox/Switch read-only roots retain their native required constraints, as their
source hidden inputs do not acquire the radio input's readOnly property. The radio adapter
emits an entry only when a
registered item is actually checked, and omits a disabled checked item. Root disabling suppresses
its constraints. Custom controls implement FormControl or provide a Control reader with
bind_control; they can return a ValidationError without a focus target.

FormContext::submit checks constraints and focuses the first invalid control, using the Select
Trigger or the first applicable radio. It suppresses the submit handler even if that invalid field
has no focus target. no_validate bypasses submission validation; check_validity still reports the
actual constraints. FormEvents::on_submit receives an ordered FormData and a cancellable FormEvent.
This native API reports acceptance; application navigation/network actions are host-owned.

Button and ButtonContent expose native form behavior through `ButtonFormProps`.
`ButtonType::Button` is the default. Choose `Submit` or `Reset` to install a form
default action on the native root. It uses the closest source Form unless an explicit `owner`
is supplied. `FormProps::default_submitter` still supports an application-managed activator.

Implicit Enter selects the first associated native submitter in source order, including a
hidden submitter. A disabled first candidate suppresses submission. The default action follows activation callbacks and a
callback can cancel it with `event.prevent_default()`. A submitter's nonempty name and value
appear at its own position in the submitted data. `FormEvent::submitter()` identifies the initiating
widget, and `no_validate` lets that submitter bypass constraints. Reset uses the existing
cancelable Form reset path. [Base UI Button](https://base-ui.com/react/components/button#usage-guidelines)
[HTML implicit submission](https://html.spec.whatwg.org/multipage/form-control-infrastructure.html#implicit-submission)

Without a default button, more than one blocking text input suppresses implicit submission.
Select's shared text input counts, including multiple mode. A standalone Input retains its
on_submit behavior. Explicit FormContext::submit submits without a supplied submitter and can
run when the form's default button is disabled.

FormContext::reset dispatches the reset handler before changing controls. Cancellation preserves
all values. Input/textarea restore their current TextFieldState::default_value, with ordinary
single-line/multiline sanitization; this includes disabled/read-only text controls. The binding
follows the latest retained Editor after Input reconfiguration, so it does not reset an obsolete
model. App-controlled Select and RadioGroup values are not speculatively replaced by a saved
initial value. The browser evidence below proves reset only for those controlled selections;
other ownership/reset modes remain a separate fidelity gate.

The erased Control callbacks and their cleanup leases live in the library, not in each caller.
The form stores only weak ordering caches and the context is weak. Candidate cleanup must be
successfully authorized before replacing a committed binding. Form configuration separately calls
BuildContext::validate_owner before replacing callbacks: the regression first failed when a rejected
factory reconfigured a committed Form and destroyed its old handlers. gfx_ui now exposes its existing
candidate-owner check to external retained models without requiring dummy resource registration.
A rejected dynamic candidate cannot steal an existing control, replace committed handlers or leave
its new reader registered. Rebinding releases the old reader immediately; stale cleanup cannot remove the new lease. Form retirement releases all readers,
resetters and handlers even when a widget/context is retained. Reads against a retired or foreign
window fail explicitly. Text configuration rejects a foreign window before changing bindings or
retiring the retained Editor; the regression first failed because foreign configuration could
replace the editor behind an otherwise valid form binding. This fixes ownership at the shared
Input/Textarea root rather than filtering stale values later. Topology and binding revisions
invalidate document ordering; no traversal or collection is added to the per-frame update path.
Concrete FormControl adapters stay with their Input/Textarea wrapper. Shared text support depends on Form but never imports the two wrappers:
a regression first failed when installing Input unnecessarily copied Textarea. The dependency
direction is now acyclic and the source installer verifies this boundary.

User serializers run without internal borrows. Select restarts on value/configuration/constraint
changes. RadioGroup rereads checkedness and flags after its serializer, restarting on value or
configuration replacement. The regression which first failed proves the root cause: computing
entries before a serializer disabled its group returned stale successful data. The final reader
uses current participation and therefore omits that entry.

## Evidence

reference/forms.tsx composes untouched pinned generated Input/Button/Select/RadioGroup wrappers
inside an ordinary HTML form. It has controlled Select and RadioGroup values and an uncontrolled
required Input. reference/capture-forms.mjs captures five independently verified variants in
Nova/Vega: normal, cancelled reset, noValidate, disabled default submit button and no default
submit button. The capture asserts the actual form/button properties, preventing a missing query
parameter from silently testing the normal variant under several names.

The native forms example independently composes the actual components and Form host. Its driver
edits the real Input, sends actual platform Enter events and executes requestSubmit/reset-equivalent
commands. It compares 10 complete sequences / 90 states, including entry order, required validity,
actual focus, checked radios, controlled values and submit/reset events. All 540 control rectangles
also match their source positions and dimensions within 0.01 logical px. Both initial and valid
screenshots are reviewed for Nova/Vega; their native canvases must be fully opaque.

    node reference/capture-forms.mjs
    cargo build --release --features dx12 --example forms
    # Run forms with SHADCN_CAPTURE=1, SHADCN_STYLE=nova|vega and
    # SHADCN_FORM=basic|cancel-reset|no-validate|disabled-default|no-default.
    python tools/check_form_captures.py

The permanent report is [native mixed forms](screenshots/native-forms.json). Screenshot pairs:
[native Nova](screenshots/native-forms-nova-basic-7.png),
[browser Nova](screenshots/browser-forms-nova-basic-7.png),
[native Vega](screenshots/native-forms-vega-basic-7.png),
[browser Vega](screenshots/browser-forms-vega-basic-7.png).
The source-installer consumer also constructs, binds and reads an actual copied Form/Input pair
in its independent Cargo workspace without depending on gfx_ui_shadcn.
Release public-interface tests cover ordering/repeated names, changing form owners, reconfigured
text models, nameless required fields, disabled/read-only behavior, window isolation, candidate
rollback, immediate callback release, retirement and radio serializer reentrancy.

The final checkpoint passes 539 workspace Release checks (including the independent copied-source
consumer), formatting and strict all-target Clippy. gfx_ui's new owner-validation entry point passes
1323 Release checks, formatting and strict all-target Clippy. The final pinned native binary repeats
all 10 mixed-form sequences and the pre-existing standalone Input/Textarea editing/IME/undo acceptance.
This evidence is specific to the behavior above and does not promote any entire component to verified.

## Remaining required gates

This is an explicit native host, not complete HTML/browser form emulation. Automatic nearest-form
and default-submit-button discovery, named submitter values/formNoValidate overrides, named Form
landmark accessibility, full Field/Fieldset validation/message/reset integration, controlled text
reset modes, unconstrained selection reset modes, portals/nested owners, files/type-specific
constraints, browser autofill and screen-reader verification remain required where the pinned
components expose those capabilities. Textarea shares the adapter but does not yet have the same
mixed-control native/browser reset matrix as Input. Single-field implicit submission and dynamic
submitter mutation also need additional real-window source comparisons. The Select installation
and whole-port verified gates remain unchanged; the App has not migrated.


## Slider adapter checkpoint

Slider now implements `FormControl`. The host collects one sanitized range entry per physical
thumb; the scalar/default two-thumb template has two repeated entries. Disabled or unnamed controls are omitted,
while nameless enabled inputs still participate in their applicable constraints. Range constraint
errors are typed as RangeUnderflow, RangeOverflow and StepMismatch, and validation focus targets
the first invalid thumb when its native part exists. A rejected factory cannot reconfigure a
committed Slider before the form reader observes it. Slider keeps no initial-value resetter and
is not an implicit-submission blocker. The independent input sanitization and 34 initial native
form scenes are covered. The independent actual-window Slider sequence now matches all 34 scenes /
374 states, including enabled reset, current values, disabled participation, names, form owners,
step changes and callbacks. Invalid-control submission focus and full Field integration remain
separate gates. See [Slider form projection](slider.md#native-form-projection-in-progress) for the exact scope.


## Native FieldSet control participation — 2026-11-04

Disabled ancestry is native input state, not an authored `disabled` property and not
an instruction to disable every arbitrary descendant. `Input`, `Textarea` and
`Button` now read the existing window-local fieldset scope themselves. A private
owned binding combines the caller's own flag with inherited availability; it never
rewrites the caller's state. For the shared text editor the effective state drives
successful entries, required validation, editing/focus capabilities and disabled
paint. Button uses that same state for activation, focus, its disabled paint and
InputGroup metadata. Source replacement and owner retirement cancel the bindings.

This fixes the root cause demonstrated by failed-first regressions. A disabled
FieldSet previously only gated its content's hit/focus subtree: Input/Textarea
still submitted body entries and validated missing values, while Button's own
interaction/paint model stayed enabled. Deriving native availability inside each
control fixes both immediate FormData/validity reads and the actual control model;
no frame-delayed form filter or caller-state mutation is used.

`reference/field-native.tsx` and `capture-field-native.mjs` compose the untouched
pinned official Input, Textarea, Button and nested FieldSets. The independent
browser capture has eight scenes (Nova/Vega, light/dark, filled/required-empty) and
72 states covering own/inherited disabling, re-enabling, nested disabled ancestry
and the first-legend exception. Trusted pointer clicks also record native button
versus arbitrary span behavior. `tests/fieldset_native.rs` verifies the fixture's
source hashes and compares the native controls' availability, FormData and validity
through every state; an extra regression reads immediately before another frame.
The fixture's button click log and opacity are browser evidence, not yet a complete
72-state actual-window native interaction/pixel comparison.

The subsequent native-control and portal checkpoints removed FieldSet's generic
subtree gate. Field now also publishes styling metadata without disabling its root;
see [Field metadata](field-metadata.md) for the independent source/native matrix.
NativeSelect's scope and complete-inline-opacity evidence are in native-select.md.
Label/FieldLabel pointer-only behavior and the complete native Field acceptance
matrix remain open. These checkpoints do not promote a component to verified.


This checkpoint passes 736 workspace Release tests (3 existing ignores across 69
suites), formatting and strict workspace/all-target Release Clippy. The final
source-fixture isolation cleanup was retested with all three new semantic tests
and strict all-target Clippy. A newly built native mixed-form executable also
repeats all ten existing real-window sequences: 90 states and 540 control
rectangles match the browser for entry order, validation, focus, checked radios
and submit/reset events. The [fresh native regression report](screenshots/fieldset-native-mixed-forms.json)
records executable/source/output hashes; this protects ordinary form behavior
and does not stand in for the new fieldset physical interaction gate above.


## Checkable hidden-input adapter — 2026-11-04

Checkbox and Switch now implement FormControl through their shared retained native
input model. The reader includes checked entries and optional unchecked hidden
entries in source DOM order, bars disabled native inputs from validation and
successful data, and keeps required read-only checkbox constraints active. Native
form reset changes hidden checkedness without fabricating a root checked change;
this may temporarily produce both unchecked and checked entries, matching the
independent pinned browser. Existing bound readers follow model reconfiguration;
foreign candidates and retired owners fail without stealing live bindings.
See [Checkable root/input semantics](checkable.md) for the source matrix, transaction
root cause, lifecycle invariants and remaining physical Field/visual gates.


## Radio input scope and native constraints — 2026-11-04

RadioGroup now determines successful entries and validation from each item's own
native FieldSet ancestry. An input in a first legend escapes its own FieldSet and
still inherits outer disabling. A default span's Base disabled state remains
separate; explicit native buttons also lose their native interaction capability.
The application-owned group/item flags are never overwritten by inherited flags.

The independent source matrix corrects two earlier form assumptions: native
readOnly radio inputs are barred from validation, and radios without a nonempty
name do not form a required native group. An accepted callback that disables or
makes the group read-only still commits its choice; cancellation and owner
retirement/replacement continue to win. Retained item contexts reject dropped
widgets immediately, and foreign standalone reconfiguration is rejected before
copied sources or events change. See [Radio Group input scope](radio-group.md)
for root-cause regressions, the real-window matrix and remaining gates.


## Select Root input scope — 2026-11-04

Select's successful entries and shared-input constraints now use the Root input's
own FieldSet scope. Trigger availability is resolved separately at the Trigger;
portaled content severs native FieldSet ancestry while keeping logical contexts.
The reader retries if a serializer changes native input scope without changing
value/configuration. Inherited flags do not replace the application's Root
properties. See [Select physical scopes](select-fieldset.md) for the independent
source/native matrix and remaining native-pressable/whole-subtree gates.

## Native disclosure, Toggle and Dialog button scopes — 2026-11-04

Default Accordion/Collapsible Trigger, Toggle and DialogButton now resolve native
FieldSet ancestry at the actual button. Focusable authored ARIA disability stays
separate from inherited native disability. Toggle/ToggleGroup also commit accepted
callbacks that synchronously disable Item or Root; lifetime/cancellation checks
remain separate. See [native pressable scopes](native-pressables-fieldset.md) for
the independent oracle, regressions, actual-window matrix and remaining gates.

## Default portal physical ancestry and FieldSet content — 2026-11-04

Dialog, Popover, HoverCard and Tooltip now reset inherited native FieldSet scope
at their actual window-level surfaces while retaining logical direction. Nested
FieldSets inside popup content still apply normally. FieldSet no longer disables
its entire generic content: native adapters govern native input participation,
while ordinary span/div controls keep source focus and pointer behavior. See
[portal and FieldSet scopes](portal-fieldset.md) for the root causes, independent
source/native matrix, Dialog carrier hit correction and remaining Field/Label gates.


## Field styling metadata — 2026-11-04

Field no longer uses its data-disabled flag to disable the entire root. Independent
controls and nested Fields retain their own availability; explicit context-bound
controls still consume the authored metadata. The four-theme source/native matrix
covers 36 states, 108 real pointer attempts and four actual Tab/Enter sequences,
with zero differences. See [Field metadata](field-metadata.md) for root cause,
source hashes, regressions, evidence and the separate Label fidelity gates.


## FieldLabel native availability and wrapped focus — 2026-11-04

The named Field metadata selector no longer disables FieldLabel's generic root.
Independent controls keep pointer, Tab and activation behavior, and native flags
and actual FieldSet ancestry still govern disabled controls. Wrapped labels also
retain the source's focus border/ring around an enabled descendant when Field
metadata is disabled. The 12-scene official/native matrix, failed-first regressions,
108 states, 216 pointer attempts and eight focus-paint samples are documented in
[FieldLabel metadata and focus](field-label.md). Generic Label pointer-events-none
and complete component fidelity remain open.


## Label pointer-only disability — 2026-11-04

Generic Label disabled-group styling now uses the published Core PointerEvents
policy instead of disabling native descendants. Keyboard/native activation stays
available; explicit Auto children and actual portals remain pointer targets.
The four-theme source/native matrix covers 36 states, 144 actual pointer attempts,
four Tab/Enter sequences and eight physical opacity samples. The original wrong
keyboard assertion was corrected and failed before the implementation fix. See
[Label pointer targeting](label-pointer.md) for root cause, source hashes, native
evidence and the remaining full-component fidelity gates.


Label/Button cursors are element declarations, not parent mouse-move overrides.
Peer disability changes the Label declaration while an enabled nested Button keeps
its own arrow. Peer changes request a frame independently of opacity, and rejected
Button configuration leaves an authored cursor intact. The extended browser/native
[Label cursor matrix](label-pointer.md#cursor-declarations-and-stationary-updates)
includes stationary changes and disabled Auto cursor geometry without reactivation.
