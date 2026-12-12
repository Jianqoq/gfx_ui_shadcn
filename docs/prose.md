# Native prose descendants

`prose::Paragraph<W = Text>` is a native paragraph block, not an Accordion-specific spacer.
Its root has the native Paragraph accessibility role, no default focus or activation target,
full block width, transparent paint and zero preflight margin. Typed content keeps its own
layout and interaction declarations. Only intrinsic DynChildren/DynSlot hosts use block flow.

Accordion Content automatically supplies its descendant recipe through actual native ancestry.
Callers configure ordinary typed or dynamically mounted content without passing the Panel context:

~~~rust
paragraph.configure(ctx, None)?;
paragraph.content.text("Native paragraph".to_owned());
~~~

The optional explicit panel.context().prose() context remains available when a caller needs
an existing scoped binding. It is not required to activate source descendant selectors.

This applies the source `[&_p:not(:last-child)]:mb-4` rule: a paragraph receives 16px bottom
margin only within that owner's actual native ancestry and when it has a following source element
sibling. Ordinary and display-hidden siblings count. Literal text and render-null nodes do not
affect the last-child selector, and assembly hosts expose their authored children. Appending,
removing and reordering real dynamic children updates the result. A later explicit StyleExt
margin declaration remains authoritative even after topology changes.

Contexts are weak and window-local. Configuration rejects foreign/retired contexts before
replacing the current binding; equal numeric element IDs in different windows do not identify
the same owner. A cleanup Drop lease retires the source on node removal and on whole-window
context destruction, even if application code retains the source widget. An already-bound
paragraph clears the retired source's spacing on its next preparation. Resolution is cached by
native structural generation, source element revision and scope liveness, with changed-value
publication only.

Alert title and description opt into automatic descendant recipes. Paragraph, TextLink and
InlineText discover those rules through their actual layout ancestry, including nested authored
containers. A title supplies link decoration and a description also supplies paragraph spacing.
The nearest applicable declaration wins per property. Existing explicit-only scopes still use the
supplied context. The window owns the automatic registry, and weak registrations retire with
the native owner, a rejected construction candidate or the Rust provider. Registry revisions
allow replacement or retirement to update already mounted readers even without a topology change.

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
policy, not Taffy coordinates or the link's measured box.

### Retained link activation

Reconfiguring a standalone `TextLink` used to drop every event on its root. This removed
application callbacks even on first setup and let a later navigation bypass the caller's
veto. The anchor now replaces only its own scoped handlers. An authored `on_activated`
handler can call `prevent_default()` to suppress host navigation for one activation.
`prevent_component_action()` leaves the navigation default available.

Dialog and passive popup actions use the same anchor setup and register their action in
the component phase. An authored handler can veto that action with
`prevent_component_action()`. An anchor without a destination can still receive the
popup's pointer action while staying outside the Tab order. Rebinding to a new action
releases the prior callback, including when switching between a placeholder and an empty
destination. The widget keeps its identity and its independently registered observers.

`reference/prose-links.tsx` composes the pinned official Accordion and Button with native browser
anchors, including a non-navigable placeholder and descender-heavy text. Browser and native
scenarios verify Enter/Space, Tab skipping, cancellation after an href/placeholder round trip
and a fresh local counter after Accordion close/reopen. `compare_prose_links.py` compares 28 actual
boxes, 16 underline bars, hover colors and the source auto-focus bands across light/dark Nova/Vega.
The default-name regression failed first: raw native Text does not imply browser name-from-content.
The component now publishes its name explicitly; the scene's output also declares its native Status.

`TextLink` remains a standalone text-labelled anchor. The shared formatter below handles mixed
inline content without allocating a second word layout. Complete four-part/polymorphic Accordion
acceptance remains unverified; these checkpoints do not permit retiring the App's old library.


## Literal source text

`TextNode` uses one native Text owner for a consecutive run of literal source strings.
It shares the anonymous literal whitespace formatter with Badge. Whitespace-only
runs reserve no flex item or gap. The formatter preserves nonbreaking spaces and
uses the installed browser's segment-break treatment next to zero-width spaces.
Nonempty runs expose their displayed accessible text and remain transparent to
source-element edge selectors. Setting new text keeps the same native owner.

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

The descendant recipe remains weak and window-local. Accordion content and Alert prose decorate
descendant anchors at a 3px underline offset and foreground hover. `ItemDescription::prose_context()` supplies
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


### Native controls between text runs

An `InlineNode::Widget` reserves space for a retained native control in the same paragraph.
Pass one `InlineWidget` factory per key to `configure_with_widgets`. An unmatched or repeated
binding is rejected before a replacement is queued. A factory failure returns a rejected
receipt and preserves the previously committed controls, text and navigation handlers.

An inline host is outside the paragraph's Taffy flow. It first takes its own native
layout size, then contributes that width, ascent and descent through the renderer's
prepared text layout. `InlineWidget::new` uses the bottom edge as the baseline.
`InlineWidget::with_text_baseline` accepts a selector for a descendant `Text` and uses
its first prepared baseline. The same glyph layout resolves wrapping, writing direction
and placement. An object stays whole at a wrap boundary. Its real widget owns painting,
pointer activation, keyboard focus and accessibility. Control and link focus order
follows their position in the paragraph. Text-only labels omit generated object markers
because the control has its own accessible node.

Width changes reflow the text around the mounted control without reconstructing it.
A change to the control's measured metrics requests a layout retry before the frame
can be presented. Stable metrics reuse the existing inline measure and placements.
The [Card example](../examples/support/card_inline_widgets.rs) shows a real Badge and
Button with a native text baseline and an application-owned activation callback.
Browser-style selection and clipboard serialization across arbitrary embedded controls
need separate verification.

### Segment breaks across text leaves

The inline compiler now keeps the previous character, the pending space's source
style and anchor, and whether its run contains a segment break. A line feed next
to U+200B can remove the pending space across a link or nested span boundary.
Ordinary spaces still collapse to one. Chromium restores a preceding space when
a wholly collapsible later text leaf contributes no layout item. Keep that
space's original source metadata. After a removed segment break, a later text
item or separate inline scope can introduce its own space. An explicit Break
resets the pending run.

Previously the compiler emitted a space at the next visible character for every
pending run, without recording whether the source contained a segment break.
This inserted a visible gap and extended an adjacent link's source range.
The compiler now shares the segment-break decision with the literal TextNode
and builds anchor ranges from the resulting text. The browser regression
`node reference/check-card-inline-whitespace.mjs` checks rendered text,
width and link bounds in both Card title and description, across Nova/Vega
and light/dark. The native `cards` integration test uses the real components
and compares the committed paragraph and link bounds with an explicit control.
An exhaustive short-run differential used the public Rust InlineContent API
against 9,216 rendered Chromium strings, including adjacent text nodes and
independent span scopes. All outputs matched. The browser version was
158.0.8127.108 and the capture SHA-256 was
`5bf48a689516a1eda96df35f1ccbfa51e65cf67c01a6927beddfc755e848886b`.
[CSS segment-break rules](https://www.w3.org/TR/css-text-3/#line-break-transform) ·
[Chromium's whitespace processing](https://chromium.googlesource.com/chromium/src/+/main/third_party/blink/renderer/core/layout/inline/inline_items_builder.cc).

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

The Windows theme now supplies Arial as the preferred fallback for Hebrew. The affected
link originally measured 85.141602px natively and 75.578125px in Chromium. Chromium reports
Arial for the Hebrew glyphs and Inter for the space. The same link now measures 75.571289px
in each of four Nova/Vega light/dark native windows. The native regression exercises the real
ItemDescription composition and checks the original link text, destination and bounds.
The focus and reveal regressions also compare the revision and glyph allocations of the
read-only prepared layout. Taking an editable buffer in those checks would retire the
fallback projection before focus, inducing an extra reflow during the test.

`node reference/capture-inline-descriptions.mjs --verify` reproduces the frozen 64 browser
scenes and 228 states. Build the matching `item_inline_links` Release example. Capture each
case with `SHADCN_CAPTURE=1` and the corresponding `SHADCN_INLINE`, `SHADCN_STYLE` and
`SHADCN_MODE` values. `python tools/compare_item_inline.py --strict-anchors` checks all four
edges of 40 initial and 72 focused link boxes. The maximum deviation is 0.029297px. The
comparison writes the refreshed contact sheets into `artifacts`.

The remaining work includes selection across arbitrary native hosts and per-pixel text and
focus paint. See [Windows font policy](card-font-fallback.md) for the actual rendered faces
and [the current focus comparison](screenshots/item-inline-focus-comparison.png).

### Revealing clipped native links

An ItemDescription prose context carries a weak geometry reader of its actual native root.
An explicit InlineText paragraph uses that root's padding viewport, rather than assuming that
the shaped two-line intrinsic height is the visible area. Native Tab and programmatic focus,
with either keyboard-affordance setting, reveal a newly focused clipped link; fully visible links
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
This covers the explicit paragraph/context composition. General native ancestor scroll chains,
arbitrary host/child merging, full outline raster conformance and monitor-DPI transitions remain
open. The ownership/affordance correction below extends this composition's input coverage.

### Focus ownership is independent of the painted ring

The former reveal lookup scanned `Control.state.focused`, a palette flag derived from
`Focused.focus_visible`. Real native programmatic focus with a hidden affordance therefore owned
the link but left the paragraph at 0px; the actual browser revealed the wrapped link at 2px.
The failed-first `item_inline_links` native automation scenario reproduced precisely that state:
`focused=true`, `scroll=0`, and a failed 2px expectation. This is a root state-model correction.

One private InlineOwner now shares the Text selection owner and a single paragraph reveal target
between native anchor leaves. Focused/Blurred events update that target using immutable
FocusOrigin. Pointer focus retains scroll; programmatic focus reveals independently of ring paint.
Keyboard navigation does likewise. A late blur only clears its own reveal target, and hidden-focus
changes explicitly request a redraw even when palette state stays identical. Rings still read
Control's visible-affordance state. Existing palette consumers retain that meaning; reveal no
longer interprets it as native ownership. No per-anchor reactive focus allocation is added.
Prepared glyph addresses and redraw flags remain unchanged in the browser-bound semantic test.

The published gfx_ui primitive adds `AutomationElement::focus_with_visibility(bool)` while
`focus()` keeps its visible default. Both use Programmatic origin through the ordinary deferred
focus transaction. The recordable action retains that flag through frame deferral, and target
validation, typing and accessibility defaults remain unchanged. Its Release regression checks
actual atomic requests. Cargo.toml and Cargo.lock use the published Core main revision.

`capture-inline-modality.mjs` records **148 actual browser scenes / 296 states**: all ten anchors
in seven retained link cases, both official styles/themes, 40 hidden-programmatic, 40 visible-
programmatic, 40 actual Tab and 28 physical pointer cases. Twelve hidden target/style combinations
have no initially visible pointer hit area; they remain covered by both programmatic and Tab
paths. Pointer actions use measured visible fragment coordinates, never locator auto-scroll.
The real native matrix repeats every recorded case. The comparison independently gates actual
native ownership, scroll, anchor verticals and focus-ring ink presence. It checks initial glyph
isolation, source/reference hashes and 760x540 physical captures; this modality matrix is at device
scale 1. The separate outline/scaling and 64-scene normal-text matrices are also rerun.

```shell
node reference/capture-inline-modality.mjs
cargo build --release --locked --features dx12 --example item_inline_links
# SHADCN_CAPTURE=1, SHADCN_OUTLINE=source, SHADCN_INLINE=<case>
# SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark, SHADCN_FOCUS_INDEX=<anchor-index>
# SHADCN_FOCUS_ACTION=programmatic-hidden|programmatic-visible|keyboard|pointer
python tools/compare_inline_modality.py
```

ScopeEntry/Restoration follow the retained non-pointer reveal policy in the semantic model test.
Full modal restoration/prevent-scroll policies and general ancestor scroll chains remain separate
unverified contracts. This checkpoint does not establish whole-Item or full browser equivalence.



### Fragment auto outlines and clipping

The former inline anchor painted one rounded bounding rectangle around every line fragment.
That closed off whitespace which is outside a wrapped link, and did not match the browser's
stepped contour. Its single translucent stroke also omitted the white outer paint visible on
dark surfaces. These are root paint fixes in the external library, not layout or glyph offsets.

`focus_outline::AutoOutline` now builds the boundary of each expanded fragment region by a
coordinate-compressed y-sweep. Overlaps and duplicate boxes produce one boundary; disjoint pieces
and holes remain separate contours with consistent winding. The inner/outer regions have 1px/2px
outsets, rounded corners and separate 2px strokes. The pinned source changes Neutral tokens
without setting CSS color-scheme: the actual browser reports `normal` in both token modes, so
its outer stroke is white in both. The algorithms are independently implemented from the
[Chromium outline paint contract](https://chromium.googlesource.com/chromium/src/third_party/+/refs/heads/main/blink/renderer/core/paint/outline_painter.cc)
and the [Skia corner-effect semantics](https://skia.googlesource.com/skia/+/d2b9e48baf1697760afc1dc8ea3ad40110b8cacc/src/effects/SkCornerPathEffect.cpp).

Only the focus path fits layout edges before the original complete affine. Glyph positions,
selection, pointer fragments and semantic bounds remain fractional. The Icon disables a second
path snap. Geometry is cached by source fragments and fractional layout-origin phase; integer
movement and theme changes retain the path allocation. Theme changes only recolor the draws.
Hidden focus cues build no paths. Empty geometry clears paint, and invalid geometry preserves
the previous valid model. No shaping, font queries, source replacement or extra Taffy allocation
is performed by outline preparation.

ItemDescription's source `overflow:hidden` remains authoritative. A focus outline reaching the
first/last visible line can legitimately be cut by that viewport, including when Tab reveals a
link. Both actual browser and native captures show it. Expanding the test viewport reveals the
remaining contour without changing the source's clip or line-clamp policy.

`reference/capture-inline-outlines.mjs` isolates paint by making glyphs, text fill and decorations
transparent while retaining metrics, the component, clipping and native UA outlines. The initial
frame must contain no ink; that check caught Chrome retaining the anonymous clamp marker's old
brush after a paint-only color mutation. The oracle recreates the same layout once after paint
isolation, retaining its final styles and checking the original geometry; production code and
the normal text oracle are unchanged.
Its permanent oracle contains **252 actual browser scenes / 612 states**: seven link cases,
Nova/Vega, light/dark, three device scales and original/expanded/fractional-origin viewports.
The native example exercises the same 252 scenes / 612 states with actual Tab and Enter/Space
input. Native 1x/1.25x/2x are **authored content affines**, not a claim about physical monitor-DPI
changes or font-cache transitions. The ordinary 64-scene text matrix also remains required.

```shell
node reference/capture-inline-outlines.mjs --verify
cargo build --release --locked --features dx12 --example item_inline_links
# SHADCN_CAPTURE=1, SHADCN_INLINE=<link-case>, SHADCN_STYLE=nova|vega, SHADCN_MODE=light|dark
# SHADCN_OUTLINE=source|expanded|fractional, SHADCN_OUTLINE_SCALE=1|1.25|2
python tools/compare_inline_outlines.py
python tools/compare_inline_outlines.py --strict-geometry
```

Chromium 158.0.8127.108 reproduces the pinned Chromium 156.0.8078.80 measurements for all
252 scenes and 612 states. The strict gate now passes every state, including horizontal bounds,
focus reveal and contour coverage within one logical pixel rounded out to device pixels. The
largest font-box deviation is 0.029297px. At 1.25x in the original viewport, the wrapped link
has one 48px run on the outermost top clip edge in Chromium across all four profiles.
The same run appears in a Chromium CSS scale(1.25) control at device scale 1. The comparison
retains the clip-edge counts and the full RGB deltas.

Per-pixel clip-edge and curve antialiasing, physical monitor-DPI changes and the standalone
TextLink focus skin remain under review.

The six permanent regressions cover stepped gaps, overlaps/duplicates/input order, holes,
point contacts, empty/invalid/fractional/large geometry, atomic rejection and retained path reuse.
A failed-first half-pixel regression also caught language `round()` expanding a box by 1px when
its local edges crossed zero. Browser layout rounds half ties towards positive infinity; the
shared path fitter now keeps the correct extent through positive/negative integer translations,
without modifying text metrics. See the [primary layout rounding rule](https://chromium.googlesource.com/chromium/src/+/96b04b8744c3300c980cd87bc41cc3444d463fb0/third_party/blink/renderer/platform/geometry/layout_unit.h).
[Actual outline-only comparison](screenshots/item-inline-outline-comparison.png) 路
[Actual text and focus comparison](screenshots/item-inline-focus-comparison.png).


## Container-specific direct anchor recipes

Direct-child matching does not determine the visual recipe by itself. MarkerContent applies a
3px underline offset and foreground hover to direct anchors; ItemDescription retains 4px and
primary hover. The shared context stores ancestry, offset and hover target independently. Nested
inline groups preserve actual anchor ancestry instead of flattening them into direct matches.

A context provider belongs to the content node's lifetime. Reconfiguring the same node must retain
that provider so already mounted TextLink/InlineText descendants keep their weak recipe. Native
node/window removal retires it; neither a copied weak context nor a retained child may keep it
active after removal. Marker follows the existing ItemDescription initialization pattern. See
[Marker](marker.md) for the regression that first failed on premature provider replacement.


## Automatic direct-child link scopes

EmptyDescription uses a constructor-owned automatic direct-link scope: offset 4px, primary
hover, no paragraph spacing and no clipping viewport. Explicit-only Item contexts keep their
existing behavior. For automatic scopes the nearest applicable declaration wins: rejecting a
non-direct anchor must continue searching outer scopes rather than suppress their descendant
rules. Only after that search does the existing explicit-context fallback apply.

The scope is retained by its actual native container rather than rebuilt during configuration.
The window-local weak registry and owner cleanup therefore cover static and runtime children,
reparenting, rejected construction, provider removal and whole-window teardown. Unchanged
topology, scope, source-presence and tag keys skip ancestry lookup. Pointer paint and palette
updates retain the same prepared links. Automatic descendant rules resolve the physical source
parent, flatten native-only assembly hosts, and stop at detached Portals. They follow the authored
source tag independently of the accessible role. Comparing immediate native parent IDs previously
lost valid direct-child styling behind an assembly host. A live regression changes the carrier,
Portal and tag without rebuilding the link. The other EmptyDescription regressions cover native
color resolution, direct and outer precedence, caller customization and dynamic commitment.

When InlineText is the authored source part itself, as in a composed AlertDialogDescription,
its projected anchors see the part's own scope. A separate TextLink still searches its physical
ancestors. Inline groups determine whether each anchor is a direct child.

## Passive rich captions and shared selection policy

InlineText formats its content once and preserves native anchor surfaces. Before layout it reads
the SDK's cached TextSelectionPolicyReading for its actual Text owner. Native Button hosts suppress
the anonymous caption's local text hit/focus target unless an authored user-select:Text explicitly
restores it. ARIA role alone does not imply a native host. Hyperlinks retain their independent
interaction, and ordinary inline content retains local selection. The same reader uses the SDK's
existing inheritance algorithm, invalidated by native topology or selection-policy revisions.

This fixes a real custom Accordion Trigger caption that took pointer focus and prevented the
parent button from closing. It does not replace the rich caption with a plain label, remove
selection commands, remount content or reshape on hover/focus. A failed-first local regression
checks hit routing, public focus capability, explicit Text restoration and stable semantic identity.
The rich Accordion scene also exercises the actual OS pointer/keyboard path.

Panel now owns an automatic descendant ProseScope at construction. Both Paragraph spacing and
nested text/inline links discover it without manual context plumbing, including late body factories.
Two failed-first tests prove the missing inherited recipes. The shared native retirement action
runs once on explicit node removal or whole-window context destruction; a retained AccordionItem
cannot keep its application callback alive after that window closes. This is ownership and source
selector behavior at the shared seam, not a layout compensation.
