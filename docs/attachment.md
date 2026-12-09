# Attachment

The pinned official `upstream/base/attachment.tsx` exports nine parts. The native module now
provides each of them independently: Attachment, Group, Media, Content, Title, Description,
Actions, Action and Trigger. It is presentation and native interaction, with caller-owned file,
upload, persistence and navigation logic. No browser runtime or legacy component code is used.

## Current Windows desktop acceptance

All 92 Release DX12 windows pass in Nova and Vega, light and dark. The four baseline
profiles match 32 states and 2,816 layout boxes exactly. They verify 36 settled wheel
offsets, 52 keyboard and focus offsets, and 40 idle-border samples.

The extension matrix covers the wheel tween, transformed focus reveal, decoded image
replacement and error, focus outlines, and title shimmer. It matches 1,792 fade samples
within one RGB channel level, 216 SVG boxes and color samples exactly, and 72 Spinner
bounds exactly. The measured asymmetric outline corner differs by at most 14 red-channel
levels at 1×. The title shimmer reaches matching regions, restores authored ink and SVG
color, and differs by up to 10.2 levels after normalization to each engine's glyph coverage.

Arbitrary HTML render tags and selectors, touch, other platform accessibility bridges
and additional DPI comparisons retain separate verification needs. The runtime and locked
dependency graph are the same as the full Release run with 1,822 passing tests and eight
existing ignores.

[Current evidence](screenshots/attachment-windows/evidence.json) ·
[Native Vega](screenshots/attachment-windows/native-attachment-vega-dark.png) ·
[Chromium Vega](screenshots/attachment-windows/browser-attachment-vega-dark.png)

## Native contracts

- Root state, size and orientation can be live inputs. Reconfiguration cancels retired inputs;
  part identities and caller children remain mounted. Source data attributes are independent
  of the prop-selected root recipe. Descendant CSS groups match every qualifying ancestor.
- Real browser cascade decides style precedence. Media padding overrides content padding when
  both are present. Small/extra-small media width overrides vertical full width; extra-small
  SVG size likewise overrides the vertical icon size. No Taffy compensation is added.
- Content uses a relative tight line height from the root's recipe font, and title/description
  retain native text, ellipsis, medium title weight and muted/error foreground. The initial
  structural facts keep valid text metrics even before the first ancestry preparation.
- Action forwards the shared native Button with ghost/icon-xs defaults. Trigger is an unstyled
  native Enter/Space/pointer button with disabled fieldset ancestry, and paints at layer 10.
  Actions paint and hit at layer 20. This fixes the observed transparent-trigger interception
  at its native presentation root, without reordering layout, focus or semantics.
- The effective root `data-state=idle` uses a native dashed Rect border; all other states
  restore the solid border. Live state, author data overrides and reconfiguration preserve
  layout, semantic identity and caller children. This closes the missing decoration at the
  shared renderer seam; no component-specific line drawing or size compensation is used.
- Focus-within uses a 1px outside ring. Root descendant pointer ancestry drives the source's
  conditional muted hover background. Neither changes layout.
- Group uses the installed recipes' mandatory horizontal snapping and 4px inline scroll
  padding. Only visible direct source children with the effective attachment slot supply
  snap positions. Oversized targets allow panning over the portion covering the snapport.
  Layout changes preserve the selected child across resize, including while its position
  is bounded by the viewport edge. Non-finite explicit offsets are rejected atomically.
- The view transform applies positive logical offsets from inline start in LTR and RTL.
  Snap geometry comes from committed layout and indexed source membership. The previous
  clamp-only behavior discarded the selected item's identity and let wheel bursts settle
  between items. A single owner-scoped deferred callback settles native wheel bursts.
  Semantic and explicit requests settle immediately.

- The group takes a fallback Tab stop when horizontal content overflows and no eligible
  local descendant is in sequential focus order. Physical Left/Right keys use directional
  snapping when the group or an ordinary descendant button has focus. An oversized attachment
  pans in 40px steps within its interval. Editor input and claimed shortcuts retain priority.
  An overflowing group contains horizontal arrows at its edges.
- Newly focused controls retain the current offset when any portion is visible. A completely
  offscreen control triggers a reveal followed by a visible snap selection. Focus can change
  without a layout commit, so the renderer delivers the real transfer to the group and it
  uses the existing committed measurements. The event observer leaves portal focus in its
  own layout domain.

## Evidence

`reference/capture-attachment.mjs` executes the actual pinned source in Chrome. The source
fixture covers Nova/Vega and light/dark, all three sizes, horizontal/vertical composition,
icon/image variants, content/media omissions, actions, disabled controls, live file states,
resizing and an overflowing group. Source input hashes live in
`tests/fixtures/attachment-browser.json`.

`tests/attachment.rs` compares actual native geometry to that independently captured source.
`src/attachment/tests.rs` covers static action hit priority, live recipe/data distinction,
retired inputs, native activation and real retained scrolling edges. The source installer
consumer also constructs and configures all nine exports outside this crate.

`examples/attachment.rs` is the actual-window acceptance scene; its controller records physical
clicks and keyboard activation, geometry, source hashes and screenshots. The comparator is
`tools/compare_attachment.py`. Source captures request reduced motion and wait for the final
hover transition before screenshots. The native/source reports never claim full parity.

Run `node reference/check-attachment-snap.mjs` to compare the installed Nova/Vega groups.
The regression covers the retained snap target, oversized intervals, effective slot
overrides and physical RTL layout. Actual-window acceptance also runs the group through
the same wheel input and compares each settled offset.

The Nova/Vega light/dark native matrix matched all 36 settled wheel offsets. The same
run matched 32 existing states, 2,816 layout boxes with zero measured geometry
deviation, and 40 idle outline samples. The workspace passed 1,437 Release tests,
including the installed-source consumer. Five existing tests are ignored.

### Wheel snap animation

The wheel delta updates the displayed offset immediately. A native Motion tween settles
the remaining distance to the nearest eligible snap point. A new wheel tick starts from
the position last presented by the current tween and retires that tween before publishing
its replacement. Keyboard navigation, focus reveal and explicit scroll commands retire
the active tween when they set a new offset. A layout change in the same inline direction
clamps the current motion to the new range and reapplies the selected item's snap point
when it finishes. This matches resizing the viewport, changing a card's size or removing
a card during the Chrome correction.

Clip and overscroll limits are applied before the correction. Corrections no greater than
0.1 px settle directly. The Chromium wheel curve uses ease-in-out and 100–200 ms depending
on distance. This fixes the earlier 120 ms pause followed by a jump to the snap point.
The existing native animation scope retires work when the group unmounts.
[Chromium scroll curve](https://chromium.googlesource.com/chromium/src/+/HEAD/cc/animation/scroll_offset_animation_curve.cc)

The [browser trajectory check](../reference/check-attachment-wheel-timing.mjs) captures a
single tick, a small reversal to the first item, interrupted corrections during a burst,
an immediate clamp at the end and a layout change during a correction. It runs with both reduced-motion media settings. The
[DX12 window scenario](../examples/attachment/wheel_capture.rs) sends the same real input
and checks the rendered intermediate positions and final offsets. The deterministic Release
tests seek the registered Motion tween and verify replacement, reflow and unmount behavior.

### Browser keyboard reference

Run `node reference/check-attachment-keyboard.mjs` to exercise the installed Nova and Vega
groups. A group with horizontal overflow enters the Tab order when its content has no
sequential focus target. Disabled and programmatic-only controls leave the fallback available.
A group without overflow is skipped. [Chromium keyboard focus rules](https://developer.chrome.com/blog/keyboard-focusable-scrollers)

Arrow keys choose the next target in their physical direction. An oversized item can scroll
by 40px within its coverage interval before continuing to the next attachment. Home, End and
Page Up left the horizontal position unchanged in this fixture. The normal offsets are
0, 272 and 476px. In RTL the physical arrows reverse and Chromium reports negative offsets.
[Chromium snap-selection strategies](https://chromium.googlesource.com/chromium/src/%2Bshow/main/cc/input/README.md)

Tab moves focus onto an offscreen trigger and brings it into view. A partially visible trigger
keeps the current position. Arrow keys still scroll from a focused trigger, while a focused
text editor keeps them for editing. These cases are executable browser expectations for the
native keyboard acceptance work.

The native Nova/Vega light/dark matrix now matches all 36 keyboard and focus-scroll
offsets for the tested viewport sequence, including a live descendant that replaces the
fallback Tab stop and another that reveals from outside the viewport. It retains the
36 wheel matches and 2,816 matching baseline boxes. This checkpoint uses renderer
`5cbb50c619a45170282cf232bd37e893e2e8393e` for the local Tab query and committed descendant focus.

The descendant-arrow matrix matches 52 native keyboard and focus-scroll checkpoints across
Nova and Vega in light and dark mode. It includes both horizontal arrows from a focused
AttachmentTrigger, caret movement confirmed by inserting a character, and a custom raw
handler claiming the same arrow alongside the button's passive press handling. The routing
change is in renderer `9168bb7237514ba539e6f23aa916086ba1e0de0b`. The original 32 source/native states and 2,816 geometry
comparisons remain covered in the same actual-window run.

## Group edge fade

The group fades its painted children into the actual background using the same retained
compositing code as Code Block. The fade depth is capped at 12% of the viewport width and
40 px. The pinned CSS uses the first 96 px of scroll distance and the CSS ease-in-out
curve on each side. Native resolves the physical sides from inline direction and mirrors
them for RTL without changing the scroll model. When the scroll range disappears,
Chromium preserves only a completed leading fade. The resize test covers both completion
and interruption of that fade.

The [browser capture](../reference/check-attachment-fade.mjs) extracts RGB from the installed
official group. The [pixel fixture](../tests/fixtures/attachment-fade-browser.json) covers
eight phases from initial fit through short and long overflows and return to fit.
The [native example](../examples/attachment_fade.rs) drives real wheel and resize commands
and compares the same pixels over a colored parent. The four Nova/Vega light/dark retained
DX12 windows matched 1,792 RGB samples across LTR and RTL with a maximum channel delta of 1.
The full interaction example still matches 2,816 geometry boxes and 52 keyboard and
36 wheel checkpoints.

## Group keyboard outline

The outline belongs to the viewport when native focus is visible. Focus on a child
does not show the viewport outline. The default neutral ring is available through
the existing configure method. Call configure_with_theme to bind the ring to the
same live palette as the rest of the Attachment.

The [rectangular auto outline](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/paint/outline_painter.cc)
fits both layout edges to CSS pixels before applying the presentation affine and native scale.
The viewport mask uses that same fitted box. A fractional layout origin previously clipped
part of the bottom stroke and let a trace appear above the top edge. Computing the fitted
box once fixes both edges and preserves the existing layout and hit geometry.

The painter caches two rounded strokes above the group content. The default white outer
stroke and the half-opacity theme ring stay inside the viewport and fade as the group scrolls.
The strokes do not add a layout, hit or accessibility node.

The [official focus comparison](../reference/check-attachment-group-focus.mjs)
checks the paint bounds, ring color, trailing fade, and focus transfer in Nova and
Vega light and dark. The [native example](../examples/attachment/capture.rs) passed
the corresponding four DX12 cases, including the fractional viewport, clipped
edges, focus loss and focus transferred to an attachment button. The same binaries
passed the existing 52 keyboard checks, 36 wheel checks, 2,816 geometry comparisons,
and the separate 1,792-pixel fade comparison.

## Earlier acceptance checkpoints

The baseline matrix covers the default parts. The checkpoints below record how the
native image, SVG, text, transform and outline paths were validated.

### Validated layout, interaction and idle-border checkpoint

The actual-window matrix in [attachment-comparison.json](attachment-comparison.json) retains
4 native windows, 32 live states and 2,816 committed boxes. The maximum geometry difference is
0px. Physical action/open clicks, Space activation and disabled-click suppression match the
Source event sequence. Four extra actual idle frames compare 40 non-scrolling root outlines
in Nova/Vega light/dark: contrast and dash-gap checks reject a fallback solid border. The group
fade has its own pixel checkpoint above. All 16 Source/native final/idle frames are archived with
SHA-256 hashes, the exact executable fingerprint and current native-source hashes.

The dashed-border foundation is renderer `756415e76f5ce8dae1ddbe3d314ea17ac134b997`.
Its complete release suite passed 1,465 tests (1 existing ignore), formatting and strict
all-target Clippy. Its separate real-window matrix covers 32 actual CSS/native boxes, 111 edge
profiles and zero-width-side leakage. The primitive's default solid SDF path remains unchanged.
The component's state/data/rebinding regressions first failed with a solid Idle border, then
passed after the effective-root selector was bound to the paint-only primitive. This evidence
closes the idle-border gate.

The component checkpoint passed 867 release tests (3 existing ignores, 82 suites), including
external source installation, plus formatting and strict all-target Clippy. Two inventory
regressions prevent implemented modules or the published parity table from silently losing
their manifest references. The full 64-component completion gate remains intentionally open.

### Uploading and processing title paint

The title remains a compositional native span. One shared gradient in title coordinates
replaces descendant glyph paint, including explicit span ink and the truncation marker.
Inline SVGs continue to use their ordinary currentColor. The gradient width follows the
title font's zero advance and the pinned 3ch + 40px spread. It moves on a single two-second
linear cycle, follows visual RTL direction and stops when inactive or reduced motion is
selected. Uploading to processing keeps the same cycle. Paint-only updates preserve the
prepared glyphs, text selection, and layout.

[Chrome's pinned source check](../reference/check-attachment-title-shimmer.mjs) covers
live state, separate text spans, inline SVG color and the stylesheet's reduced-motion result.
With `--capture-pixels` it records six phases per recipe. The [native window fixture](../examples/attachment_title_shimmer.rs)
uses the same authored title box, background and phase times. The [pixel comparator](../tools/compare_attachment_title_shimmer.py)
checks direction, original ink restoration, reduced motion and SVG currentColor in four
Nova/Vega light/dark cases. It measures lightness gain against each engine's own base glyph
coverage because the two renderers use different antialiasing. The two active cases differed
by at most 10.2 levels on the 8-bit gain scale. The Processing frame matched the held
Uploading frame on all sampled glyph pixels.

Renderer `501dea4ffecd2b82d0ed593e05ef6fff81208574` provides the shared glyph gradient.
Its DX12 tests cover 100%, 125% and 200% backing scale, both immediate and retained paint,
rich spans, visible SVG and sibling isolation, and color recovery. The renderer passed
2,246 Release tests and four documentation tests, formatting and strict all-target
Release Clippy. Three existing suite ignores and one documentation ignore remain recorded.

### Decoded image children

AttachmentImage models the direct img child in the installed AttachmentMedia image recipe.
The media owns clipping and state opacity. The image owns its square layout box and samples a
centered cover of the decoded source. Crop geometry shares the native helper used by Item and
Avatar. Variant changes update the same mounted image and honor actual recipe classes rather
than an independently authored data attribute. A nested image keeps natural sizing. Empty alt
excludes an otherwise-painted image from accessibility, and a rejected decoded source retains
the previous ready view.

The [source check](../reference/check-attachment-image-cover.mjs) validates 72 crop pixels
across real landscape and portrait images in Nova/Vega light/dark. A pending replacement
keeps the last painted image even when its DOM natural dimensions are zero. A first
pending image paints only its media background, and a failed image keeps the reserved
square and its accessible alt. Empty alt removes the accessibility entry.

The [native window test](../examples/attachment/capture.rs) validated both ready orientations
in all four theme combinations. Each retained 32 states and 2,816 baseline layout boxes
with zero geometry discrepancy. Nine interior samples per window verify the center
stripe and reject stretched red image edges. The ready-image library passed 773 Release
tests.

AttachmentImageSource binds an application-owned loading, ready or failed result to the
same native image node. A pending replacement retains its previous decoded brush and a
first load reserves the styled viewport without painting a placeholder. A failed request
retires the previous brush, keeps alt accessibility, and presents a decorative native image
marker with the supplied alternative text. The marker and label add no accessible nodes.
Source reconfiguration retires the old subscription. Node removal and window teardown
release it even when the caller retains the widget. Ready dimensions are checked once per
published source and reused on resize and paint. This state transition fixes blank and
stale-image behavior at the source boundary.

The [native lifecycle window checks](../examples/attachment/image_capture.rs) cover first
load, ready, pending replacement, new ready, failure and retry in all four Nova/Vega
light/dark combinations. The prior preview remains pixel-identical while its successor
loads. Failure clears the previous image below independently detected fallback text and
marker. Retry clears the fallback and restores the first-load frame. Bounds, ID and alt
semantics stay stable. The browser check verifies the same retry transition on the
original HTML image. Library tests also cover invalid decoded sources and subscription
retirement, and the source installer verifies the copied component's update path.

A failed request paints Chromium's licensed fallback artwork in a 16 × 16 logical
pixel slot. Chromium's 1x resource is selected below 200% scale, and its 2x resource
is selected at or above 200%. The renderer shares one decoded brush per resource on
each UI thread. This replaces the previous theme-colored outline with the artwork used
by the supported browser reference. The two resources and the notice also accompany
source-installed Attachment. See [asset provenance](#chromium-fallback-artwork).

The marker floats at inline start. Nonempty alternative text uses the native shared
line exclusion for just the rows it intersects. Later rows recover the full media
width. Text layout, pointer geometry, and paint use the same prepared rows. Direction
changes move the marker and reflow its label within the existing mounted fallback.
The style's reserved image square and accessible identity remain stable.

For a direct image with empty or absent alt, a 1 px silver outline encloses the
20 px high fallback. It places the marker two logical pixels in from the top and
inline start. Without the direct square recipe, an explicit empty alt hides the
marker. The [browser fallback check](../reference/check-attachment-fallback.mjs)
examines geometry in the user-agent image shadow tree for both directions and both
textless states across Nova/Vega light/dark.

### Chromium fallback artwork

The raw RGBA assets are lossless decodes of Chromium 156.0.8078.82's
`third_party/blink/public/default_100_percent/blink/broken_image.png`
(14 × 16) and the corresponding `default_200_percent` asset (28 × 32).
The visible box is 16 × 16 in the browser at either resolution. Reference screenshots
at 100%, 125%, 150%, and 200% matched the corresponding source image drawn into
that box exactly before the native port. The [BSD notice](../assets/BSD-Chromium-Broken-Image.txt)
accompanies both resources. The two encoded images match the original Chromium
content resources byte for byte, before their later move into Blink.
[Original Chromium resource directory](https://android.googlesource.com/platform/external/chromium_org/+/7f11db7/content/app/resources/).

### Caller-supplied SVG children

The Media recipe installs the renderer's scoped SVG defaults. Plain SVGs, including
those wrapped in another native widget, receive 16 px in horizontal layouts, 24 px in
vertical layouts, and 14 px for extra-small in either orientation. Explicit dimensions
stay authored and can shrink normally with the media box. Media currentColor and
pointer transparency reach the same descendants. Changing the live Attachment size or
orientation invalidates the scoped defaults with the existing renderer registry; stable
frames reuse the resolved ancestry. The convenience glyph uses the same scope as
caller-owned glyphs, which fixes the original glyph-only styling at its source.

The [browser comparison](../reference/check-attachment-media-svg.mjs) checks 72 source
cases across size, orientation, Nova/Vega light/dark, and plain, nested and explicitly
sized SVGs. The [window capture](../examples/attachment/svg_capture.rs) also checks
the same 12 theme and composition combinations against the browser in the done,
error, and restored states. SVG identity and bounds stay stable through both changes.
All 216 geometry and sampled currentColor checks matched. The maximum sampled color
channel difference was zero. The native regression checks the same sizes, hit policy, restored defaults
on subsequent size changes, and unrelated SVGs outside the Media.

### Direct Spinner children

A vertical Media applies the official 24 px square to a direct child with the Spinner
slot, including when the child declares a different size. Horizontal Media and wrapped
Spinners retain their own dimensions. The renderer projects dimensions at the Media
owner boundary without rewriting the child's declarations. Live dimension changes keep
their authored values under the projection and become visible when the slot or orientation
changes. The Media refreshes its projection on source-child topology and data revisions.

The [browser and native comparison](../reference/check-attachment-media-spinner.mjs)
matches 72 actual Spinner bounds across all three sizes, both orientations, Nova/Vega
light/dark, and direct, nested and custom-sized children. Both interfaces expose the
Spinner as a status named Loading. The Release regression changes the active slot,
orientation and authored width on mounted children to cover restoration and isolation.

### Direct Group item flexibility

The Group projects zero grow, zero shrink and automatic basis onto each direct source
child whose effective slot is `attachment`. Snap areas use the same selected IDs. This
applies to custom roots and keeps nested marked elements outside the Group's direct-item
rule. A slot change restores the latest authored flex values on the same child.
The renderer reuses its owner-scoped layout declarations and reconciles them when a
target moves or retires. Unchanged source data does not reapply the projection.
[Browser reference](../reference/check-attachment-group-flex.mjs)

### Inherited line heights

Content publishes the source's unitless leading-tight ratio of 1.25. The root's
text-sm/text-xs style and Description likewise keep their unitless ratios. Native
Text resolves these against the final authored font size. This fixes the fixed
pixel line height at the styling source and preserves the mounted label when the
size or override changes. No additional layout listener or media scan is needed.

The native regression changes the Title and Description font sizes in all three size recipes.
The [browser reference](../reference/check-attachment-line-height.mjs) also changes the font
on the root and checks inheritance through Content.

### Focus and snap geometry under transforms

A Group captures the presented rectangles of its physical subtree during the existing
scene traversal. Focus reveal and snap areas project those rectangles into the content
element's local coordinates. This accounts for authored scale and translation and cancels
the scroll frame's current displacement. Scrollable overflow includes transformed extents
and respects child clipping. Independent window layout surfaces have their own presentation
domain. This fixes focus reveal that previously treated a visually displaced control as
if it were still inside its untransformed layout slot. Display-none children are excluded
from snap targets and overflow walks because their zero-size layout placeholders do not
represent a presented box.

The [Chrome Tab comparison](../reference/check-attachment-group-transformed-focus.mjs)
covers both inline directions with plain, translated and scaled controls, transformed snap
areas, and transformed scroll overflow. The two Release regressions independently check the
captured geometry, the resulting native snap offset and the extended 524 px scroll range.

The [native window scenario](../examples/attachment/group_focus_capture.rs) presses Tab in
both inline directions and compares the measured scroll offsets and target bounds for all
five cases against Chrome.

### Authored Group outline geometry

The visible outline now reads the viewport's resolved per-corner radii, including live
style and capsule changes. Its interior inset follows the thinnest border edge up to
1 logical pixel. The public focus_outline_offset setter accepts native scalar or live
state input and changes only paint. The fitted viewport border box clips the complete
masked surface after the white and colored strokes are composited. Previously a
rectangular viewport mask exposed the outside stroke at custom rounded corners.
Clipping each stroke separately also left a bright fringe in dark mode.
The geometry tests cover rounded corners, independent axis limits, positive offsets
and paint-source retirement.

The Group draws an inset outline after normal-flow and negative-z content. Positioned
and positive-z children paint above it. For a custom native child whose source counterpart
is positioned, set positioned_paint(true) so the native paint order matches. The marker
does not change layout or sequential focus order. The Chrome and DX12 scenarios verify
both paint phases, the top and bottom center rows, and the first visible asymmetric
corner pixel. Dark-mode probes compare the raw red channel near that corner. They allow
up to 16 channel steps for antialiasing until both engines' coverage matches. At 1× DX12,
the measured maximum was 14 steps after clipping the complete surface. Exact curved-edge
coverage and further DPI cases remain open.
