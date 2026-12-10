# Marker

Pinned source: shadcn/ui Base `24a16429815cc4d691f38b49d0f4ffc11a9daef4`,
`upstream/base/marker.tsx`, including `Marker`, `MarkerIcon`, `MarkerContent` and `markerVariants`.
Native implementation uses gfx_ui primitives directly. It neither reads nor wraps gfx_components.
The native Marker contract is verified on Nova and Vega in light and dark. Browser source
installation is used to capture the reference.

## Native composition

`Marker::configure(ctx, theme, MarkerProps)` declares the default, separator or border variant.
`variant_source` supports retained reactive changes. Root is an ordinary `DynChildren` surface:
caller children, native semantics and activation callbacks remain caller-owned. Source slot and
variant data participate in the common native data cascade; reconfiguration retires old bindings.
Foreign owner/window rejection happens before mutating current declarations.

Use `MarkerRender<W>` for the source's `render` slot. `MarkerSurface` exposes the
painted Rect of the caller's actual widget. The layout, data attributes, generated separator
boxes, border and caller-owned focus and activation all use that root. `Marker` still uses
a DynChildren root and its existing child handle. Caller width, color and other style overrides
can be applied to the configured root through ordinary native styling.

The pinned anchor-only selectors act on the actual source element tag. A source anchor gets a
3px-offset underline at rest and on hover, with foreground ink on hover. An anchor placeholder
gets the same styling even without an href. An unrelated root with the accessibility Link role
retains ordinary Marker colors and no underline. `MarkerRender<TextLink>` uses the authored
link's own native focus, keyboard and navigation behavior. Custom native surfaces can declare
their source tag through `DataAttributes::set_source_element`.

The original Marker recipe installed no root decoration. The skin now resolves the root's tag
through the shared structural index and supplies a paint-only underline at that root. The
renderer projects the decoration into in-flow text while preserving its originating color.
A caller's authored foreground still wins. The Marker text recipe uses its own same-root
overlay, so rebinding a wrapped widget's default style cannot erase the Marker recipe.

Marker and standalone MarkerIcon both provide a 16px fallback and inherited currentColor to
descendant SVGs. The previous convenience glyph was sized correctly, but a caller-authored
SVG inside a wrapper used its own intrinsic 24px viewbox. The fallback now resolves through
the shared SVG ancestry rules. Explicit SVG dimensions retain precedence, and sizing and paint
stay on the actual SVG.

Root owns source 14px/20px, muted foreground and left alignment, while family/weight remain
inherited. Root has full width, 16px minimum height, center alignment and an 8px gap. Border adds
only the source 1px bottom border and 8px bottom padding. Nova and Vega share this recipe.

Separator uses real generated flex boxes, exposed as `before`/`after` for native styling. Published
Core `eddf6e52c9565fd1fc32ee20d407ae3c7f10d0ac` projects their layout slots around arbitrary
authored children. It preserves numeric order and authored semantic/Tab/paint traversal without
changing official Taffy or compensating computed coordinates. Lines flex from zero basis, are 1px
high, use theme border color and retain the source 4px inner margins. Hidden variants release
slots and display no line boxes. They never become accessibility or pointer targets.

Marker reads the nearest authored layout direction through the shared direction scope. Before
this change the underlying flex row retained its local LTR default when a parent switched to
RTL. The actual root now consumes the inherited declaration and retains the same element and
handlers across direction changes. Taffy places the same children and generated boxes in inline
order. The separator margins remain physical left/right declarations, so they sit on the
outside of the generated lines in RTL. Marker text still has the source's physical left
alignment. An explicit LTR scope inside an RTL scope retains its direction.

Use the shared InlineText host for text, styled spans, line breaks and links within
MarkerContent. The standalone comparison combines a bold span, plain text, an explicit line
break, an embedded button and two links. The direct link uses the MarkerContent decoration.
A link inside an inline group keeps its own authored decoration. The native Tab order follows
the text sequence, and Space activates the embedded button.

`MarkerIcon` is 16px square and does not shrink. Its ordinary SVG convenience child inherits
currentColor. The entire icon subtree is excluded from accessibility, including custom semantic
children, matching aria-hidden. This does not disable caller input. Invalid SVG configuration is
rejected atomically before replacing the previous icon.

`MarkerContent` preserves min-width:0 and break-word wrapping. Any actual named Marker ancestor
with data-variant=separator supplies flex-none and center alignment; an intervening default Marker
does not reset that selector. Native data overrides affect selectors independently of variant
classes. Browser and native edge cases agree: a 300px content inside a 120px nested group shrinks
to 120px after overriding the outer data variant, not 96px, because the inner root retains its
source automatic minimum width. A physically detached Portal cuts off the named group selector.
Marker originally inspected logical ancestry, so a detached Content still received flex-none.
It now uses shared physical source ancestry. The regression compares nested and detached
Content in the same retained tree.

Actual direct-child anchors automatically use a 3px underline offset and foreground on hover.
Grouped deeper anchors and role-only non-anchors keep their authored styles. The viewport-backed
Prose scope previously supplied the recipe only through an explicit `prose()` context. It now
registers the same recipe for discovery through live source ancestry by standalone links and
InlineText. `prose()` remains available to give inline formatting an explicit clipping viewport.
Item metadata uses the same discovery with its own 4px/primary rule. The regression moves a
retained link into and out of a group and changes its source tag without replacing its semantic node.

## Evidence

`reference/capture-marker.mjs` executes the pinned official install transform and real browser
components. It captures Nova/Vega, light/dark, wide/narrow columns, all variants, icons, wrapped
phrases, long words, a standalone Content, nested groups and a caller-rendered button. Actual
pointer and Space activation count twice; decorative SVG descendants expose no image nodes.

`tools/capture_marker.py --exe <release marker binary>` runs the matching native windows.
`tools/compare_marker.py` verifies input hashes, complete/nonduplicate scenes, live phase order,
actual committed geometry, generated line widths/heights, activation, semantic exclusion and
paint samples. The latest matrix uses a caller-authored Rect as the interactive root and Tab
from the inline link into the button. In Windows UI Automation the root exposes ControlType.Button,
InvokePattern and keyboard focusability. The inline link exposes ControlType.Hyperlink, and
decorative image nodes are absent. Both engines leave button focus before sampling the resting
border, because Chromium's UA outline crosses that edge.

The 4 scenes and 20 states cover 1,560 part boxes, 424 generated-line checks and 24 solid
paint samples. Maximum raw geometry difference is 0.013671875px. All solid samples match
within two RGB levels. The matrix includes live LTR → RTL → LTR and all three variants.
It checks both separator edges against the browser's physical margins and verifies Tab
through both standalone links and the button. The 900 × 1140 viewport gives the extra two lines room to
fit without shrinking earlier flex items.

The authored-root capture adds 24 raster comparisons across resting and hovered anchors,
placeholders and role-only links. The paired scans verify the actual decoration row and text
ink. Both engines activate the actionable anchor on Enter and skip the placeholder on Tab.
Windows UI Automation publishes the authored anchor as Hyperlink with InvokePattern and the
role-only link as Hyperlink without InvokePattern. The placeholder is nonfocusable.

[Chromium actionable anchor](screenshots/browser-marker-nova-light-anchor-root-hover.png) ·
[DX12 actionable anchor](screenshots/native-marker-nova-light-anchor-root-hover.png) ·
[Chromium placeholder](screenshots/browser-marker-vega-dark-anchor-placeholder-hover.png) ·
[DX12 placeholder](screenshots/native-marker-vega-dark-anchor-placeholder-hover.png)

The independent scene must supply its browser body's 14px/20px font context. An initial native
fixture inherited default 16px/24px for standalone Content and wrapped into a different height.
The fixture now declares the same host context; the component continues to inherit normally.

The automatic link regression originally failed on the missing direct-child recipe. The new
`capture-marker-content-links.mjs` fixture and DX12 `marker_content_links` example exercise
rest and pointer hover on direct anchors, nested anchors and role-only links in all four profiles.
Across 48 sampled link regions, underline presence agrees and the strongest ink differs by zero
RGB levels. The largest link width or height difference is 0.011719px. Tab and Enter activate a
direct link, and a pointer click still activates a nested link. The DX12 links keep their UI
Automation identities across the pointer states.

Run `node reference/capture-marker-content-links.mjs`, build the `marker_content_links` Release
example with `dx12`, and run it with `SHADCN_PROFILE` set to each value from 0 through 3. Run
`python tools/compare_marker_content_links.py` to verify the paired captures.
A regression tests that distinction rather than forcing Root typography on standalone Content.

`tests/marker.rs` verifies source hashes/coverage and retained real compositions. Internal semantic
and edge tests cover slot/data identity, all generated variants, ancestor overrides, retired and
replaced bindings, foreign context rejection, arbitrary icon semantics and atomic invalid SVG.
The Prose test independently covers direct-only 3px/foreground versus Item 4px/primary.

A focused regression first reproduced a retained-child lifetime bug: Content configure replaced
its Prose provider and invalidated the weak context already held by a native TextLink. Content now
creates that provider once at node initialization, like ItemDescription. Reconfiguration retains
its identity; actual node/window retirement releases it. This fixes the ownership root cause,
not a paint refresh workaround. The regression covers both reconfiguration and actual removal.

Reference generation now derives all 64 names from the pinned registry rather than a partial,
manually maintained list. This removes an unnecessary generator edit for every newly implemented
component. The affected official browser oracles are rerun; their source hashes are not simply
rewritten to silence stale-input failures.

## Keyboard focus outline

TextLink previously painted a single translucent ring. The Chromium reference has an additional
white contrast stroke, visible on dark backgrounds. TextLink now projects the shared
`AutoOutline` around its committed border box and uses the same keyboard focus state. The
projection follows the target transform, contributing neither layout size nor a hit or
accessibility target. Caller-provided roots still own focus behavior. Marker has no source animation.

`reference/capture-marker-focus.mjs` captures the official anchor before and after Tab.
The native `marker_focus` example captures actual Tab and blur at 100% on the Windows display.
The same production outline is also rendered offscreen at 100%, 125%, 150% and 200%. Run
`tools/compare_marker_focus.py` after the four Nova/Vega light/dark runs to compare all
20 native/reference pairs. Focus bounds match and the maximum straight-edge RGB delta
is one channel level. DX12 and Chromium anti-alias rounded corners differently. The report
records the full contour error as well as the four straight transects.

[Chromium keyboard focus at 100%](screenshots/browser-marker-focus-nova-dark-100-focus.png) ·
[DX12 keyboard focus at 100%](screenshots/native-marker-focus-nova-dark-live-focus.png) ·
[Chromium focus at 125%](screenshots/browser-marker-focus-vega-dark-125-focus.png) ·
[DX12 focus at 125%](screenshots/native-marker-focus-vega-dark-125-focus.png) ·
[Focus comparison](screenshots/marker-focus-comparison.json)

The release native matrix is paired with the
[geometry and interaction report](screenshots/native-marker-comparison.json).
