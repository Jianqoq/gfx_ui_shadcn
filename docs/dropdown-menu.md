# Dropdown Menu

The native menu implements the 15 exported parts from the pinned shadcn Base wrapper. It uses
the shared native popup lifecycle, anchored placement and Motion bindings. The pinned browser
reference uses Base UI Menu 1.6.0 and the generated Nova and Vega recipes.

## Composition

Configure a DropdownMenu with the window theme, DropdownMenuState and a typed popup body
factory. Place a DropdownMenuTrigger in the same window and pass the menu context. Use
DropdownMenuTrigger<Button> for the shadcn button recipe or another DialogAction for an
application-owned trigger. DropdownMenuContent exposes the real surface and a typed body.
DynChildren is available for runtime composition. Place a DropdownMenuLabel inside the relevant
DropdownMenuGroup or DropdownMenuRadioGroup. Use `label_by` to provide an explicit accessible
name source. Use DropdownMenuShortcut for trailing shortcut text. Place a
DropdownMenuSub inside its parent popup and bind a DropdownMenuSubTrigger to its context.
Use DropdownMenuProps::submenu() for the source's Right, Start and -3px alignment defaults.

DropdownMenuTrigger uses Popover's positioning and supplies its own
[action attributes](dialog.md#action-attributes). The active open trigger exposes
`data-slot="dropdown-menu-trigger"`, `data-popup-open`, and `data-pressed`
regardless of the opening method.
DropdownMenuPortal is also available for explicitly portaled native composition.

Checkbox and typed radio selections can be controlled by application state. The ordinary row
closes by default. Checkbox and radio rows remain open unless `close_on_click` is set.

### Press and drag

The pinned Base UI trigger toggles on primary mouse down. Waiting for the
ordinary Button click kept the popup closed until release and prevented drag
selection. A mouse or pen now proposes `TriggerPress` on press. Touch, keyboard
and accessibility activation retain the Button activation route.

Use `DropdownMenuEvents::new` and `event.cancel()` to veto an open or close
proposal. A trigger's authored click handler still runs when the click reaches
that trigger. It cannot undo an earlier press, and release never retries a
vetoed press. Rebinding the trigger retires its old press and arrow handlers.

Only an accepted opening with a live active trigger observes the release. After
200 ms, releasing on a command, checkbox or radio item sends a click through
that row's actual handlers, including in a nested popup. The row keeps its
normal close policy. Earlier releases over items, empty popup space, disabled
rows and the two-pixel trigger margin leave the menu open. Releasing outside
the hierarchy proposes `CancelOpen`. Closing or canceling clears the gesture.

Run `node reference/capture-dropdown-press.mjs` to refresh the browser evidence.
Run the Release DX12 `dropdown_menu` example with `SHADCN_CAPTURE=1` and
`SHADCN_DROPDOWN_PRESS=1` from the crate root to replay it and check the veto
and child command cases.

The [browser fixture](../tests/fixtures/dropdown-press-browser.json) records ten
release and toggle outcomes shared across twelve profiles. The
[Windows replay](../examples/dropdown_menu/press.rs) checks the expanded state
and event order in each profile. Nova and Vega each cover light and dark,
with modal menus in both directions and nonmodal menus in LTR. The pen route
has a unit test. Hardware pen input was outside this comparison.

### Row activation and selection

Dropdown Menu, Context Menu and Menubar use the same native row action. Reconfiguring
a row used to clear caller handlers and let the close action run ahead of later handlers.
Each row now owns just its navigation, hover and component action registrations.
The renderer runs the caller's `on_activated` handlers first in registration order.

- Call `prevent_component_action()` in an authored handler to skip the activation,
  selection and automatic close. `prevent_default()` leaves the menu action enabled.
- Return `ChangeDecision::Cancel` from a checkbox or radio change handler to decline
  the value. Explicit `close_on_click: Some(true)` still closes the menu. An ordinary
  command's `ChangeDecision::Cancel` continues to veto its close.
- Selecting the checked radio item again still proposes its value. The state write
  uses `set_if_changed` to avoid notifying observers of an unchanged selection.
- Set `DropdownMenuRadioState::disabled` to disable a group. Radio items combine this
  live flag with their own disabled flag and keep their place in arrow navigation.
  Replacing the group state detaches the old value and disabled sources together.

The physical row publishes the menu family's slot and the active `data-highlighted`,
`data-disabled`, `data-checked` or `data-unchecked` markers. Item variants and
insets use the recipe's values. An expanded submenu trigger retains `data-popup-open`
when focus moves into the child menu.

Run `node reference/capture-menu-actions.mjs` for the pinned browser interactions
and structural values. For the Windows regression, set `SHADCN_CAPTURE=1` and
`SHADCN_MENU_ACTIONS=1` and run the Release DX12 examples `dropdown_menu`, `context_menu`
and `menubar`. The scenarios cover a shared prefix, an unmatched space and activation
after the menu's search timeout.

## Keyboard search

Dropdown Menu, Context Menu, Menubar and their submenus use the pinned Base UI
`MenuRoot` search timeout of 500 ms after the most recent character. Select and
Combobox retain the Floating UI default of 750 ms. A new menu starts with an empty
prefix. Typing `show l` can move from **Show grid** to **Show labels** without
changing either checkbox. Space previously bypassed the menu matcher, which let
the renderer arm the focused command for key release. While a prefix is active,
the menu claims Space on keydown even if appending it leaves no match. After a
non-space miss or timeout, a fresh Space activates the focused item as usual.

The registered row order includes entries hidden by their own or an ancestor's
layout. Selecting the next registered index could therefore leave focus stuck.
Entry focus, Home, End, arrows and search now check visibility as they walk the
live collection. Wrapping visits each slot at most once. Disabled visible rows
remain searchable and focusable. Prefix search borrows labels from those same
rows, preserving slot identity across hidden entries without copying the list.

## Invariants

- Menu navigation follows committed native topology. Keyboard focus may reach a disabled row.
  Its pointer targets and activation are disabled independently of that focus capability.
  Ordinary rows do not participate in the window's sequential tab order.
- Logical submenu ownership determines Escape routing immediately. Waiting for a submenu's
  native focus scope let rapid ArrowRight and Escape dismiss the parent instead. Resolve the
  innermost open menu before applying the dismissal. Menu teardown waits for already queued
  descendant mutations because the native mutation phase removes parent hosts before visiting
  descendants. The current pending-mutation signal is window-wide.
- A source-modal menu blocks outside pointer input and locks the document's scroll. Tab and
  Shift+Tab still leave the popup in trigger-relative order. Nonmodal outside input dismisses
  the popup and reaches the outside target. Trigger and submenu geometry use projected bounds.
- A mounted menu receives outside presses while its rows are still being committed. Waiting
  for initial focus left a visible frame in which a modal press could activate the page
  underneath and leave the menu open. The mount callback now establishes dismissal immediately.
  Focus entry still waits for committed children. The native scenario presses outside on the
  first visible frame and verifies dismissal and focus in both modes.
- Reassigning a trigger releases its previous menu's arrow-key binding. The old callback used
  to survive on the retained button, letting one key reach two live menus. A dedicated event
  binding now owns navigation independently of caller handlers and the Button action.
- The scroll viewport measures the natural body once per changed geometry and clips to
  available height. Wheel input and keyboard focus reveal use the same fractional offset.
  Repositioning and hover do not rebuild the body. Focus, checked state and parent expansion
  independently drive the authored accent and indicator states.
- Shortcut tracking is authored as 0.1em. Native Text takes em values directly. Converting to
  pixels before calling it applied the font-size factor twice and clipped the shortcut text.
- A menu label names the nearest committed logical menu group, including radio groups and
  wrappers. An explicit `label_by` takes precedence. Previously, the native parts relied
  solely on manual label wiring, leaving the ordinary composition unnamed in Windows UI
  Automation. The link follows native attachment and is cleared when the label retires.

## Windows desktop acceptance

Run node reference/capture-dropdown-menu.mjs for the browser and build the dropdown_menu example
with cargo build --release --locked --features dx12 --example dropdown_menu. Run the native
example with SHADCN_CAPTURE=1. Set SHADCN_STYLE to nova or vega and SHADCN_MODE to light or dark.
For each theme run LTR modal, LTR nonmodal and RTL modal using SHADCN_DIRECTION and SHADCN_MODAL.
Run python tools/compare_dropdown_menu.py to check the focus sequence, state and role changes,
committed actions, bounds and shortcut ink. Use --freeze to retain the measured evidence and
the four paired screenshots.

The 12 DX12/Chromium desktop profiles compare 252 states and 2,256 bounds, with a maximum
geometry difference of 0.01172 logical px. The profiles cover Nova and Vega in both modes,
including LTR modal, LTR nonmodal and RTL modal menus. Four LTR modal profiles with native
Motion enabled also matched 84 settled states. The native automation waits for the entrance
geometry to settle before resolving a hover target, matching Chromium's locator behavior.
[Desktop evidence](dropdown-menu-native.json)

Run `node reference/capture-dropdown-menu-touch.mjs`,
`pwsh -File tools/capture_dropdown_menu_touch.ps1 -Executable <release-example> -CheckGroupLabel`,
and `python tools/compare_dropdown_menu.py --touch --freeze` for the touch evidence. The 12
configurations match 72 focus, checked and open-state readings through opening, disabled rows,
checkbox and radio selection, submenu entry and focus return. Each Windows test also reads
the automatic Editing group name through UI Automation. [Touch evidence](dropdown-menu-touch.json)

### Remaining differences

The pinned browser submenu reports duplicate close callbacks on item activation. The native
transaction emits one committed close. Scrollbar hover and pressed paint, other translucent and
accent recipes, frame-by-frame motion and other platforms remain outside this verification scope.

### Windows overflow scrollbar

Visible Chromium on Windows reserves a 15px classic scrollbar inside an overflowing menu.
Headless Chromium omits that gutter. The native scrollport reserves it on the right in LTR
and on the left in RTL. The popup's outer size still follows the trigger and placement.
Changing the height of the contents can add or remove the gutter without rebuilding the
popup or body. Thumb dragging, wheel input and keyboard reveal use the same vertical offset.
The classic rail keeps the current menu focus on pointer press so keyboard navigation continues
after a thumb drag.

Capture the visible browser with `node reference/capture-menu-scrollbar.mjs`. Build
`cargo build --release --locked --features dx12 --example menu_scrollbar` and run
`python tools/compare_menu_scrollbar.py --executable <release-example>` to compare the
short and overflowing menus in both directions and both Nova and Vega color modes.
The DX12 run matched 56 states in 16 configurations. It checked popup and row sizes, the
client's left and top insets, focus, Home and End, and content movement during a 40px thumb drag.
The drag difference stayed under 1.09 logical pixels. The sampled track and thumb colors matched
in all eight overflowing menus.

## Calculated positioning

`DropdownMenuProps::offsets` takes a live `State<PositionOffsets>` for both root menus
and submenus. A callback receives the actual positioner size and the candidate side,
alignment and anchor dimensions. See [calculated popup offsets](popover.md#calculated-position-offsets)
for an example.

Menus with calculated offsets take their scroll height limit from the same resolved
placement. This fixes the sizing mismatch that results from solving against the natural
body, which can be taller than the clipped positioner presented to the callback.
A height limit can require another measurement. The solver carries the candidate and
overflow history across that sizing pass so the result follows Floating UI's rect reset.
An anchor change, viewport change or replacement callback starts a new positioning pass.
The open menu retains its current popup and authored rows.

The pinned submenu positioner can fall back to the perpendicular axis when the first
two sides do not fit. The original DropdownMenuSub used the root dropdown collision
recipe, which disabled that fallback. All three native menu families now use the
submenu collision policy for their nested menus.

The browser fixture `reference/check-menu-offsets.mjs` compares dropdowns, submenus,
context menus and menubars in both directions. It records short, scrollable and
shortened menus after positioning settles.
