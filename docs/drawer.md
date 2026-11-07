# Native Drawer

Drawer exposes the eleven parts from the pinned Base registry. Install the source with
`cargo gfx-ui-shadcn add drawer`. The installer includes Dialog's native lifecycle and the
core Motion bindings. Open the interactive sample with
`cargo run --release --features dx12 --example drawer` on Windows.

## Configuration

Configure a Drawer root with a native content factory and a DrawerState. The same context
wires a DrawerTrigger or DrawerClose to a custom native action host, for example
`DrawerTrigger<Button>`. A DrawerHeader, DrawerFooter and DrawerContent accept typed native
children. DrawerContent also supports a retained dynamic child list.

```rust
use gfx_ui_shadcn::drawer::{
    DrawerContent, DrawerEvents, DrawerProps, DrawerSnapPoint, DrawerState, DrawerTitle,
};

let state = DrawerState::new(false);
let stops = [DrawerSnapPoint::Fraction(0.3), DrawerSnapPoint::Fraction(1.0)];
drawer.configure(
    ctx,
    &theme,
    &state,
    DrawerProps {
        snap_points: &stops,
        show_swipe_handle: true,
        ..Default::default()
    },
    DrawerEvents::default(),
    |content: &mut Box<DrawerContent<DrawerTitle>>, ctx, context| {
        let theme = context.theme()?;
        content.children_mut().configure(ctx, &theme, "Replay settings", context)
    },
)?;
```

Use DrawerState::controlled to publish logical open state from the application. Pass a
StateCell in DrawerProps::snap_point to control the current stop separately. None in that
cell represents a fully revealed popup. A length expressed in rem uses the reference's
16px root. A direction and list of stops can change on the existing widget through their
sources. DrawerContext::exclude_swipe lets a custom editor or scroll surface keep its own
pointer transaction. Drawer trigger and close hosts register that exclusion automatically.

## Implementation invariants

- Dialog handles modal isolation, popup focus, Escape, outside press, trigger payload,
  focus return and the lifetime of the content factory. Drawer retains its own direction,
  stop selection, gesture and ancestor stack. Its initial focus is the popup. Pressing
  the swipe handle also focuses that popup without drawing a keyboard focus indicator.
  Non-modal Drawers close on committed outside focus, while the outside action still
  receives its click. The separate outside-click scope covers presses that do not
  transfer focus. A modal Drawer consumes the backdrop press.
- Resolve the stops against the viewport and measured popup. Merge clamped positions
  within one pixel with the last authored stop winning. Sequential releases use distance
  and the adjacent stop rule. Other releases use velocity projection. A list without
  applicable stops uses the distance threshold. A superseding
  controlled publication or a veto wins over the old snap proposal.
- A mouse move updates a paint and hit-test transform and the backdrop alpha. It does not
  resize the popup, rebuild body children or compute the snap list. Settle and close
  use the existing Motion engine. The shared lifecycle samples the current popup and
  backdrop independently when it reverses. A rejected swipe rebounds to the current
  stop and a release that is accepted keeps its sampled offset for the exit.
- A nested Drawer publishes its frontmost height and swipe progress through logical
  ancestry. The parent tucks behind the child. Portal placement must invert the entire
  affine basis of its neutral owner. The former translation-only placement leaked the
  parent's scale into the foreground Drawer, including its painted text and pointer
  geometry. The regression covers scale and rotation under the same Portal entry point.

## Windows and Chromium evidence

Run `node reference/capture-drawer.mjs` for the pinned reference. Build the native example
with DX12 and set SHADCN_CAPTURE=1. SHADCN_STYLE accepts nova or vega, SHADCN_MODE accepts
light or dark and SHADCN_CASE selects down, up, left, right, trap, snap or nested.
Run the captures sequentially, then run `python tools/compare_drawer.py --document`.
The comparison checks actual native pointer travel, snap and close transactions, focus,
labels, matching geometry and sampled colors. Set SHADCN_MOTION=1 to exercise the native
Motion path with the same real input sequence. The native-only initial-open case
checks focus and the Close action when the window starts with the Drawer open.

The comparison covered 28 scenes and 196 states. Across 1,232 measured bounds the
largest difference was 0.008789 logical px. The largest sampled RGB channel
difference was one level.

| Scene | Native | Chromium |
| --- | --- | --- |
| Nova light, bottom | [Native](screenshots/native-drawer-nova-light-down-open.png) | [Browser](screenshots/browser-drawer-nova-light-down-open.png) |
| Nova light, nested | [Native](screenshots/native-drawer-nova-light-nested-nested.png) | [Browser](screenshots/browser-drawer-nova-light-nested-nested.png) |
| Vega dark, snapped | [Native](screenshots/native-drawer-vega-dark-snap-snap.png) | [Browser](screenshots/browser-drawer-vega-dark-snap-snap.png) |

The pinned native input path uses a mouse transaction. Touch scroll handoff, pinch,
virtual-keyboard inset changes, other platforms and per-frame animation comparison
remain open. Native description wraps at ordinary text boundaries. The browser also
balances wrapped lines. The nested rear surface approximates brightness on its fill
and uses a discrete height change. A full subtree filter and intermediate height
comparison remain open.
