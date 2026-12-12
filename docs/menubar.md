# Menubar

The native Menubar exposes all 16 parts from the pinned shadcn Base wrapper. Configure a
Menubar with a theme, MenubarState and accessible name. Put the menu roots and their real
triggers in the bar's body. Each MenubarMenu owns a typed content factory and accepts its
own controlled or uncontrolled MenubarMenuState. MenubarTrigger accepts the default
MenubarButton or an application-owned DialogAction. Use a MenubarSub inside a popup and
DropdownMenuProps::submenu() for the source's nested position defaults.

The Windows desktop comparison uses DX12 with mouse and keyboard. It includes deferred popup
entry and keyboard handoff under a stationary pointer.

The pinned wrapper uses a horizontal layout recipe. An authored vertical layout sets its
native body to a column and its outer height to automatic. MenubarState.orientation drives
accessibility and keys independently of the authored layout. A DirectionProvider selects
the logical key direction. MenubarProps.layout_direction selects visual order.

## Invariants

- The bar exposes the native MenuBar role with an orientation. The trigger is a named menu
  item with live expansion and availability. Only one available trigger participates in
  the sequential focus order. Directional navigation uses committed layout child order,
  skips hidden and disabled members, and respects loop_focus.
- Reconfiguring a trigger keeps its application callbacks and its place in the Tab order
  while it remains available in the same bar. Previously a widget-wide event reset removed
  the caller's handlers, and unregistering the old menu moved the Tab stop to the first
  item. The trigger now replaces only its own input handlers and restores the eligible
  stop without opening a menu. The default button tracks hover once for its lifetime.
- The actual bar root exposes `data-slot="menubar"`, `data-orientation`, `data-modal`, and
  `data-has-submenu-open`. The actual trigger exposes `data-slot="menubar-trigger"`,
  `data-popup-open`, `data-pressed`, and `data-disabled`. Boolean markers are empty strings
  when present. The pressed marker follows the trigger's open menu.
- Keyboard and pointer hand-offs propose opening the next menu before closing the previous
  menu. Closing the previous menu uses SiblingOpen and happens only after the next open value
  commits. A canceled or uncommitted controlled proposal leaves the previous menu active.
  Pointer transfer follows mouse movement. A new hit test under a stationary pointer may
  update hover paint while leaving the menu opened from the keyboard active.
- The default modal bar owns one pointer boundary from the first opening until the last
  closing. Giving each popup its own boundary invalidated a held press when the pointer
  crossed to a sibling menu. The individual popup still controls focus and dismissal.
  Its outside press closes the popup and consumes that press. A nonmodal bar also lets
  the outside target receive it.
  Tab leaves the bar's roving stop, Escape restores the trigger and nested Escape first
  returns to the child menu's trigger.
- A forward arrow opens the current row's submenu if it has one. At a leaf in a horizontal
  bar, it advances to the next top-level menu. Previously the nested popup discarded that
  key. The bar's active trigger supplies the navigation origin because the immediate parent
  row is inside the popup. A backward arrow still returns to that row.
- The first primary press opens. A second press on the same open trigger closes on release.
  The 200 ms press-drag gesture activates commands, checkboxes and radio items on release.
  Only submenu triggers have their own opening gesture. Restricting release to ordinary
  commands previously dropped checkbox and radio gestures. The release uses the same
  [row activation and selection rules](dropdown-menu.md#row-activation-and-selection)
  as a click. Programmatic activation previously bypassed the destination's pointer click
  handler. The bar now observes the opening press through sibling handoffs and requests
  one click on the release hit. Cancellation, removal of the initiating trigger, or closing
  the bar disarms the observer. A release outside the bar and menus cancels.
- Root width uses the trigger width and the source's 144 px floor. Submenus use an intrinsic
  width with a 128 px floor. Menubar checkbox and radio marks are leading, and the group label
  uses the regular menu text size.
- The default installed recipe is opaque. The optional translucent setting uses a 70% popover
  fill and a rounded background sample with Gaussian blur and saturation, in that order.
  Foreground contents remain sharp. Its CSS disables menu animation. Default menu transitions
  use the shared native Motion path.
- Entry slides eight logical pixels toward the resolved placement while fading and scaling over
  100 ms. Exit fades and scales from the same anchor without a translation track. Previously
  the shared anchored transform applied the side offset whenever opacity dropped below one.
  Menubar now supplies its logical open state to that transform. Its fade, scale, focus and
  mount lifecycle still use the existing Motion timeline.

## Popup palettes

Pass the surrounding application Theme to Menubar and MenubarTrigger, and pass a dark Theme to
MenubarMenu and the parts built inside its content factory to use the inverted palette. Share
the style, radius and Motion policy between the themes. `MenubarState::translucent` also works
with a dark popup Theme. The pinned installer applies its dark theme to each portaled popup
while leaving the surrounding menu bar in its original theme.
[Pinned installer](https://github.com/shadcn-ui/ui/blob/24a16429815cc4d691f38b49d0f4ffc11a9daef4/packages/registry/src/transformers/transform-menu.ts)

## Verification

Run node reference/capture-menubar.mjs for the browser and build the menubar example with
cargo build --release --locked --features dx12 --example menubar. Run the native example with
SHADCN_CAPTURE=1, SHADCN_STYLE set to nova or vega, and SHADCN_MODE set to light or dark.
Use SHADCN_DIRECTION, SHADCN_ORIENTATION, SHADCN_MODAL, SHADCN_TRANSLUCENT and
SHADCN_INVERTED for the tested cases. Run `python tools/compare_menubar.py` to compare roles,
focus, state transitions, bounds, and paired screenshots. Use `--freeze` to retain the evidence.

The 28 Windows scenarios cover 784 settled states and 8,524 part rectangles. They cover mouse
and keyboard input, horizontal RTL, a vertical bar with no wrap, modal and nonmodal outside
behavior, and the four popup palettes. The comparison filters the browser's redundant close
notification from an already-closed popup during a sibling transition. The reference waits for
one reopening click to mount the popup before measuring focus. A fallback second click could
race the mount and close the menu before that measurement.

The bar and trigger previously omitted their source data, so a selector could miss a menu whose
semantic state was already correct. Native data providers now publish the effective orientation,
modality, availability, and logical open state on the same nodes. A sibling handoff keeps the
bar marker present and moves the trigger markers to the new owner. The regression originally
failed on the missing root slot and exercises open, handoff, close, and live disabled and
orientation changes. The pinned Chromium fixture confirmed the attribute values for modal LTR,
nonmodal RTL, and vertical layouts.

### Reconfiguration and drag selection

Run `node reference/capture-menubar.mjs --actions` and the native example with
`SHADCN_CAPTURE=1` and `SHADCN_MENU_ACTIONS=1` for both styles, modes and horizontal
directions. The browser changes Edit's label on focus and checks the single Tab stop.
Native tests reconfigure an available or disabled trigger and check its Tab position.
The native window also reassigns File from a previous menu and checks that the old
action stays retired while application key, press and click callbacks run once each.
Both paths navigate from File through Export and CSV to Edit, restore focus with Escape,
drag to Open, and drag from File across to Edit's Grid checkbox. The native example
counts the raw row click and command separately to detect a missing or duplicate dispatch.

### Popup entry and keyboard handoff

The first keyboard-open capture previously left focus on File with a 136.8px popup, compared
with Chrome's Open item and 144px popup. The trace showed that the Dialog mount hook had run
while body mutations were pending. The queue drained before recording, which consumed the redraw
signal with entry still deferred. Dialog now schedules a coalesced follow-up frame so its
preparation can transfer focus and start the existing transition as soon as the children commit.

Closing a sibling popup can expose its trigger to the stationary cursor. The native hit test
emits a hover change for painting in that situation. Menubar opens the hovered sibling in
response to mouse movement, preserving the result of the preceding keyboard switch. The DX12
replay asserts the focused item after the first ArrowDown and the active popup after the
horizontal direction key with the pointer still over the previous trigger.

For intermediate frames, run `node reference/capture-menubar.mjs --motion`, then run the native
example with `SHADCN_MENUBAR_MOTION=1` in each of the four style and theme combinations. Pass
the example executable to `python tools/compare_menubar.py --motion <executable>` to check the
same entry and exit times. The browser and the native app seek their existing animations. All
40 popup boxes at the sampled times agreed to within 0.00005 px, and both popups retired when
exit completed. [Motion receipt](menubar-motion-native.json)

The translucent samples now differ by at most 12 levels per 8-bit channel. Across the sampled
background edge inside the canvas, both renderers change by one level. Near the window
edge, the native blur retains an 11 to 12 level step. Its Gaussian kernel uses transparent
taps outside the physical canvas. The CSS draft specifies a mirrored boundary. [Filter Effects
Level 2](https://drafts.csswg.org/filter-effects-2/#BackdropFilterProperty)

The window-edge blur difference, native scrollbar visuals, full text raster equivalence,
touch and non-Windows behavior remain outside this acceptance. [Native and browser
evidence](menubar-native.json)

[Native light window with dark popups](screenshots/native-menubar-nova-light-inverted-submenu.png) ·
[Official light window with dark popups](screenshots/browser-menubar-nova-light-inverted-submenu.png)

## Calculated positioning

Pass a `State<PositionOffsets>` as `MenubarMenuProps::menu.offsets` to calculate offsets
from the actual menu and trigger size. See [calculated menu positioning](dropdown-menu.md#calculated-positioning)
for the shared scroll height behavior. Submenus use the same callbacks on their own
`DropdownMenuProps`.
