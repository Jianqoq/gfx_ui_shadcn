# Context Menu

The native component provides the 15 parts in the pinned shadcn Base Context Menu wrapper.
Menu rows, groups, shortcuts, selections and submenus reuse the native Dropdown Menu
implementation. Context Menu uses its own trigger, position policy, styles and modal focus
behavior. The reference uses Base UI 1.6.0 and the generated Nova and Vega recipes.

## Composition

Configure ContextMenu with a theme, ContextMenuState and a typed content factory. The root
and one or more ContextMenuTrigger regions may be mounted anywhere in the same window.
Place the actual right-click target inside ContextMenuTrigger<W>, or use DynChildren for
runtime composition. Enable focusable on an appropriately named region to give it a tab
stop and support the Context Menu key and Shift+F10. ContextMenuTrigger::open_at accepts
a programmatic point in logical window coordinates. The logical open value can be controlled
by the caller, and a change handler can cancel proposals.

ContextMenuContent exposes the native popup surface and typed body. Compose a ContextMenuSub
within it, then connect its ContextMenuSubTrigger to the submenu's context. ContextMenuState
also exposes a reactive disabled value. Checkbox and radio choices use the normal checkable
state and events. Use ContextMenuGroup::label_by and the real ContextMenuLabel to publish
a group name to accessibility. Use ContextMenuShortcut to show trailing shortcut text.

## Invariants

- The secondary release uses the nearest enabled region in the native hit ancestry. A real
  interactive child can still handle its normal click and retain its own keyboard focus.
- The root owns the virtual point independently of the source region's lifetime. The
  standard offset is Right, Start, +4px on the alignment axis for both levels. The root
  preserves the requested side, tries the opposite alignment when needed and shifts into
  the window. Submenus anchor to their real trigger row and use the popup collision policy.
- The active root isolates background semantics and traps Tab. Escape returns to the
  previous focus. A context invocation can originate on a focusable child of the region,
  so the region is not necessarily the correct return target.
- A secondary press that dismisses the root releases its input boundary immediately.
  Waiting for a new layout frame can block the matching release from reaching the next
  trigger. Controlled or canceled dismissals retain the scope while the menu is still open.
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
Use --freeze to retain the summary and screenshots for the submenu and window edge states.

The port is in_progress. The evidence covers Windows mouse and keyboard behavior in the
default Nova and Vega recipes. Browser touch testing documents the long-press delay,
release and movement threshold. The pinned native renderer does not expose the touch
input needed to implement that gesture. Non-default style recipes, scrollbar appearance,
right-button drag selection, other platforms and frame-by-frame motion still need parity
work. The browser can emit a stale cancel-open callback after Escape. The comparison omits
that callback when the menu has already closed.
[Native and browser evidence](context-menu-native.json)

## Calculated positioning

`ContextMenuProps::offsets` uses the shared [calculated menu positioning](dropdown-menu.md#calculated-positioning).
The cursor is a virtual anchor with width and height zero. Its cursor-specific collision
policy still controls which alignment and scroll height can fit.
