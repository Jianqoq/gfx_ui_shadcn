# Pagination

Use `Pagination`, `PaginationContent`, `PaginationItem`, `PaginationLink`,
`PaginationPrevious`, `PaginationNext` and `PaginationEllipsis` from `pagination`.
The first three expose `root: DynChildren`, allowing an external application to compose its own
page sequence, add/remove pages, or retain an existing subtree. Dynamic insertion follows gfx_ui's
queued safe-phase mutation protocol; a queued reservation is not a committed child.

Configure numbered links with `PaginationLinkProps { label: "2", is_active: Some(&active),
..Default::default() }` and `ButtonEvents` for application navigation. Link size defaults to Icon;
Previous/Next default to Default and accept custom `text`. `ButtonSize` includes all eight official
sizes. Active is controlled by the caller; activation never implicitly overwrites it. Disabled
availability, focus and keyboard activation use the shared native control.

The navigation landmark defaults to the accessible name `pagination`; provide another name to
`Pagination::configure` for multiple independent paginations. Current-page state is published with
`aria-current=page` semantics rather than selection. Previous/Next always retain their full
accessible names even below the default 640px window breakpoint. Supply `compact` explicitly for
an application-controlled compact presentation. Supply a shared `rtl` cell to content and
directional parts for right-to-left flow. The pinned default source's installer-enabled icon
transformation remains a separate parity item.

Run the retained native acceptance window with `SHADCN_CAPTURE=1 cargo run --release --features
dx12 --example pagination`, repeat with `SHADCN_STYLE=vega`, then run `node
reference/capture-pagination.mjs` and `node reference/compare-pagination.mjs`. `reference/capture.mjs`
also includes Pagination in its complete browser run. Native windows and browser fixtures use the
same bundled Inter asset. No React/browser runtime is shipped by the crate.

## Source element identity

PaginationLink, PaginationPrevious and PaginationNext keep the source anchor tag.
The actual native root still uses Button's visual recipe and publishes pagination-link
with the caller's live data-active declaration. Reaction rows apply their anchor
padding case. The Chromium composition test verifies numbered and directional links
across four palettes.
