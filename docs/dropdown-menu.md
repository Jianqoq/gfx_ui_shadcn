# Dropdown Menu

The native menu implements the 15 exported parts from the pinned shadcn Base wrapper. It uses
the shared native popup lifecycle, anchored placement and Motion bindings. The pinned browser
reference uses Base UI Menu 1.6.0 and the generated Nova and Vega recipes.

## Composition

Configure a DropdownMenu with the window theme, DropdownMenuState and a typed popup body
factory. Place a DropdownMenuTrigger in the same window and pass the menu context. Use
DropdownMenuTrigger<Button> for the shadcn button recipe or another DialogAction for an
application-owned trigger. DropdownMenuContent exposes the real surface and a typed body.
DynChildren is available for runtime composition. Use DropdownMenuGroup and its label_by method
when the group has a label, and DropdownMenuShortcut for trailing shortcut text. Place a
DropdownMenuSub inside its parent popup and bind a DropdownMenuSubTrigger to its context.
Use DropdownMenuProps::submenu() for the source's Right, Start and -3px alignment defaults.
DropdownMenuPortal is also available for explicitly portaled native composition.

Checkbox and typed radio selections can be controlled by application state. The ordinary row
closes by default. Checkbox and radio rows remain open unless close_on_click is set. A rejected
change leaves the source value and the menu state available for the next input.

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
- The scroll viewport measures the natural body once per changed geometry and clips to
  available height. Wheel input and keyboard focus reveal use the same fractional offset.
  Repositioning and hover do not rebuild the body. Focus, checked state and parent expansion
  independently drive the authored accent and indicator states.
- Shortcut tracking is authored as 0.1em. Native Text takes em values directly. Converting to
  pixels before calling it applied the font-size factor twice and clipped the shortcut text.

## Verification

Run node reference/capture-dropdown-menu.mjs for the browser and build the dropdown_menu example
with cargo build --release --locked --features dx12 --example dropdown_menu. Run the native
example with SHADCN_CAPTURE=1. Set SHADCN_STYLE to nova or vega and SHADCN_MODE to light or dark.
For each theme run LTR modal, LTR nonmodal and RTL modal using SHADCN_DIRECTION and SHADCN_MODAL.
Run python tools/compare_dropdown_menu.py to check the focus sequence, state and role changes,
committed actions, bounds and shortcut ink. Use --freeze to retain the measured evidence and
the four paired screenshots.

The port remains in_progress. The current evidence covers the default settled recipes and
Windows pointer and keyboard interaction. The sample's browser submenu emits duplicate close
callbacks on item activation. The native transaction emits one committed close. Browser
scrollbar visuals, the non-default translucent and accent recipes, browser touch gestures,
automatic GroupLabel association and motion-frame comparisons remain outside the measured
surface. [Native and browser evidence](dropdown-menu-native.json)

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
