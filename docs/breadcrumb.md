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
- Eight actual native windows and eight browser scenes cover Nova/Vega, Light/Dark, 640px/320px
  widths, wrapping, default/custom separators, placeholders, current pages and link hover paint.
  The same Enter, Space, Tab and pointer transactions pass in each renderer.
- tools/compare_breadcrumbs.py compares 120 exposed boxes and focus eligibility. Maximum measured
  difference is 0.014648px. Decorative roots are absent from the native semantic tree as required.
  The separate 16px fixture heading's known optical-size glyph advance is excluded from width
  comparison; its stack position/height and all component boxes remain checked. There is no
  component offset, synthetic font weight, modified Taffy or browser runtime in the native crate.

Reproduce with cargo test --release --features dx12 --test breadcrumb, node reference/generate.mjs,
node reference/capture-breadcrumbs.mjs, and the breadcrumbs example with SHADCN_CAPTURE=1,
SHADCN_STYLE=nova/vega, SHADCN_MODE=light/dark, SHADCN_WIDTH=640/320, followed by
python tools/compare_breadcrumbs.py. Original-size baseline and hovered screenshots are retained
under docs/screenshots for all eight cases.
This checkpoint passed all 320 release tests, formatting and strict all-target release Clippy.

## Remaining completion gates

This entry is in_progress. Source transition-colors timing still needs the inherited resting
color and retargeting behavior, not just the proven settled hover paint. SVG currentColor under
arbitrary caller text-color declarations, CSS-inherited RTL flipping, arbitrary non-text Link
render adapters, complete attribute override precedence and additional wrapped-content/DPR
cases remain unverified. These are required remaining work, not exceptions that redefine parity.
The full 64-component/387-export registry, App migration and retirement of the old dependency
remain unfinished.
