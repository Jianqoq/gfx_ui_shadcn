# Native Bubble parts

BubbleGroup, Bubble, BubbleContent and BubbleReactions are four independently authored native
parts. Their actual root containers preserve arbitrary caller content; no part creates another
public part. Nova/Vega currently use identical official Bubble rules. The seven variants are
Default, Secondary, Muted, Tinted, Outline, Ghost and Destructive, with Start/End alignment.
The default parts are passive containers and install no activation or focus semantics.

## Structure and live styling

Variant paint applies only to Content that is a direct child of Bubble. End alignment follows
all matching Bubble group ancestors, including across ordinary wrappers and nested Bubbles.
A window-local part index computes these actual tree facts, caches stable structures and drops
registrations with owner lifetime. Variant/alignment, palette and radius sources are reactive.
Reconfiguration retires old inputs without changing child IDs or application-owned state.
Foreign-window and retired configuration fails before replacing live bindings.

Content uses the source's fit-content/max-width/min-width rules, 14px text, relaxed 22.75px line
height, padding, transparent border and rounded clip. Ghost removes padding/radius while preserving
the Content border. Root width is capped at 80%, except Ghost's full-width cap. Tinted paint derives
OKLab lightness and chroma from the current primary token, preserving hue. Unspecified foreground
continues to inherit native parent text color rather than resetting it to a palette default.

Reactions has its own actual native alias root and external ring. Top/Bottom and Start/End are
live sources. Its 75% vertical translation uses the settled measured height through the normal
layout/paint lifecycle. A failed-first public regression showed that relying on a platform layout
event left the semantic/offscreen path at an untranslated position. Reading native layout in the
alias's post-layout hook fixes the root cause and also updates when caller content changes height;
there is no fixture offset, second layout node or data-dependent height constant.

An independent source-recipe regression caught an incorrect rounded-xl multiplier (1.2 instead
of the official 1.4 radius token). The same recipe now drives real paint and the browser-derived
radius, padding and color checks. Low-alpha color comparisons use premultiplied coverage because
Canvas unpremultiplication loses precision; this does not change product blending rules.

## Published source attributes

Every part publishes its source `data-slot`; Bubble additionally publishes live `data-variant`
and `data-align`, and Reactions publishes live `data-side` and `data-align`. Caller attribute
providers retain their normal override priority. Reconfiguration retires the previous input
observers. This fixes a root cause discovered by composing real Bubble and Message parts:
Ghost painted correctly inside Bubble but Message's descendant selector could not see it,
so Header and Footer retained incorrect horizontal padding. The regression uses the real
native components and repeatedly changes the variant without remounting their children.

The source keeps the recipe and effective attributes independent. The Bubble variant prop
selects direct-child paint. The effective data-variant="ghost" declaration selects the full
width cap, and data-align="end" selects its end alignment. An explicit removal restores the
80% cap even with the Ghost variant prop. Native width now follows the same live attribute
index as alignment, while the recipe still comes from the parent's variant prop.

For custom BubbleContent roots, configure_render_with accepts BubbleContentRenderProps with
the source tag, caller attributes and rendered-element attributes. The latter layer wins per
key, and Attributes::without represents an explicit removal. Changing the layer keeps the
native button or link identity and its interaction policy. A rendered data-slot override can
turn off the parent's direct-child rule while preserving the BubbleContent base geometry.

Use node reference/check-bubble-source-selectors.mjs for 52 source-derived cases across
Nova/Vega and light/dark. It includes raw direct and wrapped children to show the browser's
structural matching boundaries. The native comparison in src/bubble/tests/selectors.rs covers live
width, recipe and render-attribute precedence on retained roots.
## Inline layout direction

The Bubble parts read the current layout direction from their visual scope. This fixes
the original native roots staying left-to-right under a right-to-left parent. Logical
start/end alignment and the reaction row's child flow follow the authored direction.
The reaction row itself keeps the source's physical insets: Start is 12 px from the
left and End is 12 px from the right. The source's button caption remains physically
left-aligned. Ordinary text and links inherit inline start, and a nested LTR declaration
overrides its parent. DirectionProvider alone sets behavior context as in the source.

The Chromium fixture covers 72 combinations of six scenes, a live LTR-to-RTL-to-LTR
sequence, and Nova/Vega in both color modes. The native regression compares all five
part boxes and the text position after each change, and checks retained part identity.
Fixed author sizes isolate the direction rules from the intrinsic-width discrepancy
documented below. Mixed-script shaping and additional display scales remain separate.

To reproduce, run node reference/check-bubble-inline-direction.mjs --capture and
cargo test --release --locked --features dx12 --test bubble_inline_direction.

## Real buttons in the reaction row

Reactions use the source element to match :has(button), independently of accessibility
role, disabled state and CSS visibility. Select's ordinary trigger remains a button
with a combobox role. A span trigger contributes no button. The Combobox chip removal
control contributes a button only while showRemove includes it in the source tree.
Earlier native controls omitted these declarations, leaving both kinds of reaction row
at 6 px horizontal and 2 px vertical padding. The shared element and presence providers
make the existing source selector apply to both controls while keeping their owners.

The pinned browser report covers ten Select and Combobox combinations in each of the
four Nova/Vega color profiles. The native test compares all four insets and retains
the trigger, chip and removal owner across the five live phases.

Reproduce with node reference/check-bubble-control-source-tags.mjs --capture and
cargo test --release --locked --features dx12 --test bubble_control_source_tags.

The navigation trigger contributes a button even when disabled or CSS-hidden. Pagination's
numbered, previous and next links retain their anchor identity even though they use Button's
native paint. This fixes 172 tag or padding differences in the failed-first native test.
A caller-rendered span suppresses the trigger's button declaration without remounting.
Run node reference/check-bubble-navigation-source-tags.mjs and the Release library test
navigation_source_tags_match_browser_reaction_padding. The source records 100 comparisons
across the four palettes, five control parts and five live phases.

## Nested reaction positioning

The source places BubbleReactions relative to its nearest positioned box.
Bubble establishes that box and BubbleGroup follows the source's static position.
An authored relative wrapper can still establish its own containing block.
The renderer converts Taffy's containing-block-relative coordinates before
accumulating native parent positions. This fixes duplicated wrapper margins in
paint, hit testing and accessibility.

The browser fixture records 60 combinations across Nova, Vega, light and dark.
Release tests compare 36 group and custom wrapper cases plus 24 cases inside
BubbleContent. They cover pointer targeting, explicit positioning, and
reconfiguration. BubbleContent uses the source default static position
and its containing-block-aware clip.

Reproduce the browser fixture with node reference/check-bubble-positioning.mjs
--capture. Run cargo test --release --locked --features dx12 --test
bubble_positioning for the native geometry and pointer checks.

## Reaction stacking

The source places reactions at stacking level 10. The native reaction root uses that level for
both rendering and hit testing. This keeps a reaction button above a later overlapping peer
at the default level. An authored peer at level 11 wins the same point. Changing either level
preserves the source child order. The native and Chrome regressions cover both top and bottom
positions, then restore the default level to exercise the invalidation path.

## Reaction padding

The source removes reaction padding when a mounted button is anywhere in its physical
descendants. Passive reactions use 6 px inline and 2 px vertically. A disabled button or a
button with display none still counts. Passive padding returns when a button is removed from the
source tree or moves into a separate Portal. Native aliases publish tags independently of
data-slot and accessibility role. Custom native roots can use DataAttributes::set_source_element with SourceElement::Button.
The effective tag follows the same alias precedence as source attributes.

The old recipe always applied passive padding. The new layout depends on retained source
topology and element declarations. Style preparation computes the button descendants once per
source or topology revision, before native layout. The layout regression and pinned browser
fixture exercise removal, nested buttons, disabled and hidden buttons, and different physical
parents. Button, Toggle, DialogButton, standalone ComboboxTrigger, TabsTrigger, AccordionTrigger,
CollapsibleTrigger and AttachmentTrigger publish native button identity.

With SHADCN_CAPTURE_BUBBLE_REACTION_PADDING=1, the DX12 Bubble example measures two
wrappers of 36 × 24 px. The passive reaction occupies 48 × 28 px. The interactive reaction
occupies 36 × 24 px and exposes its real focusable, invokable button. All four Nova/Vega
palettes pass. The Chrome reference checks seven topology and presence cases per palette.

## Message alignment

The root Bubble follows an end-aligned Message ancestor across caller wrappers. The selector
uses effective source alignment from the actual Message root, including caller overrides.
Renaming data-slot does not change the source styling group. An unrelated wrapper with those
same attributes cannot stand in for the Message group. A Portal creates a separate physical
source tree, so a Bubble inside it does not inherit alignment from beyond that boundary.

Previously Bubble only used its own configured alignment, leaving a start-aligned Bubble
on the wrong side of an end-aligned Message. The layout regression changes both inputs,
checks the settled relative x coordinate and confirms that the Bubble keeps its native ID.
The pinned Chrome fixture exercises the same offsets in Nova and Vega, in both color modes.

## Native action composition

Use BubbleContentRender<DialogButton> or BubbleContentRender<TextLink> for interactive
content. Configure the native root first, then call configure_render(ctx, theme,
SourceElement::Button) or configure_render(ctx, theme, SourceElement::Link). Custom
widgets can implement BubbleContentSurface when their paintable Rect shares their
native ID. BubbleContent::configure applies the passive recipe.

The adapter styles the actual native root. An extra nested surface would change the
direct-child selector, split the focus and layout bounds, and let a second focus outline
appear. The native control retains activation, link destinations, disabled state and the
accessible name. The adapter observes hover and keyboard focus separately from input
capabilities, so disabled buttons and href-less anchors still get the source hover color.
Glyphs and surrounding content inherit the color from the action's actual source ancestry.
Variant colors animate through gfx_ui::motion. The external 3 px focus ring is an
independent paint layer, keeping the action bounds stable.
## Browser action contract

The pinned BubbleContent render produces one actual div, button or anchor. Button and link use the
same variant paint recipes. The source applies hover colors for disabled buttons and anchors
without href, while sequential focus skips both. Enter activates a button or navigable link.
Space activates only the button. Visible keyboard focus paints a 3 px ring and uses the ring
token for the border. Color transitions use 150 ms and cubic-bezier(0.4, 0, 0.2, 1).

The reference script captures seven variants in all four Nova/Vega palettes. Its source-hashed
fixture records idle, hover and focused paint, plus the two non-tabbable cases in each palette.
Use node reference/check-bubble-content-action.mjs --write-fixture to reproduce it.

The DX12 acceptance runs all 23 hover targets and 14 Tab targets across Nova and Vega in
both color modes. It tests Enter/Space on the real controls and clicks each inactive
target to confirm the activation counter stays unchanged. The 296 RGB samples differ
from Chromium by at most one channel unit. All measured widths and heights are within
0.015 px. The initial comparison isolated four disabled-hover failures to the renderer's
native availability gate. Opting visual hover into the regular hit pass fixes that gate
while disabled activation, raw mouse movement and focus remain unavailable.

Run node reference/check-bubble-content-action.mjs --capture, then run the Release
example bubble_content_actions with SHADCN_CAPTURE=1 for both styles and color modes.
Use python tools/compare_bubble_content_actions.py with Pillow to compare the captures.

![Native disabled Bubble action on hover](screenshots/native-bubble-action-nova-light-disabled-button-hover.png)

![Official browser disabled Bubble action on hover](screenshots/browser-bubble-action-nova-light-disabled-button-hover.png)
## Long text and intrinsic width

BubbleContent inherits the pinned CSS overflow-wrap:break-word policy for its ordinary text,
buttons and links. Definite widths can split an oversized token after ordinary line breaks
are considered. Min-content measures whole words, and max-content uses unconstrained sizing.
The native renderer shares shaped paragraphs for intrinsic measurement and preserves the
original text bytes and the actual widget through width changes.

The Chromium oracle checks 288 combinations across four palettes, three root types, six
sizing states and four samples, including combining marks. The retained native comparison
checks exact source rows and logical size. The constrained text-layout comparison fixes the
test surface to the measured browser inline width. The default-sizing comparison keeps the
component's source fit-content and percentage limits. Both native comparisons match all
288 sets of visual rows and line heights. Matched widths differ by at most 0.0098 px.

The original native Word mode left long tokens on one clipped row. The new renderer
BreakWord policy fixes text wrapping and retains min-content even when a long token can
break in a placed line. The independent Taffy 0.15.1 fit-content difference remains visible.
The constrained natural widths differ by up to 39.8340 px across this matrix.
For example, a 100 px Chromium bubble becomes 87.981445 px for the ordinary-sentence sample
in native layout. The reduced official dependency reproduction in [Message](message.md)
fails with the same mechanism. The component continues to use its authored fit-content.
Using max-content with a 100% cap fixes the stock wrapping matrix, but changes the authored
margin behavior. With a 125 px host and 10 px inline margins, Chromium's original BubbleContent
is 87.984375 px wide and the proposed max-content version is 100 px wide. Keep the pinned
fit-content declaration and the regression for the existing dependency difference.
[CSS intrinsic sizing rules](https://www.w3.org/TR/css-sizing-3/#fit-content-size)

To reproduce, run node reference/check-bubble-wrap.mjs --capture and
cargo test --release --locked --features dx12 --test bubble_wrapping. The ignored
bubble_natural_fit_content_matches_browser_at_every_width test can be run explicitly
to probe the upstream layout difference.

## Accessibility

BubbleContent and BubbleReactions supply a native text scope for visible passive descendants.
Plain authored text and reaction counts were previously absent from Windows UI Automation
because the container created no text scope. The captions now appear as static text without
adding Tab stops or invocation. Hidden reactions remain outside the accessibility tree.
An explicit control name and the control's activation remain owned by its rendered widget.

The semantic regression reads ordinary content and visible counts under their respective
owners. A separate consumer test compiles all four Bubble parts copied by the source installer
and reads their text from the native tree. The [Chromium comparison](../reference/check-bubble-accessibility.mjs)
and [Windows UIA capture](../tools/capture_bubble_uia.ps1) exercise the same four labels across
Nova and Vega in both color modes.
## Evidence

- tests/bubble.rs covers all 132 source part boxes, default passive semantics, live variant and
  source replacement, retained content, foreign-window/removal guards and four combinations of
  reaction position with changing actual content height.
- The structural regression covers direct-child paint, ordinary wrappers, nested groups and live
  ancestor alignment. The source recipe regression checks all 56 independent browser Content
  readings, including light/dark tint/destructive colors, padding and radius.
- reference/bubbles.tsx imports actual immutable source-generated components, not a hand-built
  approximation. capture-bubbles.mjs captures Nova/Vega and light/dark through pinned Chrome.
- examples/bubbles.rs opens four actual native windows with the same shared fixture as semantic
  tests. tools/compare_bubbles.py checks all 132 boxes (maximum 0.014648px difference) and 48 raw
  background-pixel samples against the real browser captures, without image resizing or filtering.
  Original-size native/browser light screenshots were also visually reviewed.

Reproduce with node reference/generate.mjs, node reference/capture-bubbles.mjs,
cargo test --release --features dx12 and cargo run --release --features dx12 --example bubbles.
Set SHADCN_CAPTURE=1, SHADCN_STYLE=nova/vega and SHADCN_MODE=light/dark for window acceptance,
then run python tools/compare_bubbles.py (Pillow is only a verifier dependency).

![Native Bubble parts](screenshots/native-bubbles-nova-light.png)

![Official browser Bubble parts](screenshots/browser-bubbles-nova-light.png)

This checkpoint passed all 347 release checks, formatting and strict all-target release Clippy.

## Positioned descendants and content overflow

The pinned BubbleContent sets overflow:hidden. Its rounded padding edge clips ordinary
overflow. An absolute descendant can extend through a clipping ancestor between it and
its containing block. It and its subtree still respect the containing block's own clip
and eligible clips farther out. The source uses the same rule for pixels and pointer
targeting. See [CSS 2.2 overflow](https://www.w3.org/TR/CSS22/visufx.html#overflow)
and [rounded overflow clips](https://www.w3.org/TR/css-overflow-3/#corner-clipping).

Run node reference/check-bubble-overflow-clips.mjs --capture for the six native
comparison cases in each of the Nova/Vega light/dark browser profiles. The source-hashed
oracle includes the relative position, the owning block, the painted RGBA and the
pointer target. Run cargo run --release --locked --features dx12 --example bubble_overflow_clips
with SHADCN_STYLE and SHADCN_MODE to compare the equivalent real native window. The pointer
probe reads the actual mouse-down dispatch counter.

With renderer 22f73896 the positioned coordinates match across all six cases. The
three cases in which content should escape an intermediate static clip lose both
the positioned paint and its pointer target in the native window. The other three
positioned cases and the ordinary flow hit samples follow the browser clip decisions.
The renderer now resolves the rounded padding-box boundary along the containing-block
ancestry and shares it between paint and input. The native acceptance compares 72 paint
and click samples across the four profiles. BubbleContent uses Taffy's Clip mode for
scrollable layout bounds. Taffy's Hidden mode established a scroll container and reported
a single line of block height for min-content cases with wrapped text. The renderer
supplies paint and input clipping without changing the intrinsic text measurement.

## Windows acceptance

All four native parts are verified against the pinned Base source on Windows. The supported
custom render path retains the caller's native root, source tag, live attributes and handlers.
The RTL oracle compares logical alignment, inherited text direction and the physical reaction
insets. Browser and native tests also cover button-presence selectors and clipping for positioned
children. The dependency difference in fit-content remains as described above.

Four real Windows DX12 profiles match all 132 source part boxes to within 0.015 logical px.
The 48 sampled fill colors differ by at most one channel level. A separate matrix at 100%,
125%, 150% and 200% compares the content fill edges for start- and end-aligned bubbles.
All 32 sampled fills differ by at most one device pixel at their edges.
[Native DX12 at 125%](screenshots/native-bubble-dpi-nova-dark-125.png)
[Chromium at 125%](screenshots/browser-bubble-dpi-nova-dark-125.png)
[Windows UIA receipt](screenshots/bubble-windows-uia.json)

The verified renderer revision is `fedcbb67b4bf7aed50272432f2550b4fce1bd4cb`.
