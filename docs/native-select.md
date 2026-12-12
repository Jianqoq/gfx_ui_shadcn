# Native Select

The pinned exports NativeSelect, NativeSelectOption and NativeSelectOptGroup have real Rust
implementations in src/native_select built directly on gfx_ui primitives. NativeSelect supports
single popup and inline multiple selection, logical option groups, forms, labels and native input.
All three parts passed Windows desktop acceptance and are available through the source-install CLI.

## Windows desktop acceptance

The Windows captures use the default system palette at logical scale 1. They cover both native
recipes, both theme modes, pointer and keyboard selection, and actual popup geometry. Twenty
browser/native window profiles check the rendered borders for top, bottom and long menus. The
twelve long profiles cover LTR and RTL, 502px and 642px caps at 14px and 20px, and fixed-wide and
near-edge RTL anchors. The measured popup rectangles and thumb boundaries match in the initial
and End-revealed states. Twelve native rail drags move the list while preserving selected value
and owner focus. [Long menu evidence](native-select-long.json) ·
[Native RTL long popup](screenshots/native-select-long-vega-dark-14-rtl-open.png) ·
[Chromium RTL long popup](screenshots/browser-native-select-long-vega-dark-14-rtl-open.png)

Sixty actual native popup scenarios match 541 browser input states across selection, preview,
commits, controlled restoration, disabled and hidden options, and live mutations.
[Final popup protocol run](native-select-popup-final.json)

Windows UI Automation passed all 83 standard states across 18 scenarios, including on the
listbox follow-up binary. The separate Invoke aliases are excluded from this count.
These cover selection, removal, owner and option focus, disabled rows, and actual popup expansion
and collapse. [Windows UI Automation evidence](native-select-uia-windows.json)

The initial registry acceptance passed 1,930 Release tests with eight existing ignores.
The independent source consumer built and ran the copied components. A direct `add native-select`
installation also resolved the shared Windows scrollbar source.

The Windows listbox follow-up compared 100 keyboard states in 18 DX12 windows against
Chrome 158.0.8127.108, plus 102 existing states in six inline scenes. All 18 final frame
pairs passed the selection and cursor checks. The 60 single-select popup scenarios also
passed again, including 541 recorded states and 11 default border and palette comparisons.
The native example SHA-256 for this run is
`aadc87b17f35160942a84ee50c09ffd593fe33249c88d264e9734d9d5c7d6782`.

| Inline listbox | Native | Chrome |
| --- | --- | --- |
| Group with keyboard cursor | [DX12](screenshots/native-listbox-group.png) | [Browser](screenshots/browser-native-listbox-group.png) |
| Disabled selection and cursor | [DX12](screenshots/native-listbox-disabled-start.png) | [Browser](screenshots/browser-native-listbox-disabled-start.png) |

## Inherited layout direction

The closed control uses the pinned recipe's physical horizontal padding and chevron placement.
Its text inherits the authored paragraph direction. The popup takes its inline-start inset from
the physical start padding of the owner: 10px in LTR and 32px in RTL, with a 2px inline-end inset.
This follows the [Chromium picker configuration](https://raw.githubusercontent.com/chromium/chromium/fb096c0011f9d50f0a264a9376420cdea9c421e3/third_party/blink/renderer/core/html/forms/internal_popup_menu.cc)
and [option layout](https://raw.githubusercontent.com/chromium/chromium/fb096c0011f9d50f0a264a9376420cdea9c421e3/third_party/blink/renderer/core/html/forms/resources/list_picker.js).

The retained options and group label use the live direction of the control. Previously the
option layout and group indent were bound to the left, so the closed caption could follow an RTL
scope while popup and inline rows still started on the left. In the inline listbox, the pinned
reset removes ordinary option padding. Grouped options indent text 20px from inline start while
keeping the entire selection and focus rectangle. The regression flips a mounted control
from LTR to RTL and back through closed, popup and inline modes, checking actual text positions,
selected value and option identity.

Eight Windows DX12 profiles cover both directions in Nova and Vega light and dark. Across 24
closed, open and accepted states, the caption, chevron and popup row ink bounds differ from
Chromium by at most 1px horizontally. Owner geometry, selected values and input/change
notifications agree in every state. [Direction comparison](native-select-direction.json) ·
[Native RTL popup](screenshots/native-select-direction-vega-dark-rtl-popup.png) ·
[Chromium RTL popup](screenshots/browser-native-select-direction-vega-dark-rtl-popup.png)

The earlier short-popup direction change passed 1,929 workspace Release tests with eight existing
ignores. Formatting and strict all-target Release Clippy passed.

## State and actual selectedness

NativeSelectState::default() supplies ordinary native automatic selection. `single(value)` and
`multiple(values)` supply explicit initial defaults; `controlled(state)` keeps the requested value
application-owned. The independent NativeSelectValue contains a single optional String or a list
of Strings. Multiple is a separate live property so changing native display mode preserves HTML's
first-selected behavior rather than coercing values by accident.

`context().actual_selection()` and `snapshot()` expose actual value, selected index and selected
values. Selection belongs to stable native option IDs. Choosing the second of two equal values
therefore changes its index and emits input/change. The native value setter selects the first
match even in multiple mode; an unknown DOM setter clears selection. React's initial/control
property fallback is a separate algorithm and does not masquerade as the DOM setter.

Option text collapses only HTML's five ASCII whitespace characters. Explicit value attributes,
empty labels and normalized text fallback remain separate. Programmatic selectedness permits
disabled/hidden options. Successful form entries omit disabled controls and effectively disabled
options, including optgroups, while preserving duplicate values and tree order. A required
single-select placeholder is specifically the first direct option with empty value; an empty
option inside a group or later in the list is valid. Disabled controls retain intrinsic validity
but are barred from owning-Form validation. Form binding delegates reset to native default flags.

DefaultSelected and dirty selectedness are independent. Reset restores defaults, choosing the
last default in single mode or the first effectively enabled option when needed. Initial selected
properties use preconnection construction semantics, including dirtiness on equal values. Later
context-bound equal selected writes are no-ops, including before the first layout collection;
final selectedness after automatic fallback determines dirtiness. Unchanged default attributes
have no selectedness side effect. These distinct paths match the real browser, including
[Blink's owned-option binding rule](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/html/forms/html_option_element.cc). The root waits for the existing
native child transaction queue to drain before applying initial state; nested optgroup factories
otherwise made an outside fallback falsely become the initial selection. The integration first
failed for an empty-valued grouped option and now covers the final committed collection.

## Notifications, input and lifetime

Input/change are noncancelable notifications after the native selection commits. Callbacks run
outside registry/collection borrows, see actual option identity and may publish new requested
values. Controlled restoration occurs after notifications, including error paths; uncontrolled
values are published before handlers. Reconfiguration/retirement prevents an older transaction
from publishing to a replacement. Failed-first regressions cover handler failure and wrong
single-select modifier/cursor behavior. Single-select navigation uses actual restored selectedness;
multiple mode retains a separate cursor, range anchor and Ctrl toggle behavior.

Weak window-local leases retire on native removal or Rust drop. A foreign or retired context
cannot configure a part or mutate a later window. Group and option membership follows the actual
committed tree. Stable selection/palette updates reuse those nodes and their prepared labels.
Selection publication copies cheap flags and looks up weak nodes by ID rather than cloning every
option text or performing a quadratic scan. Membership/attribute reconciliation is separately cached.

Reconfiguring an option within the same context updates its native properties in place. Its native
node, selected identity, dirty/default flags and cleanup lease survive; an omitted default_selected
attribute removes the old attribute. Replacing the entry instead had let collection reconciliation
restore stale flags over new selected/default properties. Input sources are explicitly rebound and
a revision rejects activations copied before reconfiguration. Moving to a different context still
retires the old registration. Option and optgroup leases live in separate focused modules.

Availability may change between two input events, before the next collection/layout pass. Inputs,
native property edits and form snapshots refresh only the cached boolean availability flags when
sources have invalidated them; stable input paths do not scan the registry again. Committed group
identity is retained separately so an optgroup's current disabled source is honored immediately.
This fixes stale user commits, arrow navigation and Shift ranges that previously used the last
layout's flags. It does not rebuild option nodes, measure labels or reshape text on the input path.
Native text lookup considers hidden options in both modes; arrows, range selection and physical
activation exclude them. All paths reject currently disabled options and disabled groups. A
retired registration cannot authorize a copied activation or a successful form entry.

### Windows keyboard selection in an inline listbox

The old keyboard path treated both Enter and Space as option clicks, skipped Ctrl+A and
did not establish a range anchor until a prior click or ordinary movement. With Apple and
Cherry initially selected, pressing Enter silently lost Cherry. The first Shift+Down selected
Banana alone. The root fix separates the listbox cursor, range anchor, retained selection and
Space behavior. These are independent of the single-select popup preview and of the event
history used to decide whether to notify the host.

- Enter and ordinary Space preserve the initial selection. Successful Ctrl navigation moves
  the cursor without committing. Space can then toggle that item after Ctrl is released, until
  ordinary navigation. Ctrl+Space can also toggle directly. A preselected disabled cursor
  can be deselected by Ctrl+Space but cannot be selected again. Hidden targets are skipped.
- Shift starts from the first selected option or the initial destination in an empty selection.
  A range keeps its origin across direction changes. An additive toggle or Ctrl+A remembers
  prior options by identity, including duplicate values, when later contracting the range.
- Ctrl+A selects visible enabled options, preserves unavailable selections, and reveals the
  last available row. It publishes once through the regular post-selection notification path.
  Repeating it without a selection change sends no additional events. Controlled restoration
  also runs when an input handler fails.

The [browser traces](../tests/fixtures/native-select-listbox-browser.json) record selected
index, ordered values, successful form entries, required validity, focus, open state and each
key's input/change payloads. The [native replay](../examples/support/native_select_listbox.rs)
checks the capture, source, case and host hashes and sends the chords through a real window.
Keyboard automation covers the Windows DX12 path with Nova light at scale 1. Touch, physical
keyboard layouts and cross-platform input are separate checks.

Inline options had reused the popup palette. The pinned option and group styles set Canvas and
CanvasText, including the unfocused listbox and unselected disabled labels. A focused selected
option uses white text. Its background is the system selection blue for available rows and
RGB (200, 200, 200) for disabled rows on the default Windows palette. Popup paint stays separate.

Ctrl navigation also needs its own visible target because it need not change selectedness.
One non-interactive outline uses the current option's committed box inside the scrolling,
clipped list. It reuses the shared auto-outline renderer with the browser's -1px offset and
theme ring. It takes no layout space, tab stop or accessibility role. The
[window check](../tools/check_native_select_listbox.py) compares horizontal bands for the
outline and disabled fill, both inline edges of the selection and cursor, and CanvasText ink.
It allows one pixel of edge coverage. This does not assert byte-identical font rasterization.

The grouped fixture previously started selection at x=51 instead of Chrome's x=35. The
16px inset belonged to the popup group. Applying it on the inline group body narrowed its
actual option boxes, including the keyboard cursor. The inline indent now belongs to the option
content and follows live group membership. The same edge check caught a hidden Banana adding
nearly 4px to the list width. Hidden options no longer participate in inline intrinsic sizing,
while they retain selectedness and form identity. Neither change alters the single-select picker.

## Retained paint and intrinsic sizing

The same List composite owns option content in both modes. Multiple paints it inline; single
paints it through the portal pass. The first pixel regression caught painting only its Rect leaf,
which produced correct semantics with an empty visible list. The composite correction paints its
actual retained children without duplicating or remounting the tree. Option activation preserves
the select's native focus owner.

Retained hidden text measures option labels with the same font inheritance as the real control.
Native single-select width applies its integer text-extent rule; multiple keeps fractional width.
Grouped options account for the native option indent. A separate bold label node has the actual
anonymous optgroup label's 2px inline padding. Missing bold metrics and that shadow label box
caused the grouped multiple intrinsic-width regression. This is a native formatting correction,
not a Taffy patch or fixture-specific fixed width. The browser's anonymous label contract is in
[Chromium](https://chromium.googlesource.com/chromium/src/+/0aee4434a4dba42a42abaea9bfbc0cd196a63bc1/third_party/blink/renderer/core/html/forms/html_opt_group_element.cc).

Options and anonymous group labels use the font's normal line height, not the control's 20px
line height. The inline listbox's native 1.2em minimum is a font-relative box constraint; the group label adds its
1px anonymous bottom padding. Part preparation resolves inherited font declarations before
publishing these minima, then ordinary Text preparation supplies the shared default-font metrics.
The anonymous label has a separate retained Rect: an empty or HTML-whitespace-only label keeps
its box minimum/padding without creating a glyph line. Option text likewise contributes no line
when empty. Group display/intrinsic labels use the same HTML ASCII whitespace normalization as
the browser. Previously an empty Text forced a full font line, and raw group whitespace inflated
intrinsic width. These are formatting root-cause corrections, with failed-first browser cases.
There is no fixed 17px row or family-specific branch. This corrects row and group density while
retaining the same option nodes and prepared labels. Viewport and scroll behavior are measured
separately from those font metrics; neither alone establishes complete list paint.

The native system option palette is distinct from themed Base UI popup colors. The pinned source
keeps color-scheme normal even under dark Neutral tokens. Source CSS gives options Canvas and
CanvasText; platform listbox selection/disabled paint still needs complete fidelity review.

## Native viewport and scroll ownership

Multiple mode clips at the control padding box inside its 1px border, not at the text content box.
A separate retained content Rect owns recipe padding: Nova small uses 2px vertically; the other
pinned Nova/Vega sizes use 4px. The earlier content-height viewport omitted scrollable padding and
cropped the second row too early. Padding follows live style changes. This corrects the native box
model without per-case offsets or Taffy compensation.

One scroll state owns committed content/viewport extents and a position-only child transform.
Intrinsic unscrolled row coordinates refresh only when Taffy marks content dirty; scroll-only
frames reuse rows and prepared text. Post-layout reveal consumes the latest stable option ID only
after viewport dimensions settle. Wheel and semantic ScrollBy share the offset, consume only their
used delta, and reject user motion while disabled or logically closed, before a new layout. The
icon/padding area and popup viewport route
to that same state. `context().scroll_snapshot()` reads committed metrics without layout;
`set_scroll_top()` clamps finite requests without changing selection or emitting input/change.
Non-finite values fail before mutation; retired contexts reject reads and writes.

The single popup uses the host's drawable client area as its work area. It opens below the
current presented anchor when there is room, and above when below is too short and above
offers more space. If neither side fits the full list, the chosen side caps the existing scroll
viewport. The earlier fixed downward offset left only 28 of 77 popup pixels visible with an
anchor near the bottom of a 320px window. Work-area placement changes the existing list
translation and viewport extent while preserving option identities and measured row heights.
The side-selection rule follows [Chromium's picker placement](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/html/forms/resources/picker_common.js).
Eight window captures compare the two anchor positions in Nova and Vega light and dark. All
actual popup border rectangles, 24 keyboard states and eight native coordinate selections
passed. The retained-part regression also moves an open popup, reduces the viewport, and checks
that the same option can be reached with the smaller scroll range.
[Placement evidence](native-select-placement.json) ·
[Native above-anchor popup](screenshots/native-select-placement-nova-light-bottom.png) ·
[Official above-anchor popup](screenshots/browser-native-select-placement-nova-light-bottom.png)

The picker uses the owner's normal font metrics and the same accessible option padding to size its
twenty-row viewport. A fixed 300px cap had cut the standard 14px list before its native capacity.
The window work area can reduce the preferred size. When rows overflow, the retained track and
thumb share the Table scrollbar presentation. A thumb move goes through the list's existing scroll
transaction. Model-driven reveals synchronize the rail to the committed offset and preserve the
current thumb drag when both positions represent the same logical pixel.

Picker width starts from the visible list's natural width and the owner's width. The overflow
gutter is included before comparing against the owner when the row cap requires scrolling. If
work-area height introduces an unexpected scrollbar, the gutter is added to that initial width.
This follows [Chromium's picker sizing](https://raw.githubusercontent.com/chromium/chromium/fb096c0011f9d50f0a264a9376420cdea9c421e3/third_party/blink/renderer/core/html/forms/resources/list_picker.js#L256).
Closed-control measurements are reused for ordinary options, with separate retained text when
hidden options or group indentation make the popup's intrinsic width different. The rail and
gutter follow inline end. The wider RTL popup aligns to the owner's right edge where it fits, and
the native placement keeps the entire popup usable inside the application's drawable area.

Keyboard cursor reveal remains independent of selectedness, including Ctrl navigation. Property
value/index setters request the actual selected option. Hidden typeahead targets have empty scroll
bounds and reveal the origin; removed/reparented targets have no row and are ignored. Scroll does
not feed back into row layout. Tests retain glyph allocation pointers, text redraw state, option
IDs and tree generation through scroll-only frames, and cover content shrink and coalesced reveals. A same-turn listbox selection clear preserves
the previous valid queued target; a later valid target supersedes it. Clearing selectedness is not
a scroll-task cancellation.

Home/End and Page Up/Down are distinct native operations. Pages count list items, including group
headings and hidden/disabled positions, while landing only on enabled visible options. The source
forwards no HTML size: listboxes use the native four-row default, retaining one row for context.
Unmodified vertical arrows at a boundary continue through the default 40px scroll step without
reselecting an option. Horizontal arrows do not change a vertical listbox's selection. The
[Chromium selection/reveal contract](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/html/forms/select_type.cc)
and [default line-scroll distance](https://chromium.googlesource.com/chromium/src/+/caa5e0d1c9d58de7bbcf686857034253d0a26ac8/third_party/blink/renderer/core/scroll/scrollable_area.cc)
are checked against the actual browser. Native default-scroll easing remains a motion-fidelity gate.

The scroll oracle waits for real CSS animations and native `scrollend`, with a quiescent-frame
window for no-scroll input. Integer scrollTop can stay unchanged through several easing frames on
a 1-2px motion: the former five-frame check captured a false resting position. This corrects
reference timing instead of adding runtime pixel adjustments.

## Single-select popup transactions

The browser popup has its own candidate and provisional keyboard value. Native option identity,
actual selectedness, requested state and form entries remain unchanged while arrows or typeahead
preview another option. The caption and active-descendant presentation follow that preview.
Enter/Tab accept the candidate; Tab closes while retaining control focus. Escape, Alt+Up/Down,
outside dismissal and blur apply the last keyboard preview. They do not implement a speculative
"restore the original value" policy. Pointer highlight remains separate: it neither changes the
caption nor becomes the value on dismissal. The source distinction is explicit in the pinned
[Chromium picker](https://raw.githubusercontent.com/chromium/chromium/fb096c0011f9d50f0a264a9376420cdea9c421e3/third_party/blink/renderer/core/html/forms/resources/list_picker.js).

Enter, Space, F4 and Alt+Up/Down open a closed control. Shift+Space and shifted character search
and Shift+F4 remain available; Ctrl+Space does not open it. Open-popup horizontal arrows do not navigate the
vertical list. Its Page Up/Down step retains one row of the picker's twenty-row page; the owner's
compact multiple listbox retains its independent four-row page contract. Hidden options remain
eligible for native typeahead, while arrows and pointer activation skip them. Space/F4 do not
close an already open popup. The owner and popup keep separate typeahead sessions: opening
and closing preserve the owner prefix until its normal timeout, while blur clears it. Space
continues an active owner search instead of opening the popup. Resetting the shared buffer on
every open/close had lost that prefix and selected the wrong next option. A focused native-input
expiry regression advances the session clock without sleeping or exposing a production clock API.

Presentation is cleared before actual selection notifications. Handlers see a closed popup and
committed identity; controlled restoration is guaranteed after handler failure. `context().close()`
uses this same dismissal transaction and returns notification failures; `is_open()` is a read of
live state. Root blur, outside/Escape dismissal and pointer acceptance have no independent direct
boolean-close path. Switching to multiple mode and retiring the owner discard presentation without user notifications.
Disabling an open owner applies the existing preview at the normal fallible preparation/blur
barrier, matching the actual browser; the source watcher itself does not swallow handler errors. This fixes the former root cause: arrows immediately
committed an option, and every path closed the popup without a distinct provisional state.

Only the old and new candidate receive highlight-flag updates. Hover does not republish every
option, clone labels, reshape glyphs, change actual selection or invalidate Taffy content layout.
Option removal clears the retired part's paint and withdraws actual membership immediately. The
popup payload remains its serialized native list index, which can now resolve to the next live
option. Its provisional caption is an independent captured string until close. The failed-first
removal regression retains the Rust part and rejects its late activation while checking that the
cached index commits the browser's current option, rather than selecting the retired widget.
The real retained-part regression checks unchanged glyph addresses, text redraw state and topology,
and changing back to multiple mode restores its compact row geometry without remounting.

The default popup now has a square 1px native border. Popup options add 4px block padding and a
24px minimum accessible target, instead of reusing the inline listbox's compact rows. This is a
separate browser formatting contract, not a theme-specific height shim: the pinned
[native popup construction](https://raw.githubusercontent.com/chromium/chromium/fb096c0011f9d50f0a264a9376420cdea9c421e3/third_party/blink/renderer/core/html/forms/internal_popup_menu.cc)
adds those target constraints. Inter 14px yields 25px rows; three options produce a 77px popup
including its borders. Small/default source styles keep their separate owner-control heights.
Full group formatting, popup work-area placement, physical DPI and system-palette acceptance are
still independent gates.

`capture-native-select-popup.mjs` records 60 actual browser scenes / 541 states, including duplicate
values, controlled restoration, selected-disabled/hidden options, empty lists, all open/close keys,
blur/outside dismissal, long-list pages and six mutations while open (owner/option disable,
multiple mode, option removal and property value writes), plus shifted F4, active-space search,
independent/preserved owner and popup search, and reset on actual blur. Browser revision plus official source, host, case and
capture hashes guard the fixture. The model checks every recorded actual value, index, selected
values, caption, candidate identity and event-time open flag. The native popup commit route
allows an already authorized preview even if that option or its owner was subsequently disabled;
fresh pointer/keyboard requests still use current live availability. This distinct source contract
is in the pinned [owner commit](https://raw.githubusercontent.com/chromium/chromium/fb096c0011f9d50f0a264a9376420cdea9c421e3/third_party/blink/renderer/core/html/forms/html_select_element.cc). The real-window capture repeats the
trace through actual native input/focus routing rather than invoking the model directly.

The real-window checker now exact-gates every recorded popup field, including hidden-option
active-descendant targets. The former hidden-option exception and its optional strict mode are
removed: a mismatch now fails ordinary acceptance. This remains a popup protocol gate, not complete
accessibility acceptance.

## Logical accessibility ownership

The untouched official browser keeps `MenuListPopup` and its options in the single-select AX tree
even while collapsed, including options with `hidden`. An inline multiple select instead owns its
options/groups directly and excludes hidden inline options. The former native projection inherited
paint visibility, so a collapsed select lost its entire option tree and a hidden candidate lost its
active-descendant relation. The failed-first real-part test reproduced an empty native combobox
against the browser's complete Apple/Banana/Cherry popup tree.

Core's opt-in weak `SemanticNodeRef` and explicit logical children fix that ownership boundary.
The control owns its persistent popup; the popup and optgroups project the same real option parts.
Multiple mode changes only the logical projection and native option roles. Ordinary hidden UI stays
excluded. No extra widget, row, text, Taffy allocation or alternate data model is introduced.
A prepared per-parent order index refreshes only with actual collection changes; semantic reads
follow weak live leases and current hidden flags. Retired options disappear immediately even if
collection layout has not caught up. A closed/hidden row publishes empty bounds and no stale pointer,
invoke or writable-value capability. Reopening uses its retained physical geometry and callbacks.
`MenuListPopup`/`MenuListOption` and `ListBox`/`ListBoxOption` map distinctly through Core's native
accessibility adapter.

`capture-native-select-accessibility.mjs` records 34 actual Chrome scenes / 129 states: original
single/multiple, hidden and disabled options/groups, empty groups, duplicate values, label/text,
controlled values, mode switches in both directions and real option removal. Source, host, case
and capture hashes guard the fixture. `tests/native_select_accessibility.rs` compares the complete
role/name/identity/parent-child structure after every state, checks retained native node identity
and mode-specific native roles, and rejects stale closed-row bounds/actions. Browser per-option
focusability, native accessibility focus/selection actions, full state/property mapping and popup
screen geometry remain separate unfinished gates; captured fields beyond structure are evidence,
not a claim that the untested axes match. General Core ownership/visibility/action isolation tests
are required as well.

## Actual Windows accessibility transactions

`reference/windows-uia.ps1` queries and acts through Windows UI Automation on an explicitly owned
fixture process. The browser oracle runs the untouched official component in an isolated headful
Chrome instance. Background PowerShell clients are hidden. A mixed keyboard trace posts native
ArrowDown messages only to the owned native fixture HWND; browser input uses Playwright's real
keyboard route. This is native-message/real-UIA evidence, not hardware mouse/keyboard validation.

UIA Expand/Collapse now has the actual native select invocation contract. Single select advertises
its live expanded state and action; disabled and multiple select do not offer that action. Multiple
select has no owner text-value metadata. An accessibility expansion commits owner focus before
opening through the existing queued focus/activation transaction; availability is rechecked after
focus callbacks, without re-entering the current handler.

Option accessibility activation is distinct from pointer acceptance. It commits single selectedness
without closing the popup or discarding the serialized keyboard preview. Input/change handlers see
`open=true`; later Collapse still commits an earlier keyboard preview exactly like the browser.
Multiple access-key selection toggles only its item and follows the listbox notification history
described below. Controlled restoration still runs after notifications and errors. The route checks
current option/group/owner availability, including hidden flags before another layout. System
selection establishes actual owner input focus before notifying either single or multiple mode.
Standard SelectionItem's repeat selection is an idempotent provider operation; remove and add
requests use the same actual native callback.

`capture-native-select-uia.mjs` records 20 real browser scenes / 89 states, including single and
multiple selection, repeat selection, removal, keyboard-preview coexistence, hidden rows, managed/
frozen controlled values, explicit option/owner focus, keyboard cursor movement and disabled groups.
The traces also mix keyboard and system selection with programmatic value writes, blur and option
removal. Source, host, case, UIA driver and capture hashes guard the fixture.
`check_native_select_uia.mjs --scene '^(?!invoke-)'` exact-gates 18 standard selection/focus scenes /
83 states against the compiled native program: values/indices, selected values, caption, expanded
state, notification-time open state and input focus, actual owner input focus, and owner/per-option
native focus/focusability. It also requires a closed popup to be absent from the on-screen Windows
control tree, while the shared internal logical tree retains the options.

The complete default UIA gate additionally includes browser Invoke aliases. AccessKit consumer
0.39.2 deliberately excludes controls with selected state from Invoke and exposes SelectionItem
instead (`Node::is_invocable`); this browser exposes both. The full gate records that unresolved
pattern difference and remains failing. It does not change expected source actions or substitute
selection for an unavailable Invoke. Full platform property/pattern mapping, broader focus/dynamic
composition and platform pattern coverage are separate from the standard Windows selection and
focus gate. Core separately verifies visual visibility and logical ownership. Visible waits use the
presented bounds of the active popup.

### Owner, option and platform focus are separate contracts

The active option belongs on the actual keyboard owner. Publishing it only on the unfocused popup
left the Windows provider focused on the combobox instead of its current option. The owner now uses
a weak computed semantic target: single mode reads the popup candidate, and focused multiple mode
reads its keyboard cursor or initial selected option. Blur/close clears the applicable relation.
Core removes native links to hidden logical targets while leaving the internal ownership intact.
A visible disabled initially-selected option may be focused without accepting SetFocus/selection,
as the real disabled-group owner trace demonstrates; focus is not inferred from selectedness alone.

An actual system selection updates a single popup candidate to the restored actual value when
there is no keyboard preview. An existing preview remains in control, including its later Collapse
commit. Frozen controlled state restores its original candidate. System selection first establishes real
input focus on the owner. An active-descendant projection makes the operated option appear focused to the system; it does not create a second input owner.
Core completes focus callbacks before dispatching the original accessibility activation and
rechecks the live action/target relation after those callbacks. No parallel virtual-focus channel
is retained.

Enabled option SetFocus requests are accepted no-ops, matching the actual native HTML option
contract. Core exposes this independent capability while retaining pointer focus on the owner and
excluding the option from Tab traversal. Disabled/group-disabled options withdraw the capability.
These changes are semantic/paint-state updates: original parts, glyph buffers and layout remain
retained. The permanent retained-part regressions cover owner active descendants, multi-mode cursor,
preview preservation, frozen restoration and live availability.

### Multiple-selection notification history

A multiple listbox compares selectedness with the last user-selection baseline, not merely its
current value or focus flag. Pointer/handled keyboard selection remembers one boolean per live
list item, including group positions. Focus alone does not initialize that history. Blur and
option/group insertion or removal clear it. System selection and typeahead emit change only
while history is empty or invalidated; with valid history they update it before callbacks and
emit input/change only when its selectedness differs. A programmatic value setter can change the
actual value without changing this baseline, so restoring that same last-notified selection emits
no additional events. Controlled restoration remains a separate post-notification transaction.

The earlier accessibility-only change rule missed input after keyboard selection. Inferring the
rule from focus would also dispatch input incorrectly after focus alone. Real mixed-source UIA
traces and permanent model regressions lock down both failures, the silent setter case, blur and
removal. This independently authored bookkeeping follows the pinned
[Chromium listbox contract](https://raw.githubusercontent.com/chromium/chromium/fb096c0011f9d50f0a264a9376420cdea9c421e3/third_party/blink/renderer/core/html/forms/select_type.cc).

Notification-time input focus is gated for the recorded system-selection and keyboard cases.
Popup-blur commit notification focus ordering remains a separate unverified callback-order gate.

Actual native coordinate selection and thumb dragging are covered by the placement and long-menu
window captures. The browser oracle for those captures supplies keyboard state and rendered pixels.

## Label activation and naming

The HTML select's retained owner participates in the window's shared native
Label registry. This fixes the missing source membership that left a
wrapping Label disconnected. Explicit references and implicit descendants
use the same registered owner in single, multiple and disabled modes.
An authored accessible name takes precedence and clearing it restores
the current label on the original control.

A hidden attached select receives its associated activation. The control
checks visibility at dispatch before opening its popup, including visibility
inherited from a hidden ancestor. The registered callbacks still run for
that click. The existing model handles single/multiple and disabled policy.

The browser and native windows match in 28 click, focus, popup and selection
states. A separate Windows UI Automation capture matches 16 computed names
and verifies enabled state and platform role. The [receipt](screenshots/label-native-select-comparison.json)
binds the reference and native executable, and includes two pairs of resting
screenshots. Run `node reference/capture-label-native-select.mjs`, then build
the `label_native_select` example in Release with `dx12`. Run it with
`SHADCN_CAPTURE=1` for each Nova/Vega light/dark profile. Use
[the UIA capture script](../tools/capture_native_select_label_uia.ps1) with that
executable for platform names.

## Evidence and remaining work

- `selection/tests.rs`: 34 real browser cases / 510 HTML API and form states, plus whitespace,
  duplicate identity and structural-placeholder edges.
- `model/tests.rs`: callback failure, controlled restoration/modifiers, window lifetime and retired
  option input sources/activation revisions.
- `model/availability_tests.rs`: four failed-first input regressions against 48 real browser
  actions / 96 states, before and after layout, with live disabled/hidden/group changes. These
  distinguish arrow navigation, single/multiple typeahead, Shift ranges and blocked pointer commits.
  A separate accessibility-source regression repeats live hidden/disabled/group rejection before
  and after layout, so a queued system request cannot use stale row availability.
  Browser capture, source and host hashes guard the evidence.
- `tests/native_select_dynamic.rs`: five failed-first regressions against 17 real browser states:
  content/value/label reconfiguration, clean/dirty default attributes, construction versus live
  equal setters before first layout, controlled equal attributes and fallback selectedness. The
  browser capture script, official source and host hashes are checked before using the oracle.
- `tests/native_select_metrics.rs`: a failed-first real-part comparison of option and group-label
  heights across Inter, Arial and Segoe UI, five sizes including fractions, and two weights (30
  Windows browser cases), plus four empty/whitespace/intrinsic-label cases. The licensed Inter
  face and Windows reference faces are loaded explicitly;
  script/source/host hashes guard the fixture. Invalid sizes fail preparation without panicking,
  and the same widget recovers when its font size is corrected.
- `root/scroll_tests.rs`: failed-first actual retained-part comparisons against 11 real browser
  scenes / 344 states: selected identity, scroll extents/offsets and every visible row's logical
  position. Cases cover both recipe sizes/styles, empty/short lists, multiple groups, disabled and
  hidden options, oversized font rows, property setters and browser device scales 1/1.25/2. These
  browser scales do not claim native monitor-DPI coverage. Source/host/capture hashes guard the
  oracle. Glyph retention, invalid-input, shrinking-content and retired-owner checks are separate.
- `tests/native_select.rs`: all 34 actual native initial value/index/form projections and intrinsic
  widths, correct single/listbox roles without duplicate listboxes, owning-Form validation
  eligibility and retired contexts.
- `examples/native_selects.rs`: actual window hover, Tab, keyboard and physical pointer capture.
  Clicking an option retains select focus and reopening preserves its native node ID. The optional
  scroll capture checks six actual window states across element-targeted and icon-edge wheel input,
  comparing row positions with the browser oracle and retaining node identity, selection and events.
- `reference/capture-native-selects.mjs`: 136 untouched official-source appearance scenes and 34
  real HTML API + keyboard traces, with browser version and source hashes. CSS captures use the
  real document animation timeline and await transition completion: the JS virtual clock had left
  native CSS transitions at their first frame, falsely hiding Vega's final ring. The capture hash
  and timeline policy are checked to prevent stale reference evidence.
- `tools/check_native_select_captures.py`: actual value/index, ordered form entries, validation,
  input/change history, focus, nonempty option-content paint and Vega's initial shadow pixels.
  Wrapper deltas stay explicit.

## Remaining differences

Chromium leaves a 2px inline-baseline gap below the compact multiple wrapper. The native block
wrapper measures its own box. The native popup uses the application client area. Chromium can
place its own popup window outside the browser content area and use different placement in very
small work areas. The Windows adapter exposes SelectionItem for options, while Chromium also
exposes Invoke.

At a very tight viewport edge, the native placement favors an entirely usable popup inside the
client area. For an RTL owner only 2px from the left edge, Chromium's captured popup can extend
beyond the page and clip part of the rail. The near-edge comparison at 8px has room to fit the
right-aligned popup completely.

Custom system colors, other display scales, touch, other operating systems, unrestricted font
and group raster comparisons, and intermediate native wheel easing remain outside these captures.

```shell
node reference/capture-native-selects.mjs
node reference/capture-native-select-listbox.mjs
node reference/capture-native-select-dynamic.mjs
node reference/capture-native-select-availability.mjs
node reference/capture-native-select-metrics.mjs
node reference/capture-native-select-scroll.mjs
node reference/capture-native-select-popup.mjs
node reference/capture-native-select-placement.mjs
node reference/capture-native-select-placement.mjs --long
node reference/capture-native-select-direction.mjs
node reference/capture-native-select-accessibility.mjs
node reference/capture-native-select-uia.mjs
cargo test --release --locked --features dx12 --test native_select --test native_select_dynamic --test native_select_metrics --test native_select_accessibility
cargo build --release --locked --features dx12 --example native_selects
python tools/check_native_select_listbox.py --exe <release-native_selects.exe>
# SHADCN_CAPTURE=1, SHADCN_NATIVE_SELECT=<case>, SHADCN_STYLE=nova|vega,
# SHADCN_NATIVE_LISTBOX=<name from native-select-listbox-browser.json> replays one listbox trace.
# SHADCN_MODE=light|dark; SHADCN_NATIVE_KEYS=1 captures the keyboard sequence.
# SHADCN_NATIVE_POINTER=1 additionally checks open / choose / reopen / Escape on single-default.
# SHADCN_NATIVE_SCROLL=1 checks element/edge-area wheel routing on nova/light/multiple.
python tools/check_native_select_captures.py
# SHADCN_NATIVE_POPUP=<popup-oracle-scene> captures actual window popup traces.
python tools/check_native_select_popup_captures.py
python tools/compare_native_select_placement.py --capture --executable <release-native_selects.exe>
python tools/compare_native_select_long.py --capture --executable <release-native_selects.exe>
python tools/compare_native_select_direction.py --capture --executable <release-native_selects.exe>
# Real Windows UIA selection regression; the unfiltered gate additionally audits pending Invoke aliases.
node tools/check_native_select_uia.mjs --scene '^(?!invoke-)'
# --geometry additionally rejects the recorded remaining wrapper baseline difference.
```

![Actual native and official browser focus captures](screenshots/native-select-comparison.png)

![Actual popup opening, preview and dismissal](screenshots/native-select-popup-comparison.png)

## Intrinsic size versus the committed glyph viewport

The main measurement Text has max-content width inside an intentionally zero-height, transparent
measurement host. NativeSelect reads that node's resolved Taffy width for intrinsic control sizing,
just as it does for grouped-label measurement. It must not read the maximum of layout_runs from
the shared render buffer: after Core correctly commits final content-box height, that zero-height
viewport can have no visible runs even though its intrinsic width is nonzero.

This fixes the ownership root cause rather than adding a minimum-width compensation or shaping
a second buffer. The failed-first retained-option regression changes a short label to a long one
and back while preserving owner identity and zero host height. Before the fix both widths stayed
at the 44px border/padding extent. The existing untouched official browser initial-state matrix
separately checks the full control dimensions, values, form projection and native roles.

The independent release checkpoint uses the published Core f3e9efad with official Cosmic Text
and Taffy dependencies: 682 release tests pass with three existing ignores, including the real
source-install consumer, and formatting plus strict workspace/all-target Clippy pass. This is a
measurement regression fix. The later desktop captures use the current renderer dependency.


## Inherited FieldSet availability and complete inline opacity — 2026-11-04

The native select now reads disabled FieldSet ancestry through the shared
window-local scope. Its actual disabled view and form participation combine that
state with the caller's own property. `context().state().disabled` remains the
original authored cell. A first legend skips its own FieldSet's content scope but
still inherits a disabled outer FieldSet. Inherited changes reach control/form
reads synchronously after topology preparation, without waiting for another
layout or modifying selectedness. Reconfiguration and owner retirement use the
existing owned model subscriptions.

The failed-first regressions exposed the root cause: the old FieldSet interaction
gate hid availability in the UI but NativeSelect still submitted body entries and
participated in required validation. NativeSelect now projects inherited native
availability itself. Barred validation and intrinsic validity remain distinct:
a disabled required-empty select keeps `valueMissing=true` and `valid=false`,
but `willValidate=false` omits it from the owning form's validity check. Native
programmatic value/index changes and reset remain allowed while disabled.

The independent pinned browser scene in `reference/fieldset-select.tsx` covers
six single/multiple cases across Nova/Vega and light/dark: 24 scenes / 312 states.
It includes disabled selected options, required placeholders/empty multiple values,
nested disabled ancestry, first-legend exceptions, repeated flags, DOM setters
and reset. `tests/fieldset_select.rs` verifies source hashes and compares actual
retained components; its shared scene also runs as the `fieldset_select` example.
The real-window driver reads actual model/form data and Core disabled/focus
capabilities independently, so a parent hit gate cannot impersonate native input
participation. Input/change callbacks are observed; they are not predicted from
source answers.

Screenshot review found a second root cause: only the main surface had opacity,
leaving the separately painted chevron and inline option list opaque. NativeSelect
now uses the existing public Opacitable recording scope around the complete inline
paint, closing it on success, retry or error. The native single-select popup remains
a separate paint pass, matching its independent native window. There is no icon
color compensation or layout-box clip. A failed-first screenshot regression saw
unchanged native chevron contrast (about 1x) where the browser has about 0.5x;
all 12 disabled-chevron comparisons now pass across both styles and modes. The
checker measures each renderer's actual stroke before/after against its local
background, tolerating raster/byte rounding rather than requiring identical glyph
coverage. It also checks complete opaque canvases and all expected frame sizes.

```shell
node reference/capture-fieldset-select.mjs
cargo test --release --locked --features dx12 --test fieldset_select
cargo build --release --locked --features dx12 --example fieldset_select
python tools/capture_fieldset_select.py --exe <release-fieldset_select.exe>
```

The actual-window report covers all 24 scenes / 312 states plus 12 frame pairs and
12 disabled-chevron pixel comparisons. This is scoped acceptance: full raster,
wrapper geometry/baseline, popup input behavior and portal ancestry boundaries
remain separate gates. Generic FieldSet/Field/FieldLabel interaction gates still
await all native control participants. No component is promoted to verified.


The final checkpoint passes 739 workspace Release tests (3 existing ignores across
70 suites), formatting and strict workspace/all-target Release Clippy. A newly
built executable repeats the entire actual-window matrix with zero recorded-scope
differences; see [native FieldSet/select report](screenshots/fieldset-native-select.json).
The shared capture runner now accepts an explicit per-component case environment
name rather than hardcoding Slider. Its existing Slider/Form caller is independently
rerun after that change: [34 scenes / 374 states](screenshots/fieldset-select-slider-form-regression.json),
with zero differences in its recorded scope. Binary hashes are recorded after
these final builds and checked unchanged throughout each capture.

Native and official disabled control examples (the first legend stays enabled):

| Native Nova light | Official Nova light |
| --- | --- |
| ![Native](screenshots/native-fieldset-select-nova-light-disabled.png) | ![Official](screenshots/browser-fieldset-select-nova-light-disabled.png) |

| Native Vega dark | Official Vega dark |
| --- | --- |
| ![Native](screenshots/native-fieldset-select-vega-dark-disabled.png) | ![Official](screenshots/browser-fieldset-select-vega-dark-disabled.png) |
