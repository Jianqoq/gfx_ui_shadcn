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
DrawerTrigger and DrawerClose share the [action attribute binding](dialog.md#action-attributes)
so the Drawer slot, disabled state, and explicit render overrides resolve on one root.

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
- A drag updates the paint and hit-test transform and backdrop alpha without resizing the
  popup, rebuilding body children or recomputing the snap list. Mouse and pen use the
  native pointer path. Raw contact owns the Windows touch transaction, so capture loss
  or a second contact rebounds instead of committing a swipe through a promoted mouse
  release. Only a tracked drag consumes its compatibility click, keeping ordinary taps
  on the trigger and close part. Both paths settle and close through Motion. The shared
  lifecycle samples the current popup and backdrop independently when it reverses. A
  rejected swipe rebounds to the current stop. An accepted release keeps its sampled
  offset for the exit.
- When a touch starts over a scrollable descendant, the Drawer checks the nearest native
  viewport on each axis before moving. A gesture into available scroll space or along a
  scrollable cross-axis stays with the viewport for that contact, even after it reaches an
  edge. A dismissal-direction gesture at the matching edge stays with the Drawer. The primary
  contact and scroll sequence share that decision, so a diagonal swipe cannot move both
  surfaces. The edge test uses the signed inline scroll offset required by the pinned source.
- A nested Drawer publishes its frontmost height and swipe progress through logical
  ancestry. The parent tucks behind the child. Portal placement must invert the entire
  affine basis of its neutral owner. The former translation-only placement leaked the
  parent's scale into the foreground Drawer, including its painted text and pointer
  geometry. The regression covers scale and rotation under the same Portal entry point.
- The rear Drawer samples height, scale and resolved tuck displacement on the same 450 ms
  Motion timeline. Previously the height jumped at open and the reverse transform used a
  different height before the first frame. The rear keeps its own height measurement during
  the transition, then resumes normal sizing. A front Drawer leaves the stack on logical
  close while its portal finishes the exit. A live nested swipe applies its samples immediately.
- The rear popup applies the source's `brightness(0.95)` as a foreground filter over its
  paint and ordinary children. Previously only the theme's default fill was darkened. Brightness
  uses its own 450 ms Motion track, so a change to the frontmost height cannot restart it.
  The filter covers visible paint outside the rear popup's border box and preserves alpha.
  Backdrops and front portals use their own layers. An identity brightness adds no filter layer.
- DrawerDescription applies the source's `text-balance` using the shared prepared
  Text layout. Previously it inherited ordinary wrapping and could leave a short
  last line. The default recipe preserves authored wrap overrides, the source text,
  and the mounted node when the available width changes.

## Windows desktop acceptance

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
difference was one level. Twelve additional Motion-enabled runs matched 88 settled
states against the direct-manipulation baseline. The initially open native fixture
also accepted its Close action before any trigger interaction.

The description regression uses the pinned Chromium line breaks in Nova and Vega.
It covers the two balanced rows at a 260px width, a single row at 420px, the caller's
explicit ordinary-wrap override, and returning to the default on the same native part.
[Chromium description measurements](screenshots/drawer-description-balance.json)

`node reference/capture-drawer-stack-motion.mjs` samples the pinned browser's CSS motions
at 0, 45, 112.5, 225 and 450 ms for open and close in both styles and color modes. The
layout regression checks the rear height and scale at those times. Set
`SHADCN_CAPTURE=1`, `SHADCN_CASE=nested`, `SHADCN_MOTION=1` and `SHADCN_DRAWER_STACK_MOTION=1`
to check the transformed bounds after native window mounting. The native capture also
checks that the front portal remains present when the rear starts closing.
All 40 states across four DX12 windows matched the browser geometry within 0.013 logical px.
[Chromium stack measurements](screenshots/drawer-stack-motion-browser.json) ·
[Native stack measurements](screenshots/drawer-stack-motion-native.json)

Use `node reference/capture-drawer-stack-motion.mjs --paint` for the browser color reference.
Set `SHADCN_DRAWER_STACK_PAINT=1` alongside the native stack capture options to compare authored
rear fills, a visible authored swipe handle and the independent front portal against those pixels.
Synchronize both panels during the pixel capture so the exiting front panel cannot cover the
rear probes. All 84 samples across four DX12 windows matched within one RGB channel value.
[Chromium color measurements](screenshots/drawer-stack-paint-browser.json) ·
[Native color measurements](screenshots/drawer-stack-paint-native.json)

Run `node reference/capture-drawer-touch.mjs`, then
`pwsh -File tools/capture_drawer_touch.ps1 -Executable <release-example>` and
`python tools/compare_drawer.py --touch` for the raw-touch comparison. Each fixture
checks the physical drag before lifting the contact. The 24 profiles compare 96
states covering all directions, short-drag rebound, sequential snaps, nested
dismissal, focus return and ordinary trigger and close taps. Four Windows cases
also check that a second contact cancels a swipe while the contacts are still held.
The [touch receipt](drawer-touch.json) identifies the Windows executable and captured states.

For a Drawer containing a Scroll Area, run `node reference/capture-drawer-scroll-touch.mjs`,
then `pwsh -File tools/capture_drawer_scroll_touch.ps1 -Executable <drawer_scroll_touch-example>`
and `python tools/compare_drawer_scroll_touch.py`. The comparison measures the held popup
and content separately. The old implementation moved both surfaces during an interior scroll
and consumed a horizontal scroll while also shifting the Drawer vertically. The matrix also
covers reaching an edge mid-gesture, a horizontal-only viewport, a diagonal dismissal swipe,
all four Drawer directions, and the pinned source's RTL edge behavior.
Eight of the twelve cases diverged before arbitration. All twelve then matched Chromium
exactly in held popup travel, content travel and open state after release.
[Chromium touch trace](drawer-scroll-touch-browser.json) ·
[Windows DX12 touch trace](drawer-scroll-touch-native.json)

| Scene | Native | Chromium |
| --- | --- | --- |
| Nova light, bottom | [Native](screenshots/native-drawer-nova-light-down-open.png) | [Browser](screenshots/browser-drawer-nova-light-down-open.png) |
| Nova light, nested | [Native](screenshots/native-drawer-nova-light-nested-nested.png) | [Browser](screenshots/browser-drawer-nova-light-nested-nested.png) |
| Vega dark, snapped | [Native](screenshots/native-drawer-vega-dark-snap-snap.png) | [Browser](screenshots/browser-drawer-vega-dark-snap-snap.png) |

### Remaining differences

System pinch handling, virtual-keyboard insets, other platforms
and timing checks for additional animation paths remain open. Windows cancels the primary swipe
when another finger arrives. Pinned Base yields overlapping touch scrolling and
pinch to the browser. Inter glyph rasterization differs by platform.
