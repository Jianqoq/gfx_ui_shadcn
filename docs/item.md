# Native Item parts

All ten pinned runtime parts now have independent native implementations: Item, ItemGroup,
ItemSeparator, ItemMedia, ItemContent, ItemTitle, ItemDescription, ItemActions, ItemHeader and
ItemFooter. They accept retained native children. ItemIcon and ItemImage are additional native
helpers for the source's descendant SVG/replaced-image rules. The Item passed Windows desktop
acceptance on DX12. The remaining differences are listed below.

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
- Title retains unitless 1.375 leading; Description retains 1.5 in both Nova and Vega.
  Root font-size overrides and larger styled inline leaves resolve that declaration at their
  own font size. An authored pixel height remains exact.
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

## Retained descriptions and a global line budget

ItemDescription supplies `TextEllipsize::LineClamp(2)` through the shared text style and publishes
Paragraph, matching the source p element. One retained RichText paragraph keeps all source lines,
font metrics, weights, explicit colors and application metadata. Its visual height follows the
first two actual line heights: normally 42px, xs 36px, mixed 14/18px text 48px. No fixed pixel cap
or component-local text truncator is used.

The native span API now retains the same pixel/unitless/normal line-height declaration as
its owning Text. Previously Item stored a computed 21px height and the native fixtures manually
supplied `span_size * 1.5`, masking inheritance that differed from the untouched browser spans.
Those fixture adjustments are removed. Failed-first regressions cover a 24px span resolving to
36px and an 18px ItemTitle resolving to 24.75px. This fixes the declaration and native span
resolution rather than adding another example-specific height. Font-only preparation preserves
authoritative edited characters and line endings; selection notifications cannot discard a
newer source update. The native SDK owns those guarantees.

The shared projection keeps the original soft-wrap boundary and paints a separately shaped
ellipsis using block font defaults. It omits complete source grapheme/shaping clusters beside the
marker, preserves RTL/mixed paint order, and maps marker hits to unchanged source cursors. Complete
hidden source geometry remains available for selection, copying and later focus/scroll. Paint-only
color changes do not reshape the paragraph. Explicit taller boxes can reveal subsequent lines;
horizontal overflow without another visual line produces no block marker.

These are root corrections. A fixed 42px cap clipped mixed 21px + 27px lines; paragraph-local End
produced 63px for three hard paragraphs instead of the browser's 42px. End also pulled part of the
following soft-wrapped word into its last line ("plus det…"). The global projection retains the
original boundary ("plus…"). The generic paragraph-local End policy remains available for other
native callers; neither policy rewrites the source. All dependencies remain official upstreams.

Rich span paint uses the same prepared glyph stream. The former uniform-brush path retained span
color attributes in shaping but painted all spans in one inherited color. Real GPU regression now
covers explicit red/blue and inherited green at 100%, 125% and 200% DPI in immediate/retained modes.

## Inline source and actual text evidence

The untouched installed browser oracle now records **64 scenes / 228 actual states** across
Nova/Vega light/dark. Cases include direct/nested anchors, wrapped links, hard breaks, empty lines,
collapsed whitespace, mixed fonts/colors, RTL, explicit height, unbroken words, nowrap and a 1px
viewport. Pointer hover uses already visible physical fragments. Tab still legitimately scrolls a
clipped-away link into view. The native comparisons below exercise those link and scroll states.

The native retained-text example covers eight non-link compositions in all four style/theme
combinations: mixed metrics, hard breaks, an empty second line, explicit height, an unbroken word,
nowrap, a narrow marker and colored spans. The 32-case browser-bound regression also verifies
complete source copy and the original soft-wrap cutoff. Existing default/xs transitions and short
content remain covered separately.

```shell
node reference/capture-inline-descriptions.mjs --verify
cargo test --release --features dx12 --test item_description --test item_rich_description
cargo build --release --features dx12 --example item_rich_text
```

Run the example with SHADCN_CAPTURE=1, SHADCN_INLINE=<case>, SHADCN_STYLE=nova|vega and
SHADCN_MODE=light|dark for those eight cases, then `python tools/compare_item_rich.py`. Capture
reports carry the compiled reference SHA-256. The comparison gates part bounds and source identity,
assembles unscaled native/browser images and reports raster differences without calling them
whole-Item conformance. The current worst mean RGB delta is 10.53/255 (mixed metrics in dark
mode), so matching bounds is not a raster-parity claim. The unchanged first native text line is
byte-identical to the previously published capture; the remaining browser/native raster difference
predates this projection and still needs fidelity review.

[Mixed-font comparison](screenshots/item-rich-description-comparison.png) ·
[Line-clamp edge comparison](screenshots/item-line-clamp-comparison.png)

InlineText provides direct and nested anchor owners, underline and hover styling, Enter-only
navigation and focus-driven scrolling through the description viewport.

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

## Focus color transitions and link names

The reference samples the official Item at 0, 50 and 100 milliseconds during pointer entry,
pointer exit, focus and blur. CSS transitions the fill and border separately. Its outside focus
ring appears and clears as soon as keyboard focus changes. The previous native implementation
put fill, border and ring in one Motion value. The ring faded in and out, and an unrelated border
change could restart the hover fill. Native Motion now binds the two color properties independently
and takes the ring directly from focus visibility.

The native Link takes its accessible name from the retained title and other eligible descendants.
The previous empty authored name left the link unnamed in Windows. A supplied accessible name
now takes precedence, and switching to a plain Item retires link naming and activation.

Reconfiguration replaces only the Item's event binding. The two Motion tracks live with the Item,
and a new configuration binds fresh color inputs to those same tracks. The previous subtree
teardown retired caller callbacks and child animations along with the Item's own presentation.

Across Nova and Vega, light and dark, **144** fill, border and ring samples agree with the pinned
Chromium recipe within three RGB channel values. Windows UI Automation reports `Release notes`
as the Link name in all four themes. A separate run of the official link composition matches
**20** pointer and keyboard states and **140** part rectangles, including Tab, Space and Enter.
The native receipts identify the exact executable and versioned files used for the comparison.

[Native focus](screenshots/native-item-motion-nova-light-focus-0.png) ·
[Official focus](screenshots/browser-item-motion-nova-light-focus-0.png) ·
[Paint and accessibility receipt](item-motion-native.json)

```powershell
cargo build --locked --release --features dx12 --example item_motion
$fixture = 'target/release/examples/item_motion.exe'
node reference/capture-item-motion.mjs $fixture
./tools/capture_item_accessible_name.ps1 -Executable $fixture
python tools/compare_item_motion.py --executable $fixture
```

## Writing direction

Use `LayoutDirectionProvider` to set an Item's writing direction. The original Item flex
boxes stayed at the renderer's LTR default even inside an RTL provider. Item and its layout
parts now observe the nearest direction declaration and give it to official Taffy. Changing
direction moves the media, actions and inline children without changing author order, focus
ownership or the retained activation handlers. The default installed Nova and Vega recipes
use their original physical `text-left` declaration on ItemDescription.

The browser oracle exercises the stock `sections` and `link` compositions in Nova and Vega
light and dark. The native replay compares layout, the focused control, Enter and pointer
activation during RTL, followed by a live switch back to LTR.
[Item direction fixture](../tests/fixtures/item-direction-browser.json)

```powershell
node reference/capture-item-direction.mjs
cargo test --release --locked --features dx12 --test item_direction
$env:SHADCN_ITEM_DIRECTION = '1'
$env:SHADCN_ITEM = 'sections' # Use 'link' for the anchor profile.
cargo run --release --locked --features dx12 --example items
```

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

## Differences outside Windows desktop acceptance

- Use InlineText for a shared paragraph across styled spans and links. Separately laid-out
  native child widgets keep their own layout and are not merged into that paragraph.
- Description's explicit InlineText composition now shares one glyph source and its direct-child
  underline/4px-offset/primary-hover recipe. Sixty-four real native paragraph captures match the
  browser part boxes and verify Enter/Space activation. Forty initial and 72 focused anchor
  boxes agree on all four edges within 0.03px after applying the Windows Hebrew fallback policy.
  Forty actual Tab states match browser focus scrolling, with shaped runs preserved.
  The bounding-box focus cue is now replaced by the expanded fragment-region contour, including
  its outer white stroke, with 252 outline-only native/browser scenes and 612 states. All
  states pass the strict font-box and contour coverage gate. The comparison records clip-edge
  pixels separately across original, expanded and fractional viewports.
  A separate 148-case actual input matrix now checks hidden/visible programmatic focus, Tab and
  physical pointer focus: ownership, reveal and ring presence are independent. Glyph allocations
  remain retained. General ancestor scroll chains, broader restoration/prevent-scroll
  policies and full outline raster/monitor-DPI conformance
  still differ or remain unverified; see [shared inline evidence](prose.md#evidence-and-remaining-fidelity).
- The root supports the native Item and link adapters and retains authored child widgets and
  handlers. Arbitrary React `render` elements and external widgets styled by HTML slot selectors
  have no general mapping. The supported explicit Item parts and metadata cases are covered.
- Text and rounded ring edges can differ at the pixel level. Full raster equivalence, especially
  at fractional scales, platform-level accessibility preferences and other native platforms
  remain outside this comparison.
- The accepted Taffy title difference remains visible.

[Native description](screenshots/native-items-long-description.png) ·
[Official ellipsis](screenshots/browser-items-long-description.png)
