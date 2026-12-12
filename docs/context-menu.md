# Context Menu

The native component provides the 15 parts in the pinned shadcn Base Context Menu wrapper.
Menu rows, groups, shortcuts, selections and submenus reuse the native Dropdown Menu
implementation. Context Menu uses its own trigger, position policy, styles and modal focus
behavior. Windows also uses the native primary touch observer. The reference uses Base UI 1.6.0 and the generated Nova and Vega recipes.

## Composition

Configure ContextMenu with a theme, ContextMenuState and a typed content factory. The root
and one or more ContextMenuTrigger regions may be mounted anywhere in the same window.
Place the actual right-click target inside ContextMenuTrigger<W>, or use DynChildren for
runtime composition. Enable `focusable` to give a named region its own tab stop.
The Context Menu key and Shift+F10 also work on its focusable descendants when
the region has no tab stop. ContextMenuTrigger::open_at accepts
a programmatic point in logical window coordinates. The logical open value can be controlled
by the caller, and a change handler can cancel proposals.

ContextMenuContent exposes the native popup surface and typed body. Compose a ContextMenuSub
within it, then connect its ContextMenuSubTrigger to the submenu's context. ContextMenuState
also exposes a reactive disabled value. Checkbox and radio choices use the normal checkable
state and events. Use ContextMenuGroup::label_by and the real ContextMenuLabel to publish
a group name to accessibility. Use ContextMenuShortcut to show trailing shortcut text.
The shared [row activation and selection rules](dropdown-menu.md#row-activation-and-selection)
also apply to this menu. Use `ContextMenuRadioState::disabled` for a whole radio group.

## Invariants

- The keyboard shortcut belongs to the nearest enabled region on the focus route.
  The earlier raw keyboard handler ran only when the region itself had focus,
  so a button inside it could open the menu with a mouse but neither keyboard
  shortcut reached the region. The scoped fallback command preserves authored
  shortcuts. Disabling, rebinding or retiring the menu clears pending input.
  An independently retained region could keep a dead root's shortcut enabled
  and intercept the outer region's key. Both widget drop and native unmount
  now detach the old state subscription and disable that shortcut. The caller's
  disabled value stays unchanged.
- Keyboard invocation uses the focused control's visible border box. The native
  scene supplies the transformed position on demand, including scroll offsets.
  Round the edges, then take the integer midpoint. Escape returns focus to
  the original child. Focus changes before placement invalidate the request.
- The secondary release uses the nearest enabled region in the native hit ancestry. A real
  interactive child can still handle its normal click and retain its own keyboard focus.
  On Windows a right drag between regions opens at the release point. A right
  drag across already open rows moves focus without activating a command.
- The root owns the virtual anchor independently of the source region's lifetime. Mouse
  and keyboard use a point. Touch uses a 10 × 10 px anchor at the initial contact. The
  default placement is Right, Start, with a +4 px alignment offset at both levels. The root
  preserves the requested side, tries the opposite alignment when needed and shifts into
  the window. Submenus anchor to their real trigger row and use the popup collision policy.
- The active root isolates background semantics and traps Tab. Escape returns to the
  previous focus. A context invocation can originate on a focusable child of the region,
  so the region is not necessarily the correct return target.
- A secondary press that dismisses the root releases its input boundary immediately.
  Waiting for a new layout frame can block the matching release from reaching the next
  trigger. Controlled or canceled dismissals retain the scope while the menu is still open.
- A live Windows touch opens the menu after 500 ms. The hold allows movement of up to
  10 px in either axis from the initial contact and ends on release, cancellation or another
  finger joining. The opener claims the recognized contact so its promoted click leaves the
  open menu and its rows in their existing state. Normal taps continue through native
  pointer activation.
- Menu placement and row interactions share the retained native layout and Motion bindings.
  Focus, checked state and reanchoring do not reconstruct the committed menu body.
- The wrapper styles the submenu trigger while focused. Base publishes data-popup-open,
  which the Context wrapper does not match. Its trigger clears the accent as keyboard focus
  enters the submenu. The Dropdown wrapper explicitly styles data-popup-open.

## Verification

Run node reference/capture-context-menu.mjs for the browser and build the context_menu
example with cargo build --release --locked --features dx12 --example context_menu. Run
the native example with SHADCN_CAPTURE=1. Set SHADCN_STYLE to nova or vega, SHADCN_MODE
to light or dark and SHADCN_DIRECTION to ltr or rtl. Use SHADCN_ANIMATE=1 for a native
run with normal Motion enabled. Run python tools/compare_context_menu.py to compare the
settled focus sequence, effective change events, roles, states, bounds and shortcut ink.
Use `--freeze` to retain the summary and screenshots for submenus, window edges
and keyboard invocation from a child.
Run the same native example with `SHADCN_MENU_ACTIONS=1` to check a descendant's own
Shift+F10 binding and the menu key inside a region without its own tab stop.

## Windows desktop path

The Nova and Vega matrix covers light and dark, LTR and RTL, with 288 desktop states,
2,232 measured bounds and 24 screenshots. It compares focus trapping and return,
keyboard invocation on a translated child, disabled menus, cross-region right drags,
checked state, nested menus and edge collision. The browser can
emit a stale cancel-open callback after Escape. The comparison omits that callback once
its menu has already closed. [Native and browser evidence](context-menu-native.json)

Shift+F10 on the translated child in Nova light mode
([Windows](screenshots/native-context-menu-nova-light-child-shift-f10.png),
[Chromium](screenshots/browser-context-menu-nova-light-child-shift-f10.png)).

Build the example and run `pwsh -File tools/capture_context_menu_touch.ps1 -Executable`
with the path to the executable. The eight Windows profiles use Win32 touch input and
UI Automation to observe opening while the finger is still down, the settled anchor,
focus, release, ordinary checkbox activation and restoration of the previous focus on
Escape. The Chromium touch harness also compares early release and motion on both sides
of the threshold. [Windows touch receipt](context-menu-touch.json)

The original Windows path received a compatible right-button pair when the finger
released. The component now starts its deadline from the renderer's raw touch contact.
It claims the recognized gesture through that same contact, which scopes compatibility
click suppression to the latched press. The gesture timer uses the renderer's retained
owner callback, and the menu continues using its existing Motion binding.
[Win32 pointer-down delivery](https://learn.microsoft.com/en-us/windows/win32/inputmsg/wm-pointerdown)

## Remaining differences

The browser can open while two fingers are held. The Windows primary-touch observer
cancels a pending hold when a second finger joins. Chromium can release document focus
after touch-up. The Windows modal keeps its native focus scope for menu navigation.
Non-default style recipes, scrollbar appearance, macOS right-button drag selection, other
platforms and frame-by-frame motion remain outside this desktop comparison.

## Calculated positioning

`ContextMenuProps::offsets` uses the shared [calculated menu positioning](dropdown-menu.md#calculated-positioning).
The cursor collision policy applies to both anchor types and controls which alignment and
scroll height fit.
