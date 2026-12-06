# Native Base Breadcrumb

The seven pinned runtime exports are independent native parts: Breadcrumb, BreadcrumbList,
BreadcrumbItem, BreadcrumbLink, BreadcrumbPage, BreadcrumbSeparator and BreadcrumbEllipsis.
They are authored directly on gfx_ui primitives and the new library's native TextLink. The old
component library is neither read nor linked. Containers accept caller-authored native roots;
custom separators accept their actual typed content rather than retaining a hidden default icon.

## Ownership and semantics

The root is a named navigation landmark (default breadcrumb), the list is a real List, and item
roots are ListItems. BreadcrumbLink reuses native anchor activation, URL, Enter-only keys and
focus paint. The application provides a navigation callback alongside a destination; omitting
both creates an anchor placeholder. Space does not activate, and Tab skips current-page labels,
placeholders and decoration. There is no second interactive root around a Link.

BreadcrumbPage is an ARIA-disabled Link with current_page=true, independently of selection. Its
painted label and accessible name use one retained source. A failed-first semantic test found
that treating a raw native Text as an implicit DOM text node left its Link role unnamed; the
part now publishes its own name from the same source as its content. This fixes the missing
semantic data, rather than adding a fixture-only label. A custom typed content root can supply
its explicit accessible name. Separators and Ellipsis exclude their whole decorative subtree.

Bindings follow node/window lifetime and retire on reconfiguration. List/Page reject another
window or a retired owner before replacing bindings. Live page labels, palette and style changes
retain the authored nodes. Nova list/item gaps are 6/4px. Vega list gap is 6px below the real 640px
viewport breakpoint and 10px above it, with 6px item gap. List uses 14/20px inherited typography;
current-page text resets the source's normal weight. Default separator/ellipsis icons are 14/16px,
and the ellipsis surface is 20px square.

## Evidence and reproduction

- tests/breadcrumb.rs covers all seven parts, landmark/list/link roles, current-page state,
  non-actionable placeholders, hidden decorative subtrees, retained node identities, a live
  page-label source, style changes and retired/cross-window configuration.
- reference/breadcrumbs.tsx imports the real generated pinned components. It is a reference
  fixture only, excluded from the Rust package. The native fixture authors the same explicit
  column and 14px body declarations; relying on primitive defaults initially produced a row,
  caught by a failed-first cross-renderer layout comparison.
- Sixteen actual native windows and sixteen browser scenes cover Nova/Vega, Light/Dark,
  640px/320px widths and default/custom parent text colors, wrapping, default/custom separators,
  placeholders, current pages and link hover paint.
  The same Enter, Space, Tab and pointer transactions pass in each renderer.
- tools/compare_breadcrumbs.py compares 240 exposed boxes and focus eligibility. Maximum measured
  difference is 0.014648px. Decorative roots are absent from the native semantic tree as required.
  The separate 16px fixture heading's known optical-size glyph advance is excluded from width
  comparison; its stack position/height and all component boxes remain checked. There is no
  component offset, synthetic font weight, modified Taffy or browser runtime in the native crate.

Reproduce with cargo test --release --features dx12 --test breadcrumb, node reference/generate.mjs,
node reference/capture-breadcrumbs.mjs, and the breadcrumbs example with SHADCN_CAPTURE=1,
SHADCN_STYLE=nova/vega, SHADCN_MODE=light/dark, SHADCN_WIDTH=640/320, followed by
python tools/compare_breadcrumbs.py. Original-size baseline and hovered screenshots are retained
under docs/screenshots for all sixteen cases. Set SHADCN_CUSTOM_COLOR=1 for the custom parent
color cases; leave it absent for the default palette.

## Inherited color and source transitions

BreadcrumbLink reads the native color beneath its retained text overlay. The source includes
lower declarations on the actual render root and its native ancestry. The overlay preserves
separate component recipe and authored fields on that root. It uses the existing retained 150ms
transition for hover, reversal, live palette changes and Instant
policy retarget paint without rebuilding nodes, shaping text again or walking ancestors each
frame. Native non-solid text brushes remain inherited at rest; CSS color transitions apply to
solid colors, with a discrete hover override for that native-only extension.

The separator and ellipsis now opt into Core SVG currentColor inheritance from real native
ancestors, instead of freezing the theme's muted color during configuration. This fixes the
source of the custom-parent-color mismatch. Explicit SVG colors retain their separate opt-out.
Core's published 758769a2 revision owns the reading lifecycle, reparent/source invalidation and
paint-only SVG update. Its 1,311 release checks include 30 actual GPU captures across three
DPI scales, immediate/retained recording and inherited/explicit/default/alpha color changes.

reference/capture-breadcrumb-color-transitions.mjs generates eight independent browser ramps
from the real pinned component's computed endpoints, 150ms duration and standard easing. The
56 browser color samples are checked by src/motion/tests.rs within one RGBA unit. They exercise
both styles, both themes and custom inherited red, using the browser's interpolation rather
than native math to produce the expectations. Existing retarget/reversal/Instant/retirement
regressions continue to apply to the same transition engine.

tests/breadcrumb.rs also changes a mounted parent's color without reconfiguring links or icons;
source declarations and node identities stay correct. tools/compare_breadcrumbs.py checks that
both implementations' hidden separator/ellipsis pixels actually inherit the custom red. This
covers paint absent from the semantic tree, not just matching boxes or role metadata.

This checkpoint passed all 322 release tests, formatting and strict all-target release Clippy.

## Caller-owned render roots

The pinned Base implementation applies the breadcrumb styling directly to the element supplied
by `render`. A fixed TextLink used to make both custom content and alternate source tags
unrepresentable, and the ordinary anchor had no source identity for tag selectors.
`BreadcrumbLink<W>::configure_render` attaches the recipe to the actual native root. The
author configures the widget's children, focus and activation. That root also owns layout and
input. The standard `BreadcrumbLink<TextLink>::configure`
continues to provide host-routed links and inert anchor placeholders.

TextLink identifies its native root as an anchor. BreadcrumbLink publishes its default
`data-slot` on that same root. A caller can retain the native widget's source tag or pass an
explicit one, and provide independent retained component and render attribute states. For equal
keys, the order is component default, caller attributes, then render attributes. Use
`Attributes::without` for an explicit removal or omit the key to reveal the lower declaration.
The attribute adapter can be rebound only by a live owner in the same window.

Both link paths use the inherited color transition above. The render adapter observes hover
directly and reattaches its handlers if the authored widget resets its event group. It leaves
native keyboard/focus behavior with the authored widget. A same-root authored text color
continues to override the breadcrumb color declaration.

`node reference/check-breadcrumb-render-roots.mjs --capture` refreshes the source-hashed fixture
across Nova and Vega in both modes. The source fixture exercises anchor, button and passive
span roots, explicit attributes and their removal, icon-only children, authored dimensions,
hovered currentColor, and pointer/Enter/Space activation. The Release unit tests check metadata,
semantic ownership and retirement. The `breadcrumb_render_roots` example compares actual
paint, bounds and input against the fixture with `SHADCN_STYLE` and `SHADCN_MODE` set. All four
profiles matched the 24 exact icon RGBA samples, the two actionable-root sizes and centers
per profile, and the browser's mouse, Enter and Space activation counts. The paired initial
and passive-hover captures are listed in the manifest under docs/screenshots.

The authored button keeps CSS hover paint during a live transition to disabled. The
native availability flag continues to gate clicks, Tab traversal and accessibility
activation. Pointer-events still control pointer eligibility. A component that replaces
its handlers can stay under a stationary pointer. Rebinding aligns the hover observer
with the committed scene before handling subsequent pointer transitions.

The lifecycle oracle in `check-breadcrumb-render-roots.mjs` drives the same retained
browser button through enabled, disabled and restored phases. It records hover color
while disabling in place, exit and re-entry, and restoration under the same pointer.
The matching native scenario also verifies the retained element ID, disabled activation
and focus gating, and exactly one callback per mouse, Enter or Space activation after
replacing the original handler. The failed-first run reproduced the hover color loss.
All four native profiles matched the sixteen additional color samples and activation
checks. The four disabled-hover screenshot pairs were pixel-identical.

An authored render root can replace its own default text recipe while Breadcrumb is mounted.
The root still owns its font size and other typography. Breadcrumb's color transition owns an
independent overlay slot. It uses the root's updated resting color and keeps the hover target
selected by the active theme. The browser and native lifecycle scenes exercise a replacement
recipe while the pointer remains over the button, then compare the new resting color after exit.

The text ownership regression runs against the released renderer with the same pinned
Inter font in Chromium and the native window. All four Nova/Vega light/dark profiles
validate the restored authored 18 px metric, on-hover foreground and authored resting
green on pointer exit. Each 260 × 105 pixel capture matches the authored geometry and
sampled colors. Glyph rasterization accounts for 200 differing pixels in each light
capture and 308 in each dark capture.

## Inline direction and separator styling

BreadcrumbList projects the nearest authored layout direction into the native flex row
and text alignment. BreadcrumbItem projects the same direction into its own flex row.
The published layout scope remains live after mount. A nested LTR declaration restores
its own row order and spacing. Declaration order still determines the native focus
order and semantic tree.

The pinned separator marks the default chevron for the shadcn CLI's RTL rotation rule.
Tailwind's installed RTL selector can match an outer RTL declaration even below an
explicit LTR subtree. The default glyph reads that rule independently of the nearest
layout declaration. Its two validated SVG documents share the same viewport and
currentColor source. An authored custom separator retains its original vector and
therefore its authored orientation. [shadcn/ui RTL guide](https://ui.shadcn.com/docs/rtl)

The physical scope registry keeps nearest inheritance and matching source declarations
as separate reading modes. Matching observes the ancestor declarations it may select
and rebinds on native topology and portal changes. Declarations that initially fail the
predicate remain live inputs. Their later changes update matching without rescanning
the tree. A moved or retired declaration releases its old subscriptions.

`node reference/check-breadcrumb-rtl.mjs --capture` applies the official RTL marker
expansion to the generated pinned source. It records two viewport widths, both palettes
and both color modes, with five live direction states in every profile. The layout
regression compares 640 boxes and tracks semantic order and element identity. Its
failed-first run found 112 horizontal discrepancies in the inherited RTL cases. The
native example matched the default and custom glyph orientation, actionable-root
geometry and Tab traversal across sixteen actual windows. Paired full-size captures
cover the same profiles. Run `breadcrumb_rtl` with `SHADCN_WIDTH=320` and
`SHADCN_TRAIL_WIDTH=106`, or `SHADCN_WIDTH=640` and `SHADCN_TRAIL_WIDTH=168`.
Set `SHADCN_DIRECTION=rtl` for the RTL capture and `ltr` for the LTR capture.
The fixture comparisons found 64 differing pixels in light
mode and 112 in dark mode, with the sampled differences concentrated on the chevron
stroke and rounded-corner antialiasing.

## Long labels and width changes

The source list inherits CSS overflow-wrap: break-word. The native list uses
TextWrap::BreakWord so its minimum content width includes the longest unbroken
word. Finite widths can still break an overlong word at grapheme boundaries.
The former WordOrGlyph choice introduced emergency break opportunities during
intrinsic measurement as well. In the failing regression the identifier reported
a minimum width of 10.23 px and wrapped into 32 lines. The pinned browser kept
the entire 241.53 px identifier on one line. The correction lives at the list's
inherited text recipe and applies to both ordinary links and current-page text.

With that rule in place, a second regression exposed the distinction between
the element's intrinsic minimum and its assigned inline width. The native
link and page each implement their inline text with a child layout box. That
child's automatic flex minimum could hold the text wider than the already
constrained link or page. The built-in labels now take their actual containing
width. An authored render root or custom page child still owns its layout.

`node reference/check-breadcrumb-wrap.mjs --capture` records 144 cases across
Nova and Vega, light and dark. The browser reference and native regression
exercise three widths, the return to an earlier width, and the min-content
and max-content sizes. They also preserve combining marks as part of the same
grapheme. The test continues to use the retained widget instances during resize.

The matching native layout passes all 144 cases in Release. The
`breadcrumb_wrap` example uses the native GPU to capture the same six labels
in an independent render tree for each of 100%, 125%, 150% and 200% device
scale. Nova/Vega and light/dark produce sixteen paired captures at matching
physical sizes. `python tools/compare_breadcrumb_wrap.py` checks 224 paired text
lines using the source's line counts. The maximum ink-edge difference was one
logical pixel. The native capture sets each scale on its independent render target.
The full images are listed in the manifest.

[Chromium Nova at 100%](screenshots/browser-breadcrumb-wrap-nova-light-1.png)
· [DX12 Nova at 100%](screenshots/native-breadcrumb-wrap-nova-light-1.png)
· [Chromium Vega at 200%](screenshots/browser-breadcrumb-wrap-vega-dark-2.png)
· [DX12 Vega at 200%](screenshots/native-breadcrumb-wrap-vega-dark-2.png)

## Component acceptance

The locked renderer `fb94597fe11b7434fa001b6d7d331d5dce38e019` passed the wide,
narrow, RTL, render-root and four-DPI runs together. The Windows UI Automation
review covered both styles and both palettes. Current pages report named disabled
Hyperlinks, the placeholder reports non-focusable text, and the separator and
ellipsis are absent. The Rust semantic checks confirm the current-page marker
and focus behavior.

An independent project installed the seven Breadcrumb parts with
`cargo gfx-ui-shadcn add breadcrumb`. Its imports of all seven parts passed
`cargo check --release --offline` against the copied sources.
