# Native prose descendants

`prose::Paragraph<W = Text>` is a native paragraph block, not an Accordion-specific spacer.
Its root has the native Paragraph accessibility role, no default focus or activation target,
full block width, transparent paint and zero preflight margin. Typed content keeps its own
layout and interaction declarations. Only intrinsic DynChildren/DynSlot hosts use block flow.

An Accordion Content context supplies its descendant recipe:

```rust
let prose = panel.context().prose()?;
paragraph.configure(ctx, Some(&prose))?;
paragraph.content.text("Native paragraph".to_owned());
```

This applies the source `[&_p:not(:last-child)]:mb-4` rule: a paragraph receives 16px bottom
margin only within that owner's actual native ancestry and when it has a following element
sibling. Ordinary and hidden siblings count, exactly as in the pinned browser source. Appending,
removing and reordering real dynamic children updates the result. Supplying a logical context
from an unrelated ancestor does not style the paragraph. A paragraph without a context has no
recipe margin. Reconfiguring replaces the recipe; a later explicit StyleExt margin declaration
remains authoritative even after topology changes.

Contexts are weak and window-local. Configuration rejects foreign/retired contexts before
replacing the current binding; equal numeric element IDs in different windows do not identify
the same owner. A cleanup Drop lease retires the source on node removal and on whole-window
context destruction, even if application code retains the source widget. An already-bound
paragraph clears the retired source's spacing on its next preparation. Resolution is cached by
native structural generation and source liveness, with changed-value publication only.

`src/prose/tests.rs` covers real sibling order, hidden/ordinary nodes, dynamic mutation, semantic
role, ancestry, explicit overrides, window isolation and retained-widget teardown. The official
browser harness checks the same hidden-sibling selector and captures paragraph/Input boxes;
`tools/compare_accordions.py` checks eight native paragraph boxes and two 16px paragraph/Input
gaps across light/dark Nova/Vega compositions. The example uses a lone Paragraph for simple
bodies and a Paragraph + actual Input for editable bodies, without an implementation-only empty
slot or a hand-authored margin. Official Taffy is unchanged.

## Native text anchors

`TextLink` accepts text, an optional destination, an optional accessible-name override and a host
navigation callback. A destination and handler are supplied together; neither makes an anchor
placeholder. An empty destination is still a real link. The host resolves/routes the supplied
string; the library does not invent a browser base URL. Reconfiguration preserves the native node.
A failed/foreign/retired configuration is rejected before retiring the current callback sources.

With a real ancestor prose context, links and placeholders receive the source underline (3px
baseline offset, 1px stroke for the reference 14px text) and hover foreground. Idle foreground,
family, size and line height remain inherited. Actual ancestry is cached by structural generation
and context liveness. Hover changes only text paint; it does not reshape text or recreate content.
Typography and route state live separately from the source skin. The visible label supplies the
native accessible name unless explicitly overridden. A navigable anchor has Link role and its
own URL; a placeholder publishes ordinary static text without Tab focus or native activation.

Only Enter activates a link; Space does not. Pointer and native/programmatic activation use the
same host handler and propagate errors. The native auto-focus cue uses a device-fitted 2px stroke
around the source 1px offset path, while layout/Text remain fractional. A failed-first actual
pixel comparison caught an incorrectly thin, antialiased 1px cue. The fix changes the cue paint
policy, not Taffy coordinates or the link's measured box. Old configuration callbacks carry an
owned retirement guard and cannot navigate after replacement/removal/window teardown.

`reference/prose-links.tsx` composes the pinned official Accordion and Button with native browser
anchors, including a non-navigable placeholder and descender-heavy text. Browser and native
scenarios verify Enter/Space, Tab skipping, href/placeholder changes without remounting and a
fresh local counter after Accordion close/reopen. `compare_prose_links.py` compares 28 actual
boxes, 16 underline bars, hover colors and the source auto-focus bands across light/dark Nova/Vega.
The default-name regression failed first: raw native Text does not imply browser name-from-content.
The component now publishes its name explicitly; the scene's output also declares its native Status.

`TextLink` remains a standalone text-labelled anchor. The shared formatter below handles mixed
inline content without allocating a second word layout. Complete four-part/polymorphic Accordion
acceptance remains unverified; these checkpoints do not permit retiring the App's old library.


## Shared inline text and native anchors

`InlineText` compiles `InlineContent` from text leaves, explicit typography, structural groups,
links and hard breaks into one retained glyph source. Normal HTML whitespace collapses across
leaf/link boundaries; nonbreaking spaces and Unicode are preserved. Empty paragraphs have no
strut, while an explicit Break keeps a line. A terminal Break does not add a second final strut.
Leaf metrics are validated even when all their whitespace collapses away. Native span metadata
belongs to this formatter; the public leaf API accepts only text and typography.

Link keys must be nonempty and unique within the paragraph; nested anchors are rejected. Each
link owns a native semantic/input node and a complete source cursor range. It can wrap through
multiple lines without capturing the gaps between fragments. Source ranges retain their complete
affine; hover/focus paint and presentation motion reuse original glyph allocations. Anchor bounds
are owner-projected leaves with empty Taffy footprints, not separately measured words. Shared
selection and Copy/Select All commands use the same source buffer. Placeholders retain text
selection/cursor behavior but are excluded from Tab and semantic activation. A failed-first
regression caught focus registration accidentally restoring a placeholder's focus capability;
final policy is now applied after all input handlers. Another caught the overlay losing its text
cursor. Pointer selection on a placeholder routes to the text owner for native copy commands.

`configure` is an explicit structural paragraph replacement, submitted as one native DynSlot
candidate; its receipt reports commit/rejection. Construction failure leaves the previous glyph
source and anchor callbacks intact. Source changes replace inner native nodes; the outer formatter
owner remains stable. Hover/focus/theme changes do not call configure or recreate those nodes.
Application navigation is supplied once through TextLinkEvents; the library never opens URLs.

The descendant recipe remains weak and window-local. Accordion content decorates descendant
anchors at a 3px underline offset and foreground hover. `ItemDescription::prose_context()` supplies
the pinned direct-child recipe: 4px offset and primary hover. Nested groups are explicitly retained
in the content tree, so their anchors do not accidentally acquire a direct-child rule. Actual
native ancestry still gates the formatting host; unrelated/retired/foreign contexts cannot style
or replace a committed paragraph. Standalone TextLink uses the same recipe selection. A scope
retires at either Rust-provider drop or native-node/window retirement. The failed-first lifetime
test caught a node cleanup lease keeping a dropped ItemDescription provider's context alive;
retiring at both ownership boundaries fixes the cause without relying on later node cleanup.

```rust
use gfx_ui_shadcn::prose::{InlineContent, InlineLink, InlineNode, TextLinkEvents};

let content = InlineContent::new([
    InlineNode::text("Read "),
    InlineNode::Link(InlineLink {
        id: "notes".to_owned(),
        href: Some("#notes".to_owned()),
        accessible_name: None,
        children: vec![InlineNode::text("the release notes")],
    }),
])?;
let receipt = inline.configure(
    ctx, &theme, Some(&description.prose_context()), content,
    TextLinkEvents::new(|destination, event| navigate(destination, event)),
)?;
```

### Evidence and remaining fidelity

`examples/item_inline_links.rs` exercises all 16 retained browser cases in Nova/Vega and
light/dark: **64 actual native captures**. Every paragraph box matches the pinned browser record
within 0.03px, including mixed fonts, whitespace, hard breaks, explicit heights and empty content.
Every case containing links also verifies Space does not navigate and Enter invokes the host.
The permanent semantic tests cover fragment hit gaps, rotation, presentation motion applied once,
immutable source/glyph allocations, context selection, atomic validation and empty/placeholder
behavior. `tools/compare_item_inline.py` checks source hashes and input completion and produces
[the native/browser contact sheet](screenshots/item-inline-links-comparison.png).

`Text::inline_range_geometry` now supplies actual owner-font content fragments instead of
selection leading. All native link top/height observations in the 64 captures match within
0.03px. The independent `text_inline_fonts` regression also matches 24 actual Chrome
measurements: six sizes, normal/semibold weights and larger styled children. The query retains
original glyph allocations and does not reshape or alter selection. The
[CSS inline height rules](https://www.w3.org/TR/CSS22/visudet.html#inline-non-replaced) distinguish
font content from line-box height; no fixed 2px offset or 4px height reduction is encoded.

This is not complete browser inline parity. `compare_item_inline.py --strict-anchors` additionally
requires every horizontal bound and currently fails the RTL Hebrew link: native width
85.1416015625px versus browser 75.578125px. Chrome's platform-font query reports Arial for nine
Hebrew glyphs and Inter for one space. The shared native fallback/cascade contract still needs
verification; changing fragment height must not hide a glyph-width difference. The ordinary
comparison retains those deltas while gating all paragraph boxes and anchor verticals.
Full multi-fragment auto outlines, selection across arbitrary native widget hosts and full text
raster parity remain unverified. Component status stays in_progress.

### Revealing clipped native links

An ItemDescription prose context carries a weak geometry reader of its actual native root.
An explicit InlineText paragraph uses that root's padding viewport, rather than assuming that
the shaped two-line intrinsic height is the visible area. Native Tab and keyboard-visible
programmatic focus reveal a newly focused clipped link in that viewport; fully visible links
retain the current scroll. Pointer focus retains the existing scroll. Oversized wrapped links expose the
near edge, smaller targets are centered when needed, and scroll is limited by the original full
source bounds and trailing padding. A larger explicit viewport clears a now-invalid old offset.

The scroll changes only a local affine on the retained Text. Native link fragments, pointer hits,
selection and focus paint project that same source. No text is replaced, no font/layout metrics
are changed, and the shaped glyph allocations and line-clamp resources are reused. Scrolling
follows the clipping owner's axis even when content is independently rotated. A sub-micro-unit
numerical guard prevents cancellation noise at a stationary affine endpoint from requesting
endless frames. The scope/reader retires with its actual provider; an unrelated or retired
context cannot move this paragraph.

The failed-first semantic regression recorded native 0px versus actual browser 42/2/21/35px
in four clipped cases. All source focus positions now match. Independent browser capture covers
48 scenes / 78 states at 1x, 1.25x and 2x device scales; native Release checks cover prepared-run
reuse, explicit-height resize and transformed content. The real-window matrix checks **64 native
scenes and 40 actual Tab focus states**, including first-Tab source-text skipping and Enter-only
navigation in light/dark Nova/Vega. The ordinary comparison gates every focus scroll offset and
anchor vertical box. [Actual focus comparison](screenshots/item-inline-focus-comparison.png).
This covers the explicit paragraph/context composition. A remaining modality gap is programmatic
focus that suppresses the keyboard affordance: the browser still reveals the link, while this
adapter currently tracks the visible-focus state. Native FocusOrigin must distinguish that case
from pointer focus independently of ring paint. General native ancestor scroll chains, arbitrary
host/child merging and full multi-fragment outline conformance also remain open.
