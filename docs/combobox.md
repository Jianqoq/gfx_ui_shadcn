# Combobox native checkpoint

The full pinned component has 16 public exports, all now with native counterparts:
Combobox, Input, Content, List, Item, Group, Label, Empty, Separator, Value, the Collection
fragment controller, Chips, Chip, bare ChipsInput and the anchor-ref hook (`use_combobox_anchor`
in Rust), plus the standalone Trigger. Value supports function rendering into an existing host.
Windows desktop evidence and additional parity work are recorded below.

## Native ownership and editing

The logical Root owns one retained popup factory. Input uses the native Input Group and
shared Input editor. Popup option navigation retains actual keyboard focus on the editor; an active-descendant
reference identifies the highlighted option. Multiselect chip navigation deliberately moves
native focus among the rendered chips and back to that same editor. The input uses EditableComboBox so text/IME shortcut classification stays active. Options use preserving-focus activation: pointer selection and assistive focus retain the input owner, while assistive virtual focus does not select a value. Filtered-out retained rows are excluded from native semantics.
Disabled options remain keyboard-navigable but reject selection and pointer hover.
Home/End retain caret semantics. IME composition does not select options. Enter with an
active option is consumed; Enter without one closes the popup and leaves submission to
the surrounding form policy. See the form ownership and validation sections below.

A query edit is a cancelable proposal, not an external buffer replacement. The editor
publishes its own accepted transaction, then the Root updates filtering/open policy.
A failed-first regression found that publishing from the proposal callback erased native
undo/redo history. The editor now retains that history. Controlled input publications and
reentrant application updates keep their ownership; callbacks run without selection borrows.
External single-selection publications synchronize the input without opening the popup. Highlight callback indices refer to the visible filtered collection, not retained hidden rows. Part ownership is validated before clearing bindings: numeric element IDs can coincide across windows, and a rejected foreign rebind must leave the original disabled/editor state reactive. These root-cause fixes have failed-first regressions.

The clear button is mounted visually only when it has a selection. The source's
`group-has` trigger rule depends on that presence, not simply on the showClear option.
A real-window comparison and failing native geometry test caught a 24px width error here.
Base's anchor sizing additionally rounds each physical edge at the current monitor scale;
rounding just the width or keeping the raw 250.8px value differed from its 251px CSS variable.
This is the source sizing algorithm, not a Taffy compensation.

Mutating the provided reactive state does not recreate Input or popup content. When binding
a different state object, configure the Root and the corresponding Input with that object.
Popup content is retained during an interrupted exit. A completed exit releases the ordinary popup tree. Opening intent survives a list registering before its queued item factories; a failed native comparison and regression caught initial selected highlight being consumed before any row existed. The intent settles once when rows arrive and does not overwrite subsequent navigation. Highlight, open and invalid-paint changes do not rerun the item filter. Derived filtering is keyed by the actual configuration, query, selection, catalog, membership, topology and limit revisions. A failing callback-count regression exposed redundant filtering during Arrow navigation; the derived inputs are now separate from visual invalidation. No gfx_components code is used.

## Differential evidence

`reference/capture-combobox.mjs` runs the actual pinned shadcn/Base UI modules in Chrome,
recording 12 scenes (Nova/Vega, light/dark, single/selected/multiple), 17 states per scene,
and nine locale filter matrices. Source hashes include the real anchor-positioning and
filter implementations. Source snapshots are evidence, not native implementations.

The native `examples/combobox.rs` acceptance drives mouse clicks, native editor SetValue,
Arrow keys, Enter, Escape, clear, outside focus and disabled/read-only changes. Its static
captures opt into reduced motion: an ordinary focused input deliberately has a repeating
caret animation and therefore cannot satisfy a whole-window animation-idle barrier.
Normal-motion layout convergence is covered separately by the native frame test.

Run the currently supported single/selected matrix:

```shell
cargo build --release --locked --features dx12 --example combobox
python tools/capture_combobox.py --exe /absolute/path/to/combobox.exe
```

The comparator checks real semantic focus/active-descendant relationships, pointer focus ownership, callback order,
selection/query/open state, visible options and native part boxes. It reports uncovered
multiple-chip scenes and always leaves full-component parity false. It does not equate a
model-only test or a final screenshot with complete interaction/animation fidelity.

The current scoped comparison passes 8 native scenes, 136 states and 320 measured boxes
with zero geometry error. Focus owners, exposed active rows, visible option membership,
callback order and value/query/open state match those source records. The final screenshots
were reviewed visually; this is not a full per-pixel raster comparison.

[Scoped comparison](combobox-comparison.json)

![Native filtered Combobox](screenshots/native-combobox-nova-light-selected-filtered.png)

![Official browser final state](screenshots/browser-combobox-nova-light-selected.png)

## Authored option roots

`ComboboxItemWithRoot<R, T>` uses a caller-owned widget as the actual option.
`ComboboxItemContent<T>` provides the same retained content with a Rect root.
Both use the stock option recipe and the existing registered collection.
`configure_rendered` exposes the option's live disabled, selected and highlighted
state for bound styles and lets the caller supply native children. The option
publishes source data on its own root. Caller attributes can override these
values without changing selection or accessibility state.

Reconfiguring an option used to erase every event handler on its root. The option
now replaces only its own handlers. Base UI invokes the active option's click
handler on Enter. The native editor forwards Enter to that same logical option
through the renderer's keyboard activation route. The authored handler sees
pointer or keyboard activation first and can decline selection. The editor
keeps focus. A forwarded confirmation is retired if the option, highlight,
availability, open session, query or selection changes before dispatch.
The authored paint surface must share the root's native identity. A mismatched
surface rolls back construction.

Run `node reference/capture-combobox-item.mjs` to capture the pinned browser
comparison. The DX12 `combobox_item` example uses `SHADCN_CAPTURE=1` to replay
highlight, a vetoed activation and a succeeding selection in both styles and
palettes. Run the pointer route by default and the keyboard route with
`SHADCN_COMBOBOX_ITEM_METHOD=keyboard`. Both replays check the activation's
source, the option's retained identity and role, marker geometry, render state,
callback count and editor focus.

## Search data

Base's default filter uses `Intl.Collator` search/primary sensitivity with punctuation
ignored, comparing fixed UTF-16 windows. Lowercasing or accent stripping cannot reproduce
that contract. The native filter uses official ICU4X 2.4.0 search data, without a browser
runtime, a dependency fork or a private rasterizer.

The compiled-data default does not contain the full search tables, so the checked-in
`assets/combobox-collation.postcard` is generated by official icu4x-datagen 2.4.0:
CLDR 49.0.0, ICU export release-79.1rc, Unicode 18.0.0, all locales, search-all collations.
The nine marker names and exact flags are in `tools/generate_combobox_collation.py`.
Reproduction writes a new file and verifies SHA-256 rather than overwriting the asset.
The verified output is 1,191,894 bytes, SHA-256
`742166194cf3e9c127549faba20125491764c1ad717a9cc42fbf7f516bfba049`.
The Unicode license is retained in `assets/unicode-license.txt` and copied by the source installer. A failed-first installer regression caught a font/text-only bundling filter dropping the binary tables. Asset bundling now preserves files independently of extension; installation still copies only referenced component data plus required license notices.

A fixed UTF-16 window can cut a surrogate pair. ICU4X normally substitutes U+FFFD for that
unpaired unit, while Intl preserves a distinct collation weight. Because both Rust input
strings are valid Unicode, only the sliced boundaries can be broken. The native comparison
rejects broken boundaries before collation, fixing the recorded emoji/replacement-character
false match without special cases for any locale, word or fixture label.

## Native fragments and references

Collection inserts rows directly into an existing DynChildren host, without an extra layout
box. It owns the leading dynamic range and preserves unrelated dynamic suffix children and
ordinary authored children. Candidate factories follow the renderer's candidate-only setup
contract. Bind CollectionItem.value and CollectionItem.index in the row renderer; reordering
preserves the native widget, while updated payloads remain current. ComboboxItem's
configure_collection_item provides those value/label bindings for normal options.
ComboboxValue::render applies the same native fragment lifecycle to selected values, not query text.

Structural commits publish retained values only after success. A rejected candidate leaves old
rows and values untouched and does not retry endlessly for an unchanged source. Dropping an owner
while candidates are queued cleans up the eventual result. Failed-first regressions found that
clearing the commit gate before publishing values let newer row data be overwritten by the
remaining old publication. The gate now covers both steps. Native scene identity is checked
before attaching a foreign host or invoking application serializers; numeric node IDs are not
proof of window ownership.

The native ref holds a weak geometry reader. Binding is published on an owner-scoped real frame
after structural commit, so a rejected candidate cannot steal an existing reference. Request
sequence is compared with successfully committed bindings, not abandoned newer requests.
Repeated binding to the same live owner reuses its request. Explicit virtual rectangles remain
reactive; a successful element attachment retires the previous virtual observer. Pure data
snapshots never run layout or text shaping. Foreign readers and invalid virtual bounds fail.

An explicit anchor controls Source's data-chips width rule, even when no chips are present.
A native failed-first regression recorded 428px instead of the correct 400px. The popup now uses
the explicit anchor width, while default editable-input positioning retains its 28px addition.
Unpositioned content stays transparent, following the pinned useAnchorPositioning implementation.

Actual Nova/Vega light/dark explicit-reference acceptance covers 16 states and 96 boxes:
open, resize, fractional transform and reset. It also requires painted native option text.
The anchor comparison also checks popup/background and highlighted-option colors against actual
browser-resolved RGBA values, plus native painted label ink. This evidence does not verify all
motion, hidden-anchor or reference-replacement cases.

## Release verification

The current checkpoint passes 844 Release tests across 80 suites (three existing ignores),
including independent installation of copied component source and execution of that consumer.
Its 412 library tests include the failed-first highlight and native editor-reference regressions.
Formatting and strict all-target Release Clippy pass. Windows verification uses an explicit
DXC path for the independently compiled consumer, as described in the repository README.

The actual native matrices cover 24 windows: eight single/selected, eight styled/bare anchors
and eight Chips/Chip scenes, totaling 280 states and 1,104 measured boxes. Maximum anchor
geometry error is 0.00313px, chip geometry error is 0.015625px and the ordinary matrix is exact. Executable SHA-256 values identify the exact native
programs used for those captures. These checks remain scoped rather than full component parity.

A failed browser regression found that styling only the page container left Base UI Portal
content outside the inherited theme. Both reference fixtures install the exact source theme
at document level and assert resolved popup foreground/background values. This repairs the
comparison environment; it is not a native rendering workaround. Default pinned compiled
reference styles resolve to an opaque popover with no backdrop filter. Source and browser
frame hashes accompany the corrected dark-mode evidence.

## Windows desktop acceptance

The current DX12 build on renderer `7a05e7fa86c0eacf054d11e74240ac7edfcfe6f6`
matches 136 single and selected states with exact geometry across 320 boxes.
The eight chip scenes cover both directions and themes. Their 112 states
match, with a maximum geometry delta of 0.015625 px across 592 boxes.
The new Chrome captures reproduced the existing pinned state data. The
current native grid replay passes in four theme profiles, and the popup
focus replay matches 15 portal-editor and 14 external-editor policies.

The [Windows UI Automation receipt](combobox-uia.json) covers 28 steps in
Nova and Vega, light and dark. It checks the editor's ValuePattern,
the platform's virtual focus on an enabled option, disabled-option
rejection, removal of a filtered option from the accessibility tree,
explicit SelectionItem selection, and Win32 single-contact selection.
An explicit selection or tap closes the popup and preserves the editor
as the real input owner. Chromium's touch replay reaches the same
Blueberry value, closed popup and editor focus in each profile.

The keyboard checkpoint delivers a committed Win32 character to the
owned fixture window. With the test machine's Chinese input method active,
a simulated key can update the preedit display without publishing a new
filter. A committed character reaches the retained editor and filters
the list immediately. [Shared editor composition](../src/text_field/model.rs)

```powershell
cargo build --release --locked --features dx12 --example combobox
pwsh -NoProfile -File tools/capture_combobox_uia.ps1 -Executable target/release/examples/combobox.exe
```

### Additional fidelity work

The desktop evidence covers the default filter and typed native component
parts, including keyboard and pointer editing, chip navigation, grid mode,
accessibility and popup lifecycle. Additional multi-chip form and render
combinations, arbitrary DOM render composition, automatic platform autofill
delivery, platform-specific IME and touch composition, broader fractional-DPI,
overflow and raster matrices, and configurable collator options remain
separate from this receipt.

## Bare ChipsInput and shared editor policy

ChipsInput aliases the same native Input root without an extra layout node. The composite owns
its external chrome, so the editor has no border, padding or focus ring. The pinned default
is 14px text with 20px line height, a 64px minimum width and flex: 1 with a percentage basis.
Regular Input retains its responsive 16px/14px rule and original control skin. Both wrappers
use one Combobox editing-policy adapter, retaining native text selection, IME and undo history.

Default input focus/positioning references now have the editor's actual native lifetime.
Failed-first regressions found that a removed editor remained the Root's focus target and
that the new bare editor had no default anchor. Shared registration cleanup removes only the
current matching reference, protecting a newer editor from older cleanup. Both wrappers
publish geometry only while they are the current editor. This is a root-cause lifetime fix.

Source ChipRemove clears the option highlight only when it names the removed value. Keyboard
chip deletion deliberately clears it unconditionally. A failed-first regression caught the
old shared deletion path clearing a different option's highlight; deletion now preserves that
Source distinction, including read-only, cancelled-proposal and out-of-range cases.

The explicit-anchor matrix now includes both styled Input and bare ChipsInput: eight real
Nova/Vega light/dark native windows, 32 states and 192 boxes, maximum geometry error 0.00313px.
The original single/selected interaction matrix still matches 136 states and 320 boxes exactly.
These 168 states and 512 boxes are scoped evidence, not full multiple-chip or motion parity.

![Native bare input](screenshots/native-combobox-anchor-vega-dark-bare-reset.png)

![Official bare input](screenshots/browser-combobox-anchor-vega-dark-bare.png)

## Native multi-chip ownership, input and layout

`ComboboxChips` aliases its real wrapping native container. `ComboboxChip<T, W>` accepts
ordinary native content; the default Text content has `configure_collection_item` for
retained `ComboboxValue::render` fragments. Chips expose their removal button for authored
attributes. Its source button is conditionally present when showRemove is true, including
when an ancestor is hidden by CSS. Changing showRemove reuses the native owner and updates
structural selectors through the shared presence index. See the
[Bubble reaction composition](bubble.md#real-buttons-in-the-reaction-row) regression.
An Input must be an unrelated dynamic suffix when sharing the fragment's host:
static authored children precede the dynamic range, while Value owns the leading dynamic rows.
No extra Value/Collection/Chips wrapper is introduced to force fixture geometry.

Each Chips container owns its rendered chip order. Inputs resolve their actual nearest Chips,
so an Input elsewhere in the same Root does not accidentally delete selected values. Root
selection and popup option highlight remain separate. Actual `data-slot=combobox-chip`
descendants drive padding, independently of selected value count and keyboard registration.

A delete focus intent waits for the selected-value fragment's actual native commit, then
addresses the retained row at its new rendered index. No guessed frame delay is used. A newer
focus owner cancels an old intent; callback retirement/reconfiguration of Root or Chips cannot
schedule focus from a superseded transaction. Component and editor references are weak and
node-owned. Retired fragment barriers are removed when a new projection is registered.

The source's Chips role is Toolbar only while multiple selection is nonempty. gfx_ui supplies
that real platform role separately from focusability and activation. Soft Root disabled/read-only
state does not apply a native `:disabled` opacity to div chips or their focusable removal buttons;
actual fieldset disability remains separate. Bare ChipsInput owns no disabled opacity utility.
The initial native capture exposed the styled editor incorrectly dimming bare input text. The
native raster regression requires its normal and disabled placeholder contrast to match.

Typing while a chip owns focus requests Input focus and feeds that event's committed text into
the actual native editor transaction. A failing real-window comparison exposed the first
character being lost while deferred focus still named the chip. Publishing query State directly
would erase undo history; the fix holds a weak reference to the current editor and uses its
normal insertion/proposal/history path. Undo and retirement have focused semantic tests. Named
keys, absent committed text and modified shortcuts do not invent text input.

`reference/capture-combobox-chips.mjs` and the native `combobox_chips` window cover eight real
Nova/Vega, light/dark and LTR/RTL scenes: 112 states and 592 geometry comparisons, maximum delta
0.015625 logical pixels. The 14 phases include chip navigation, Delete, Enter, empty Backspace,
first-character handoff, pointer removal, veto, read-only/disabled state and narrow wrapping.
Source value/query/open callbacks, native focus, roles and row flow agree. Browser CSS direction
stays LTR while DirectionProvider changes keyboard policy, matching the official hook.

This is reduced-motion evidence for those specific contracts. Broad raster/style overrides,
forms, arbitrary render content, native assistive actions and full motion are not verified.
The standalone Trigger checkpoint below adds that native export; neither this component nor the registry is complete.

![Native multi-chip narrow flow](screenshots/native-combobox-chips-nova-light-ltr-narrow-wrap.png)

![Official multi-chip narrow flow](screenshots/browser-combobox-chips-nova-light-ltr.png)

Deletion also holds the selected-value revision across custom equality and highlight callbacks.
Failed-first regressions show that an application publication inside either callback can
supersede a deletion without starting another Root command; command tokens alone were
insufficient. The old removal now yields to that newer selection at both callback boundaries.

The registry evidence regression resolves referenced native files and unambiguous function
names. It caught two stale renamed checkable-test references, now connected to the actual
unavailable-root/cancellation/error regression. A manifest label alone remains insufficient
to establish component parity.

## Source standalone Trigger acceptance

`reference/capture-combobox-trigger.mjs` records eight actual Source scenes and 184 states:
Nova/Vega, light/dark and an input outside or inside the popup. It covers programmatic trigger
focus, Arrow-key opening, filtering/selection, reopening/Escape, pointer opening, live anchor
resize, outside dismissal, local Trigger disability and Root read-only/disabled states.
Source assertions require real editor focus on keyboard opening, selection commit, dismissal
and availability behavior. Source/controller files and screenshots carry SHA-256 records.

Input placement changes Trigger accessibility: an external editable input keeps the Trigger
out of Tab order with a listbox popup, while popup-input composition uses a combobox Trigger
in Tab order with a dialog popup. The native counterpart implements these roles, actual controls
targets and focus policies; the scoped comparison below does not establish whole-component parity.


## Native standalone Trigger and ordered editing

`ComboboxTrigger<T, W>` owns an unstyled native button, arbitrary caller content and the pinned
16px disclosure vector. `configure_value` supplies the ordinary value/placeholder content;
`root_mut` and `body_mut` expose authored styling/composition. The Trigger does not add Button
recipes absent from Source. Its initial popup-input role changes when an actual external editor
registers. Default geometry resolves that real Trigger or editor; explicit anchors stay independent.
Keyboard opening waits for the real editor to commit. Escape/selection restore the popup Trigger;
outside/Tab dismissal preserve the newer outside focus. A native non-modal portal scope projects
Tab order after the Trigger without reparenting layout or imposing a focus trap. External editor
blur also recognizes its popup, Trigger and Chips peers. Scope policy updates and retirement are
separate from geometry preparation, and closed scopes never retain a restoration callback.

Failed-first native regressions and real-window comparisons found and repaired these root causes:

- Pure native assembly hosts obscured Source direct-child selectors. A weak data reading skips only
  explicitly marked assembly hosts; an authored provider, even with empty attributes, remains an
  element. Popup Input Groups receive Source margins, height and colors without affecting nested
  authored groups. Overriding `data-slot` also changes the selector.
- CSS-like hiding retained omitted trigger/clear buttons in structural selectors, including an
  incorrect negative addon margin. Existing render-null presence now distinguishes conditional
  absence from a mounted hidden part. The same rendered visibility controls the retained buttons'
  layout and scene participation. A zero-size layout box alone left the hidden disclosure
  eligible for Tab, so focus landed there before it could reach the outside button.
- The styled Source input explicitly renders `disabled=false` by default. It can still publish a
  query/clear under disabled Root, while Root rejects opening or choosing. Native
  `ComboboxInputProps::disabled` follows this override independently of Root; bare ChipsInput
  inherits primitive disability. A distinct retirement source disables either retained editor.
- Selection-label bypass ends when the user types a search; it is not a placement condition.
  The persistent search-session flag is a filter memoization input and resets on close completion.
  Custom filters receive the same effective query as the default filter. ECMAScript trimming,
  including BOM and excluding NEL, affects filtering without rewriting editor text.
- Trigger reconfiguration recursively removed caller-owned child handlers. It now retires only
  its own event root. Closed typeahead shares the pinned matcher with Select, includes supplied
  disabled labels as Source does, and resets on the accepted open-state transition. Escape
  dismisses through the Trigger while it still owns focus before the popup editor attaches.
  Once the popup scope is active, its normal dismissal route applies. An open and close in one
  frame still resets typeahead. Enter/Space/pointer activation keep their distinct timing.
- Layout-generated hover highlighted an option appearing under a stationary mouse. Native option
  highlighting now follows actual pointer movement. `TextKeyHandler` receives live BuildContext
  plus the immutable key snapshot so composite input policy settles current filtering before
  navigation. Navigation/Enter can wait for actual rows; a newer edit, close, reconfiguration,
  disable or retirement cannot execute obsolete confirmation. Pending confirmation holds query,
  selection and open-state revisions; external close/reopen or newer external publications supersede
  it even when no frame has run between updates.

The current Chromium 158 and DX12 comparison passes 184 states and 564 geometry checks
with zero geometry error across eight Nova/Vega light/dark windows with external and
popup inputs. It checks actual focus, controls, option state, callback order, availability,
pointer toggles, resize, Tab dismissal, and closed typeahead after a rapid Arrow Down
and Escape. The native disabled-clear replay waits until Enter has selected Blueberry
before disabling Root. This establishes the same selection precondition as the browser.
The [original comparison witness](combobox-trigger-comparison.json) retains the earlier
capture and the hashes of the screenshots below. The Trigger matrix runs with reduced
motion. Full form integration, arbitrary render composition, broader modal/inline
behavior, fractional DPI, raster/system colors and native platform assistive operations
remain outside this comparison.

![Native popup input](screenshots/native-combobox-trigger-nova-light-popup-keyboard-open.png)

![Official popup input](screenshots/browser-combobox-trigger-nova-light-popup-keyboard-open.png)

## Viewport constraints and the open side

The shared positioner resolves available width and height from the chosen side and
the fitted, unrounded rectangle. Combobox applies both dimensions to its popup and
publishes the available height to list descendants through source ancestry. The list
caps its own scroll viewport to the smaller of 252 px and the available height minus
36 px, clamped at zero. A standalone list has no inherited popup height. The actual scroll
viewport contributes its intrinsic height before sizing.
When collection rows mount in a separate widget update, the first cap and retained
side wait for the rows to participate in layout.

The default popup minimum tracks the device-rounded anchor width plus 28 px. An
explicit anchor uses its device-rounded width directly. The available width still
constrains an authored wider popup. This fixes the old fixed size caps, which let
an anchored popup or its scroll viewport extend outside the available space.

After the first settled open layout, its chosen side becomes the starting side for
later placement. Filtering a tall list down to one option keeps the popup on that
side when it fits. Closing resets the preference, so a later open can use the
original requested side. A height or width cap can require more layout passes. These
continue the same candidate history until the actual measured popup settles.

ComboboxContentProps accepts a live State<PositionOffsets> for calculated side and
alignment offsets. Those callbacks observe the actual fitted dimensions and the
candidate placement. See [calculated popup offsets](popover.md#calculated-position-offsets).

The official differential fixture in reference/check-combobox-space.mjs covers
Nova and Vega with a long open list, filtering to one option, and reopening with the
same query. It also covers a wider authored popup with an explicit horizontal anchor.

## Keyboard and selected-option scrolling

Virtual navigation moves the input's active descendant without moving native editor focus.
Previously this changed the highlighted item while leaving the scroll viewport at the old
offset. A non-pointer highlight now requests one reveal of the latest active native item.
Pointer highlighting cancels a pending reveal and leaves even partially clipped items in
place. Close, reconfiguration and retirement discard unconsumed requests.

The Scroll Area resolves the request after measuring its current viewport. Popups wait
until layout reflects the published height cap. Publishing it can happen one layout
pass before the viewport shrinks, so consuming the request then loses the first reveal.
The Scroll Area viewport stays out of the Tab order when its overflow state changes.
The row's position comes from unscrolled layout coordinates relative to its viewport,
so a previous scroll translation cannot affect the next calculation. The nearest edge follows the
pinned list's 4 px scroll padding, and the Scroll Area clamps the final offset. Neither the
list nor the option is rebuilt.

The browser fixture in reference/check-combobox-scroll.mjs records 22 Nova and Vega states.
It covers first-key opening, an offscreen preselected item, repeated and reverse navigation,
hovering a clipped option, and filtering a scrolled list. The native replay compares item
identity, active-descendant semantics, viewport height, row geometry and scroll offsets.

## Group labels

A Combobox Label names its nearest logical Combobox Group. A native layout wrapper
can sit between them without affecting the association. Nested groups own separate
labels. The Group keeps the existing explicit accessible-name option for callers
that provide one.

Callers previously supplied the accessible name independently of the visible label.
Group registration is now window-local. The label resolves ancestry
when the native structure changes and releases the prior group on removal or
reparenting. Weak handles avoid retaining a retired group or leaking an association
across windows.

The browser fixture in reference/check-combobox-groups.mjs records 10 Nova and Vega
states across label replacement, removal, cross-group movement and restoration. The
native replay checks real labelled-by targets, direct option ownership, group ancestry
and measured label height.

## Form ownership and explicit submission

Combobox implements the native FormControl contract. Binding the Root to a form
publishes its serialized selection and required constraint. Editable search text
remains separate from successful form entries. The hidden input model inherits its
physical FieldSet disability without changing the authored Root disabled state.
The default form reset keeps the current selection, matching the pinned source.

The opt-in submit_on_item_click flag applies to mouse activation and to Enter on a
highlighted option. The source explicitly requests form submission after the value
callback and updated selection are visible. The native route now uses the registered
form owner and the same validation and submit callback as ordinary form requests.
A value veto leaves the published selection available for that attempt. An invalid
form suppresses the submit callback and retains the available validation focus target.

The browser replay in reference/check-combobox-form.mjs records 40 states across
single, empty, multiple, controlled, keyboard, cancellation and manual submission
cases. Native regression tests compare form entries and FieldSet validity, plus the
value-change and submit callback order for real registered option parts.

## Implicit Enter submission

The retained Combobox editor is an unnamed text input. Register it for keyboard
submission and count it separately from the Root's hidden validation input.
Search text, reset and validation remain owned by the existing controls.

The editor resolves the nearest physical Form at submission time, stopping at
source Portal boundaries. Use `Combobox::bind_form` for the source's explicit
`form` association of both the Root and the editor. The ordinary `FormContext::bind`
continues to register the Root's selection. A retained, closed popup editor no
longer participates. A search editor in an open popup can still submit on Enter
as the popup closes, using the form association of the originating keyboard event.

The standard Form policy activates the existing default button or checks the
number of blocking text controls. Enter on a highlighted option selects it.
Enter during IME composition is consumed by the Combobox and never reaches the
ordinary submission path.

The official browser replay in reference/check-combobox-implicit.mjs records 32
states with external and portaled editors, explicit ownership, additional fields,
a disabled default button, and open popups with and without an active option.
Native regression tests check association, additional text controls, default
button routing, and live form rebinding.
The combobox_implicit window replay also drives the real editor and default button through all 32 states.

## Validation focus

The hidden required control redirects validation focus by editor placement. An
external editor receives focus directly. A closed popup uses its standalone
Trigger. An open popup prefers its own rendered disclosure button and uses the
standalone Trigger when that button was omitted. A transfer to either Trigger
keeps the popup open. The previous validation route sent focus straight back to
the search editor whenever it happened to be visible.

FormContext::report_validity requests this focus explicitly. check_validity reads
validity without a focus transfer, and invalid submit requests use the same target.
The official reference checks 33 focus, validity and submission states. The native
window replay checks focus, popup state and submission for the three portal cases.


## Host-supplied autofill

Combobox::Root in the pinned registry exposes single and multiple selection.
Base UI's internal non-selection mode belongs to its separate Autocomplete
component. The registry's Combobox does not expose that mode.

ComboboxContext::apply_autofill accepts a form value from a native host.
It matches single-select options using the current filtered collection and
the source's Unicode lowercase string comparison. A serialized value or
authored label can match before the list is mounted. A miss mounts the list
without opening it so it can match the registered visible text in source order.
The observer waits for committed native child factories before resolving the
latter match, and later editor edits or fill requests can supersede it.

A match uses the same cancelable selection and query callbacks as an ordinary
value change. It does not activate the option or request form submission.
Disabled, read-only and multiple-selection roots ignore the fill. The
component receives values from its host, while platform autofill delivery
remains a separate integration point.

The frozen Chrome fixture drives the official hidden input with 19 replacement
events and records selection and query callbacks, editor text and popup state.
This verifies the fill handling contract using synthetic input events.

## Input disclosure

The input's styled disclosure stays in sequential keyboard order. Its source
render composition keeps that Tab stop even with an external editor. It exposes
the listbox or dialog relationship, expansion state and required metadata from
the same policy as a standalone Trigger.

Previously the native input treated the icon as a pointer-only button. The
original tab stop and control semantics are now bound to the actual button.
Arrow keys from it request the editor. When it closes a popup, the actual
focused origin is retained so focus can return to the standalone Trigger.
A mouse press toggles the popup and restores focus to the external editor.
Native outside-dismiss and intermediate blur used to close the popup before
its own toggle, reopening it. The disclosure now belongs to the dismissal
scope, and the editor ignores the intermediate blur from that press. Release
does not toggle a second time. Tab still leaves the external editor and closes
its popup. The window replay covers fourteen browser states.

## Popup motion and lifetime

An ordinary popup is mounted on demand. Its own typed Motion binding runs the
source's 100 ms CSS ease with fade and scale on both transitions and an 8 px slide
on entrance. The placement's transform origin and the resolved side drive paint
and hit projection. Measurement uses the unscaled geometry, and the popup keeps
its measured size and position through exit.

Closing updates expansion and pointer targeting immediately. An interrupted
exit retains the popup and starts the authored entrance keyframes again. A
completed exit invokes the completion callback before the close-query cleanup
and releases the ordinary popup tree. A hidden tree requested by form fill or
trigger typeahead can remain mounted. Instant motion settles in the same layout
cycle without waiting for a timeline.

The exit retains the filter even when a multiple-selection editor clears its
visible text. A regression showed every option flashing back in during exit.
Filtering now uses the accepted query through exit, including an interrupted
reopen with an external editor. A completed exit releases that query. A portal
editor clears the previous query on interrupted reopen, as in the source.

The frozen browser comparison records four sides, 52 samples, interrupted
exit identity, final removal and completion callback order. It also captures
seven external and portal multiple-selection filter states. The native frame
tests seek the same window Motion binding and verify the layout projection and
pointer policy. The native window example replays Arrow Down and Escape on all
four sides, advancing real presentation frames and checking that both
transitions complete and a finished exit releases the old options.

### Portal anchor with a styled disclosure

The pinned browser registry places its styled disclosure on the same Base UI
Trigger part as the external opener. The shared trigger reference can then
point at the disclosure inside the popup. Reopening during exit can make the
popup position react to its own movement. In Chrome this kept restarting the
100 ms max-height and transform-origin transitions, so Base UI's completion
observer never saw all animations finish even after the entrance ended.

The comparison replays the same keyboard gesture with either the internal
disclosure disabled or an explicit anchor on the external trigger. Both keep
the same mounted surface on reopening, settle at the external anchor, and
produce the opening, reopening and closing completion notifications in order.
The native component keeps the external trigger's placement registration
separate from the input disclosure. The native placement check also exercises
the implicit anchor with the disclosure present. The browser's self-referencing
placement loop is recorded as an upstream layout difference.

### Keyboard focus during portal exit

The browser keeps a focused popup editor active until the exit finishes.
Arrow Down sent directly to that editor can interrupt the exit and reopen
the same popup. Native previously returned focus to the trigger immediately
and disabled the whole exit subtree. The animated exit now disables pointer
targeting while preserving the editor as the keyboard owner. The focus return
waits until the popup is no longer present, and reopening discards it. The
existing check for a newer focus owner still takes precedence.

The native window replay holds the exit at 40 ms and sends Arrow Down through
the current focus, without focusing the trigger. Its four states match the
browser's editor text, focus, mount, expansion, and completion notifications.

### Caller-managed unmount

`ComboboxState::with_manual_unmount()` gives the caller control over when the
ordinary popup is removed, matching Base UI's Root `actionsRef`. Closing still
updates expansion and disables popup hit testing immediately. The exit retains
the accepted filter and the portal editor keeps keyboard focus. At the end of
motion, the held popup uses the source's underlying opaque paint and remains
mounted. Reopening reuses that popup and follows the usual editor-specific
query rules.

`ComboboxContext::unmount()` releases a closed popup, including during motion.
It reports close completion before resetting the filter. A call while already
closed still reports completion. A call while logically open resets the filter
and active option while keeping the open state and popup identity. The deferred
focus return respects the current focus owner when the portal is released.

Previously, motion completion always owned close cleanup and removal. The two
lifetimes now share one Motion binding and differ only in what releases the
popup. The browser fixture covers 18 states for external and portal editors.
The native window replay checks the nine portal states with real keyboard focus.

### Popup focus policy

`ComboboxContent::set_popup_focus(initial, final)` accepts the ordinary component
default, automatic entry or return, preserved focus, an element ID, or a resolver.
Resolvers receive the opening or closing interaction from the committed state
transition. A vetoed change has no focus callback. Arrow navigation into the popup
and direct controlled updates can have no input type. Keyboard activation, Escape
and mouse presses identify their corresponding interaction.

The popup registers a native focus scope for configured policies. Requesting entry
before editor layout could focus a neighboring button. Editor and explicit target
requests now wait for native layout. With an external editor, automatic entry
keeps or focuses that editor as in the browser. Closing suspends the focus scope
and retains the focused editor while it retires dismissal ownership. The popup
lifetime owns the final resolver, so release calls it after close completion even
if the host could not register a focus scope. A caller-managed popup applies its
return policy on explicit unmount. Reopening before release starts a new entry
and discards the prior return. A resolver that publishes a newer open state
supersedes its older focus decision.

Automatic return respects a focus owner already outside the popup. A fixed
target or a resolver can explicitly redirect focus, including a resolver that
selects the default target. The browser fixtures cover 15 portal-editor and 14
external-editor scenarios with Arrow Down, Enter, text entry, Escape and mouse
presses. The native window replay checks the same targets and callback order.
A Release model regression covers veto, retained reentry and a later
programmatic close.

## Grid mode

Set `ComboboxState.grid` to expose an editable combobox with a grid popup.
Use `ComboboxRow` for an authored row with caller-supplied native layout. Options inside that
row expose grid-cell semantics. Options outside a row retain option semantics.
The editable field continues owning keyboard focus and reports the current option
through its active descendant.

An open grid moves vertically by column. The fallback has two columns, while
uneven authored rows use their own item positions and clamp to the nearest cell
in a shorter row. Horizontal arrows follow the Root direction and the existing
loop settings. Before the first highlight, horizontal keys reach the editor so
the caret can move. Closed-grid arrow keys also reach the editor. A real-window
regression caught Down leaving the caret in the middle of a one-line buffer. The
shared editor now moves to the start or end for Up or Down in single-line fields
and preserves vertical line navigation in multiline fields. Enter continues
using the current option's activation, including its disabled state.

The old navigation path applied one vertical policy regardless of the source
grid mode. The failed-first regression catches a closed grid opening on
ArrowDown. The browser fixture verifies the eight combinations of authored or
implicit rows, LTR or RTL, and looping on or off. It captures current-option
notifications as well as the final highlight. The native tests compare those
arrow sequences and verify grid, row, cell and popup semantics on retained
native nodes. Run `node reference/check-combobox-grid.mjs` to reproduce the reference.

For the native example set `SHADCN_CAPTURE=1` and `SHADCN_COMBOBOX_CASE=grid`. Nova and Vega passed in both
palettes. These four windows verify caret placement by typing into it, move
through a disabled option and confirm that selecting an enabled option returns
the value while the editor retains keyboard focus.
