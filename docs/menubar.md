# Menubar

The native Menubar exposes all 16 parts from the pinned shadcn Base wrapper. Configure a
Menubar with a theme, MenubarState and accessible name. Put the menu roots and their real
triggers in the bar's body. Each MenubarMenu owns a typed content factory and accepts its
own controlled or uncontrolled MenubarMenuState. MenubarTrigger accepts the default
MenubarButton or an application-owned DialogAction. Use a MenubarSub inside a popup and
DropdownMenuProps::submenu() for the source's nested position defaults.

The pinned wrapper uses a horizontal layout recipe. An authored vertical layout sets its
native body to a column and its outer height to automatic. MenubarState.orientation drives
accessibility and keys independently of the authored layout. A DirectionProvider selects
the logical key direction. MenubarProps.layout_direction selects visual order.

## Invariants

- The bar exposes the native MenuBar role with an orientation. The trigger is a named menu
  item with live expansion and availability. Only one available trigger participates in
  the sequential focus order. Directional navigation uses committed layout child order,
  skips hidden and disabled members, and respects loop_focus.
- Keyboard and pointer hand-offs propose opening the next menu before closing the previous
  menu. Closing the previous menu uses SiblingOpen and happens only after the next open value
  commits. A canceled or uncommitted controlled proposal leaves the previous menu active.
- The default modal scope passes input through to peer triggers. Its outside press closes
  the popup and consumes that press. A nonmodal bar also lets the outside target receive it.
  Tab leaves the bar's roving stop, Escape restores the trigger and nested Escape first
  returns to the child menu's trigger.
- The first primary press opens. A second press on the same open trigger closes on release.
  The 200 ms native press-drag gesture uses the ordinary item activation path. This preserves
  per-row cancellation and close behavior. A release outside the bar and menus cancels.
- Root width uses the trigger width and the source's 144 px floor. Submenus use an intrinsic
  width with a 128 px floor. Menubar checkbox and radio marks are leading, and the group label
  uses the regular menu text size.
- The default installed recipe is opaque. The optional translucent setting uses a 70% popover
  fill and a rounded background sample with Gaussian blur and saturation, in that order.
  Foreground contents remain sharp. Its CSS disables menu animation. Default menu transitions
  use the shared native Motion path.

## Verification

Run node reference/capture-menubar.mjs for the browser and build the menubar example with
cargo build --release --locked --features dx12 --example menubar. Run the native example with
SHADCN_CAPTURE=1, SHADCN_STYLE set to nova or vega, and SHADCN_MODE set to light or dark.
Use the SHADCN_DIRECTION, SHADCN_ORIENTATION, SHADCN_MODAL and SHADCN_TRANSLUCENT inputs
for the tested cases. Run python tools/compare_menubar.py to compare roles, focus, state
transitions, bounds, and paired screenshots. Use --freeze to retain the evidence.

The port remains in_progress. The 20 Windows scenarios cover 560 states across mouse and
keyboard input, horizontal RTL, a vertical bar with no wrap, modal and nonmodal outside
behavior, and the optional translucent recipe. The comparison filters the browser's redundant
close notification from an already-closed popup during a sibling transition.

The translucent samples now differ by at most 12 levels per 8-bit channel. Across the sampled
background edge inside the canvas, both renderers change by one level. Near the window
edge, the native blur retains an 11 to 12 level step. Its Gaussian kernel uses transparent
taps outside the physical canvas. The CSS draft specifies a mirrored boundary. [Filter Effects
Level 2](https://drafts.csswg.org/filter-effects-2/#BackdropFilterProperty)

Window-edge sampling, inverted palette variants, touch, non-Windows behavior, scrollbar
visuals and motion-frame fidelity still need parity work. [Native and browser
evidence](menubar-native.json)

## Calculated positioning

Pass a `State<PositionOffsets>` as `MenubarMenuProps::menu.offsets` to calculate offsets
from the actual menu and trigger size. See [calculated menu positioning](dropdown-menu.md#calculated-positioning)
for the shared scroll height behavior. Submenus use the same callbacks on their own
`DropdownMenuProps`.
