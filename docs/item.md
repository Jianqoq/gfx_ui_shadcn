# Native Item parts

All ten pinned runtime parts now have independent native implementations: Item, ItemGroup,
ItemSeparator, ItemMedia, ItemContent, ItemTitle, ItemDescription, ItemActions, ItemHeader and
ItemFooter. They accept retained native children. ItemIcon and ItemImage are additional native
helpers for the source's descendant SVG/replaced-image rules. This entry remains **in_progress**;
this checkpoint does not retire the old library or migrate the App.

## Contracts and root causes

Configure each authored part with its context and Theme. Provide application font/foreground
with `theme.provide_text_style`. The acceptance page uses the browser's Inter 14px/20px body context.

- Item has default/outline/muted variants, default/sm/xs sizes, separate Nova/Vega recipes,
  wrapping rows, arbitrary content, 100ms color transitions and focus-visible border/ring.
- Group is a native List. Gap follows actual descendant data-size: 16px normally, 10px for sm,
  8px for xs. The official Button size property does not emit data-size. Explicit attributes
  on any retained descendant count.
- Description-dependent Media alignment and 2px translation follow actual descendants.
  Hidden Description still matches; clearing its DynSlot removes it.
- Media variant classes own descendant icon/image styling. Overridden data-variant does not
  change those classes. Item data-size inheritance is separate from its padding variant.
- Content is flex:1 with xs gap changes. Direct adjacent ItemContent parts follow flex:none.
  Header/Footer each occupy a whole row, distributing independently authored children.
- Title preserves source display:flex, fit-content and overflow:hidden in layout and paint.
  The browser's display:flex overrides its line-clamp-1 display, so a long title still wraps.
- Separator keeps 8px block margins. Horizontal reconfiguration now clears the former vertical
  stretch alignment. A regression first reproduced y=8 instead of y=49.5 in a centered 100px row.

An anchor destination pairs with host-owned navigation, publishes Link role/address and accepts
Enter. Space retains ordinary scrolling. A placeholder anchor has hover without default focus
or navigation. Invalid pairing, foreign windows and candidate mutation of a committed owner are
rejected before clearing its working bindings.

ItemIcon aliases SVG without an extra layout wrapper. It inherits currentColor, ignores pointer
hits and respects explicit sizes. Invalid SVG/size candidates retain the former live binding.
The example preserves Lucide Plus's two separate paths. The SDK retains authored SVG stroke
geometry while fitting viewport placement.

ItemImage accepts a ready ImageBrush; the host owns resource/decode/error policy. It shares ready
pixels and does no decoding on resize. Outside image Media it retains natural size/aspect ratio;
inside, size-full owns both axes and centered object-cover crops into the 40/32/24px media box.
The initial always-fill path collapsed a natural image to 0x0. Dynamic regression also caught
natural aspect ratio forcing a square image to 40x20. Scoped intrinsic sizing fixes both causes.
Failed image reconfiguration retains the previous image and alternative text.

## Description ellipsis

ItemDescription supplies the source two-line budget through gfx_ui's shared text style.
Its native owner publishes Paragraph, matching the source p element. The former generic
container dropped that semantic role; a separate failed-first regression covers the correction.
The normal 14px/21px and xs 12px/18px recipes retain their real marker at the second line.
The public regression first failed on the old clipping-only implementation, then verifies
Default/xs/Default transitions, a complete copy of the unchanged source, and short content.

The first real capture also found a shaper issue: Cosmic Text 0.19.0 included the discarded
wrap-space on its last ellipsized line. Independent Inter glyph metrics showed an extra
3.9375px indent, causing one fewer visible character than Chrome. Both SDK and renderer now
pin the same official merged upstream fix #535; no local text rewriting or glyph translation
is used. Word/WordOrGlyph source-boundary regressions fail with the former dependency.
This is a shared shaping correction, not a thicker font or a component-specific truncator.

Both native styles/themes and both description sizes have actual captured evidence:
[Native/browser description comparison](screenshots/items-description-comparison.png).
The same 132-case matrix still compares 296 states and 2,668 part rectangles; this
adds the real display marker, not a claim of complete multi-child inline fidelity.
The final integration passes 557 workspace Release tests (one explicitly accepted
Taffy conformance gate ignored), formatting and strict all-target Clippy.

## Mixed-font descriptions and inline source evidence

The shared SDK now accepts immutable RichText/TextSpan declarations. Item authors can supply
one retained Text with mixed metrics/weight/color and metadata, without writing directly into
its shaping buffer. Source changes own one binding; resize, selection and range queries reuse
that buffer. Font/default changes reapply declarations instead of flattening the styled spans.

A failed-first installed-browser regression found a fixed 42px cap clipping a mixed 14/18px
description: the two real source lines are 21px + 27px = 48px. Removing that synthetic pixel cap
lets the shaped line budget supply the height. All four style/theme bounds and complete source
contents now match this case; ordinary/xs description regressions still cover 42px/36px.

The browser oracle contains **36 scenes / 172 actual states**, including direct/nested anchors,
wrapped links, hard breaks, collapsed whitespace, mixed fonts, RTL and empty content. It uses
physical pointer coordinates for already visible link fragments: Playwright locator.hover would
otherwise scroll a hidden link into view. Tab still legitimately scrolls the clipped paragraph
when a later link receives focus. These link/scroll states are requirements, not native parity claims.

The new native example captures the non-link mixed-font case in Nova/Vega light/dark:

```shell
node reference/capture-inline-descriptions.mjs
cargo test --release --features dx12 --test item_rich_description
cargo build --release --features dx12 --example item_rich_text
```

Run the example with SHADCN_CAPTURE=1 and SHADCN_STYLE/SHADCN_MODE for each combination, then
`python tools/compare_item_rich.py`. The report checks real native bounds and reference identity;
it assembles unscaled screenshots and reports raster differences without calling them conformance.

[Actual mixed-font comparison](screenshots/item-rich-description-comparison.png)

**A visible gap remains:** the shared End ellipsis fills its last line into the next wrapped
word ("plus det…" here), while the source line clamp retains its earlier wrap boundary ("plus…").
Native untruncated runs end that second line at source byte 50; the End view pulls bytes 51–54
from the following word. A shared block line-clamp projection must preserve that boundary,
handle hard breaks and keep complete underlying layout for hidden-link focus/scroll. Independent
Text children still do not form one inline paragraph. This entry remains in_progress; fixing
the pixel height does not complete inline or whole-Item fidelity.

## Metadata, lifetime and caching

[Data attributes](data-attributes.md) provide the explicit native adapter. Structural facts are
window-scoped; topology, scope and consumed metadata epochs invalidate them. Geometry-only changes
reuse prepared facts, and unrelated families ignore metadata epochs.

Alias replacement, delayed notifications and node/window retirement cannot publish stale values.
Dropping a Rust part now immediately cancels its bindings/resources even while its native node
remains alive. The previous node-only lease retained them; a focused resource-lifetime regression
failed before this shared ownership fix.

## Actual evidence

The unmodified pinned official component is compiled in `reference/`. The 33 compositions run in
Nova/Vega and light/dark: **132 real browser/native cases, 296 native states and 2,668 compared
part rectangles**. Native interaction covers pointer, Tab, Space, Enter, dynamic size/description
and image-variant changes. Reports carry the compiled browser-reference SHA-256.

Only the eight long-title width observations below differ beyond 0.03px. The pixel check compares
48 actual image frames, including rounded corners; worst mean RGB difference was 0.00926/255.
Image parity does not establish whole-scene text/raster parity.

```shell
node reference/capture-items.mjs
cargo test --release --features dx12
cargo build --release --features dx12 --example items
```

Run the native executable with SHADCN_CAPTURE=1, SHADCN_ITEM=<case>, SHADCN_STYLE=nova|vega,
SHADCN_MODE=light|dark for the complete matrix, then `python tools/compare_items.py --pixels`.
Pillow is needed only for image comparison. `--strict` additionally fails the known Taffy
difference. Release tests separately replay all 132 initial installed-source layouts.

[Native outline](screenshots/native-items-nova-light-outline.png) ·
[Official outline](screenshots/browser-items-nova-light-outline.png) ·
[Native dark](screenshots/native-items-nova-dark-outline.png) ·
[Official dark](screenshots/browser-items-nova-dark-outline.png)

## Accepted official Taffy difference

A reduced tree using only official Taffy 0.15.1, without gfx_ui measurement, reproduces this:
a 280px row with 13px horizontal padding, 10px gap, 80px action and flex:1 column has a 164px
content track but a 400px fit-content title for a 400px max-content measurement. CSS expects 164px.
See `tests/fixtures/item-taffy-fit-content.json`. The executable browser-conformance regression is
explicitly ignored for this accepted upstream limitation. No Taffy fork or local max-width
compensation is maintained.

This is **visible**: native long-title text stays on one wide line while the browser wraps.
Matching other rectangles must not be described as full visual parity.

[Native long title](screenshots/native-items-long-title.png) ·
[Official long title](screenshots/browser-items-long-title.png)

## Required remaining fidelity work

- A global two-line budget across multiple paragraphs or independently authored Text children
  still requires shared inline formatting; per-paragraph truncation is not full container parity.
- Description's direct anchor underline/offset/hover rules and mixed inline content need native
  flow/context integration and actual interaction coverage.
- Unrestricted render hosts and raw external widgets imitating a part's slot do not yet receive
  every descendant/sibling style effect. Current explicit Item parts and metadata cases are covered.
- Intermediate motion, all focus/ring/contrast states, broader accessibility/render composition
  and platform motion preferences remain unverified. Current comparison settles motion.
- The accepted Taffy title difference remains visible.

[Native description](screenshots/native-items-long-description.png) ·
[Official ellipsis](screenshots/browser-items-long-description.png)

The full target remains all 64 components and pinned parts/variants/behavior. These open contracts
remain required work.
