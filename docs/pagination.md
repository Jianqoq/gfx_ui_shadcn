# Pagination

Use `Pagination`, `PaginationContent`, `PaginationItem`, `PaginationLink`,
`PaginationPrevious`, `PaginationNext` and `PaginationEllipsis` from `pagination`.
The first three expose `root: DynChildren`, allowing an external application to compose its own
page sequence, add/remove pages, or retain an existing subtree. Dynamic insertion follows gfx_ui's
queued safe-phase mutation protocol; a queued reservation is not a committed child.

Configure numbered links with `PaginationLinkProps { label: "2", is_active: Some(&active),
..Default::default() }` and `ButtonEvents` for application navigation. Link size defaults to Icon. Previous
and Next default to Default and accept custom
`text`. `ButtonSize` includes all eight official sizes. The caller controls the active page and
can update it without replacing the focus owner.

The navigation landmark defaults to the accessible name `pagination`; provide another name to
`Pagination::configure` for multiple independent paginations. Current-page state is published with
`aria-current=page` semantics rather than selection. Previous/Next always retain their full
accessible names even below the default 640px window breakpoint. Supply `compact` explicitly for
an application-controlled compact presentation. Pagination content and link surfaces inherit
authored visual direction from `LayoutDirectionProvider`. The optional `rtl` cell supplies a
local visual override.

Run the retained native acceptance window with `SHADCN_CAPTURE=1 cargo run --release --features
dx12 --example pagination`, repeat with `SHADCN_STYLE=vega`, then run `node
reference/capture-pagination.mjs` and `node reference/compare-pagination.mjs`. `reference/capture.mjs`
also includes Pagination in its complete browser run. Native windows and browser fixtures use the
same bundled Inter asset. No React/browser runtime is shipped by the crate.

## Constrained width and page labels

The navigation landmark fills its parent by default. Both inline margins are
automatic, so a caller can set a narrower width and keep the whole navigation
region centered. The former implementation only centered the list inside the
landmark. It also rewrote the width when the accessible name changed. Static
layout defaults now apply once at initialization. Changing the name preserves
the caller's width, margins and alignment.

Literal page labels use the same inline whitespace rules as Previous and Next.
Passing the raw string to Button used to let tabs and line breaks affect both
measurement and the fallback accessible name. The shared link configuration
now collapses HTML spaces before either operation. Nonbreaking spaces survive,
and an explicit accessible name remains independent of the visible label.
Custom widget children continue to supply their own content.

The Result ranges example places a 240px landmark in each panel. The comparison
checks it and its three buttons at 1040, 600 and 640px, before and after the
current page changes. It reads the range names from Chromium's accessibility
tree and checks the native owners and authored child captions separately.
Across Nova and Vega the 26 original measurements and 48 range measurements
matched within 0.009766 logical pixels. A separate Windows UI Automation check
matched the names and Button roles of 28 controls, including the child-named
button and all three range labels in each palette.

| Window | Windows DX12 | Chrome |
| --- | --- | --- |
| Nova at 1040px | [Native](screenshots/native-pagination.png) | [Official](screenshots/browser-pagination.png) |
| Vega at 600px | [Native](screenshots/native-pagination-narrow-vega.png) | [Official](screenshots/browser-pagination-narrow-vega.png) |

## Source element identity

PaginationLink, PaginationPrevious and PaginationNext keep the source anchor tag.
The native root publishes `pagination-link` and the caller's live `data-active` declaration.
Its accessible role is Button, matching Base UI's explicit `role="button"`. The previous
implementation accidentally enabled native form-button behavior. A disabled FieldSet could
block Pagination and a native Label could treat its anchor as a control. Pagination now uses
nonnative Button availability on the same source anchor. An explicitly disabled Pagination
control skips sequential focus, retains programmatic focus and blocks activation.

`PaginationDestination::Application` sends Enter and pointer activation to the application's
`ButtonEvents`. `PaginationDestination::Placeholder` keeps normal focus and pointer clicks,
matching an `<a>` without `href`. To publish a destination, pass `PaginationDestination::Link`
with a `ButtonRenderLink` providing the href and host navigation callback. A pointer click or
Enter runs the supplied handler before the navigation default. The handler can cancel that
default using `event.prevent_default()`. Reconfiguring the destination retires the old URL
and default on the retained root. Space leaves all three modes without activation.

Use `PaginationLinkRender<W>` for authored content. The caller's root supplies its retained
children as direct items of the Button layout and may derive the accessible name from them.
Its typed props accept live `data-*` overrides and an explicit current-page state independent
of the active outline recipe. `Pagination`, `PaginationContent`, `PaginationItem`, and
`PaginationEllipsis` publish their official slots on their own surfaces, and a
`DataAttributes` wrapper can override them without inserting a layout node.

The browser capture exercises linked and placeholder activation in a disabled FieldSet,
label exclusion, keyboard navigation and the full accessible names of the compact links.
The native regressions check FieldSet behavior, source slots, current-page overrides, and
replacement of a destination on a retained owner. The DX12 scene also exercises an authored
placeholder and default-navigation cancellation on the real keyboard and pointer path. Windows
UI Automation reports the authored child caption as the Button name. Previous, Next and the
current page also retain their expected names in each of the four style and palette combinations.


## RTL installation styles

The default directional link recipe uses the original physical Button and Pagination
padding classes. Use `configure_with_logical_sides` on Previous and Next for the
logical spacing and rotated chevrons supplied by an RTL installation. Flow and
logical padding follow the closest authored visual direction. The Tailwind RTL icon
selector also matches under an RTL ancestor when an inner surface explicitly resets
its visual layout to LTR. Base DirectionProvider supplies logical direction context.

The native components previously reversed individual rows from optional Boolean
arguments. They now observe authored direction at their own layout roots. Padding
uses the shared Button metrics, and active direction changes retain the link nodes,
their current-page state and focus. The first layout reads the viewport size before
choosing whether to show directional labels. A window opened below 640px therefore
uses the compact labels from its first frame. Chevron paint switches between cached validated
SVG documents of equal intrinsic size.

Run `node reference/check-pagination-directions.mjs --capture` for the fixed shadcn
recipes. The matrix covers Nova and Vega, both palettes, widths of 580 and 720,
and five live direction phases. Native comparison checks the role, positions,
icons, label bounds and asymmetric padding. For real-window captures run the
`pagination_directions` example with `SHADCN_CAPTURE=1`, `SHADCN_PAGINATION_RECIPE`
(physical or logical) and `SHADCN_WIDTH` (580 or 720) in addition to
`SHADCN_STYLE` and `SHADCN_MODE`. Use `python tools/compare_pagination_directions.py`
to verify both painted arrows in each inherited RTL screenshot. The 16 browser and
16 native captures matched the expected direction for all 64 painted chevrons.

## Blank directional labels

Previous and Next collapse custom text with the shared inline whitespace rules.
At 640 logical pixels and wider, the label remains a flex item even when it
contains no visible text. It preserves the source's 6px icon gap. Below 640px the
label is hidden and the gap disappears. An explicit `compact` source overrides
the viewport rule. Previously the native convenience path removed the empty
label at all widths, leaving Nova 34px wide where the browser measured 40px.

The browser capture checks empty Previous and whitespace-only Next at 639px,
640px and 720px, retaining both identities, their accessible names and keyboard
focus across resize. The native DX12 example runs the same scene with
`SHADCN_CAPTURE=1` and `SHADCN_PAGINATION_BLANK_LABELS=1`, in both styles and
palettes. The Release regression also checks a live explicit compact override.

## Ellipsis foreground

The Lucide dots use `currentColor`. The native SVG now observes the same retained foreground
cascade as text. The nearest solid declaration wins, including a color authored on the
ellipsis or its icon. Clearing it reveals the parent value. A standalone ellipsis falls back
to the theme foreground. The old token-only binding missed every authored foreground change.
The derived value changes SVG paint while leaving the icon and list item bounds stable.

The 720px physical profiles in `reference/check-pagination-directions.mjs --capture` also
capture the fallback, parent ink, local ink, parent updates beneath a local override, and both
levels of removal. The DX12 example captures the same sequence through live native styles.
`tools/compare_pagination_directions.py` checks the painted ink at each dot independently.

Across Nova/Vega and both palettes, the 24 paired states verify all three dots in each engine.
The closest painted sample for each dot is within five 8-bit units per channel, including the
native center dot's partial coverage. The layout remains stable across every color transition.
The native color captures retain the current-page focus ring from the direction test.

[Chromium Nova inherited color](screenshots/browser-pagination-ellipsis-nova-light-ancestor.png)
· [DX12 Nova inherited color](screenshots/native-pagination-ellipsis-nova-light-ancestor.png)
· [Chromium Vega local override](screenshots/browser-pagination-ellipsis-vega-dark-local.png)
· [DX12 Vega local override](screenshots/native-pagination-ellipsis-vega-dark-local.png)
