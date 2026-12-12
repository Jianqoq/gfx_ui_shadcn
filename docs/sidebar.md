# Native Sidebar

All 24 pinned exports have native counterparts, including the logical `use_sidebar` hook.
The source installer copies the Sidebar parts and their required dependencies with
`cargo gfx-ui-shadcn add sidebar`.

- `SidebarProvider` owns two independent open values. Desktop can use an external
  `StateCell<bool>` and an `on_open_change` callback. The host can persist desktop proposals
  with `on_persist_desktop` and feed a saved value through `default_open`. Mobile open state
  stays in memory. Ctrl+B or Command+B switches the current branch.
- `Sidebar::configure` receives a typed body factory. The native sidebar retains the desktop
  body through icon and offcanvas transitions. Crossing the 768 px boundary replaces the
  presentation branch and preserves both disclosure values. Fixed inline presentation uses
  the same body through a resize. Its parent determines the available height.
- Desktop gap, panel width, and offcanvas travel share a linear 200 ms Motion track.
  The fixed surface and its rail use window coordinates. Their viewport carriers are
  pointer-inert so the ordinary workspace and the actual panel controls both receive input.
- Sidebar content uses a zero flex basis and a clipped native scroll viewport with hidden bars.
  The header and footer retain their intrinsic heights. The icon presentation gates user
  scrolling and hides submenu and accessory actions.
- SidebarInput adds the light-theme background in the shared Input palette, where the
  dark and disabled rules can take precedence.
- Menu item padding and accessory alignment follow the mounted sibling order. Menu actions
  can reveal on row hover, focus within, or expansion. Menu buttons use one native action
  root for custom typed content, focus, activation, tooltips, and popup composition.
- The pinned install transform gives the directional Sheet width rule higher specificity
  than Sidebar's nominal width. On a 620 px viewport the rendered sidebar is 465 px wide.
  At the 640 px Sheet breakpoint the 384 px cap takes effect. The native mobile sheet reuses
  the modal focus scope, Escape, focus return, and semantic title and description.

## Verification

Run `node reference/capture-sidebar.mjs` for the pinned Chromium fixture. Run the DX12
Sidebar example with `SHADCN_CAPTURE=1`. Select `SHADCN_STYLE` from nova and vega,
`SHADCN_MODE` from light and dark, and `SHADCN_CASE` from icon, floating, inset, offcanvas,
and inline. Run `python tools/compare_sidebar.py` for the default instant captures.
With `SHADCN_MOTION=1`, use `python tools/compare_sidebar.py --motion`. Only the native
animated files have the `-motion` suffix. The comparator now selects them explicitly
and verifies the recorded key so a previous instant capture cannot stand in for an
animated run. Both modes compare settled states against the same Chromium reference.
Use `--document` with the full instant set to refresh the
[tracked measurements](../tests/fixtures/sidebar-comparison.json).

Comparing only the intersection of recorded parts used to hide missing controls.
The checker now requires the same measured parts in every phase, excluding the
background workspace, its trigger and the outside control while the modal Sheet
hides them from native accessibility. `python tools/test_compare_sidebar.py` covers
report selection and missing foreground controls.

The comparison covers 20 scenes and 236 settled states. Across 3,256 measured bounds
the largest difference was 0.011719 logical px.

| Scene | Native | Chromium |
| --- | --- | --- |
| Nova light, desktop | [Native](screenshots/native-sidebar-nova-light-icon-expanded.png) | [Chromium](screenshots/browser-sidebar-nova-light-icon-expanded.png) |
| Nova light, mobile Sheet | [Native](screenshots/native-sidebar-nova-light-icon-mobile.png) | [Chromium](screenshots/browser-sidebar-nova-light-icon-mobile.png) |
| Vega dark, floating icon | [Native](screenshots/native-sidebar-vega-dark-floating-collapsed.png) | [Chromium](screenshots/browser-sidebar-vega-dark-floating-collapsed.png) |

## Windows desktop acceptance

The current DX12 build passed 44 real windows. Twenty used regular Motion, twenty
used instant motion, and four exercised click-through from native Labels in both
recipes and color modes. Regular and instant motion each match all 236 settled
Chromium states and 3,256 layout rectangles. The maximum geometry difference in
either mode is 0.011719 logical px. The current Chromium and native runs agree on
all 40 Label clicks. All 112 sampled interior, panel and backdrop colors are
within one RGB unit.

The standard interaction matrix exercises menu actions and wheel scrolling,
icon and offcanvas collapse, mobile modal accessibility, width caps, Escape
focus return and independent desktop/mobile state through a live resize. Desktop
keyboard shortcuts and restored mobile disclosure states use the same control
paths as ordinary usage.

[Current evidence](screenshots/sidebar-windows/evidence.json) ·
[Native mobile-width Sidebar](screenshots/sidebar-windows/native-sidebar-mobile.png) ·
[Chromium mobile-width Sidebar](screenshots/sidebar-windows/browser-sidebar-mobile.png)

## Further parity coverage

Browser-style `className` composition, the Rail's browser title tooltip, touch
gestures, cross-platform capture, extremely narrow label truncation and
per-frame pixel comparisons remain open.

## Standalone Label association

A wrapping or explicit Label can name and activate the native group and menu
buttons. Group and menu actions inherit disabled FieldSet availability.
The trigger uses its source caption as a content fallback. Use
`SidebarRail::button_mut().id()` for an explicit target on the mounted rail.
[Source and native behavior](label.md#sidebar-buttons)

MenuButton and MenuSubButton accept an explicit `accessible_name` independently
of their visible text. The primary button's native source kind follows its
rendered button or link configuration. An enclosing or explicitly targeted
standalone Label supplies the button's name and click behavior. Links use
their own content or explicit name, regardless of a caption's target.
