# Avatar

The six pinned Base exports now have real native implementations: Avatar, AvatarImage,
AvatarFallback, AvatarBadge, AvatarGroup and AvatarGroupCount. Avatar is verified against
the Nova and Vega source recipes in light and dark using the public native parts.

## Composition and ownership

Avatar owns the source status provider and exposes a weak `context()`. Queue authored parts with
`avatar.handle().push_with()`. Unlike rearranging DOM/layout children, the root's cached paint
projection puts its border pseudo surface after ordinary content and direct AvatarBadge children
last, preserving structural, accessibility and keyboard order. Pending child reservations must
survive an unrelated earlier commit; only a previously committed removal retires a badge key.
Group/Badge/Count expose their actual native root child hosts. AvatarIcon is a native SVG helper
for the source's direct-child SVG selectors, not a seventh registry export.

The native counterparts of Base's `render` prop share the default
implementations. `AvatarRender<W>` puts the Avatar recipe and context on the
authored widget. Its `AvatarContainer` supplies a `DynChildren` host on that
widget's own element, so a caller-owned button keeps its focus, activation and
direct position in `AvatarGroup`. `AvatarFallbackRender<W>` gives its content
factory that same authored surface on each visible interval.

`AvatarImageRender<W>` takes an `AvatarImageSurface`, which exposes the Rect
painting the authored root. `configure_render` takes the normal media props and
a factory that configures the surface when it mounts. The mounted widget
keeps its identity and bindings across image updates and reversed exits.
The factory can attach reactive state for live changes. Image semantics and
the decoded brush flow through the same path as the default image.
The previous concrete surfaces prevented the caller's widget from taking
these roles directly. The generic variants validate that the exposed host or
paint surface belongs to the same native element before applying the recipe.
Rejected image and fallback factories leave the committed content intact.
The next valid configuration can mount the same ready image or pending
fallback because requested and committed content are tracked separately.

Images take application-owned AvatarImageState. Missing/error, loading and decoded-ready inputs
map to Error, Loading and Loaded; a root without an image stays Idle. `Ready(ImageBrush)` checks
intrinsic dimensions through the same shared decoded cache used by paint. A bad file becomes
Error/fallback. There is no Avatar-specific HTTP client, image cache, upload cache or resize IO.
The actual image surface exists only while its local source is loaded. Its circular clip and
centered object-cover transform update with the actual native frame; changing size does not
recreate it. Replacing alt/automation props updates the retained image. Empty alt excludes its
image subtree; restoring alt restores its image role/name without remounting.

Loading callbacks run before the root status publication. Unchanged status does not replay merely
because events/configuration were rebound. Image cleanup publishes Idle, even if another image
sibling remains Loaded: this deliberately follows Base's provider effect semantics rather than
inventing an any-loaded aggregate. Old input subscriptions retire on replacement/removal. A
window-scoped drop lease also retires a provider when callbacks are dropped without invocation;
a retained widget cannot keep a destroyed window's context live. Image callback captures and
fallback factory captures also retire on whole-window destruction, even with retained widget boxes. Foreign/retired configuration
is rejected before changing the working source.

Moving a retained ready image to a different Avatar context releases the old
provider and publishes the current image status to the new one. Previously an
unchanged local status suppressed that initial publication and left the new
fallback visible over the loaded image. The regression checks two consecutive
bindings to the replacement context, with the same image identity and one
loading event. The pinned browser fixture checks that the old Avatar shows its
fallback and the new Avatar shows the cached image.

Fallback takes a factory for caller-authored native content. Hidden intervals actually unmount
that content; the next visible interval creates fresh child-local state. Unchanged delay sources
preserve the existing deadline. None passes immediately; Some(0) requests a later frame. Once the
delay passes, later delay changes never rehide the fallback. Invalid native clock ranges are
rejected before replacing working configuration. Timers/subscriptions are scoped to their owner.
Factories supply a mounted interval's content; update its retained child state through normal
native bindings rather than re-running an imperative factory on every frame.

A visible fallback updates its automation ID and palette on that same native
surface. Previously both were captured at mount, so a new configuration took
effect only after the image hid and remounted the fallback. The controller
now owns a retained palette cell and rebinds it when the theme source changes.
The live surface applies only new automation ID revisions, including removal.
The root and caller content retain their identities, and a retired theme source
can no longer change their appearance. The regression first reproduced a stale
automation ID, and the pinned Nova and Vega source fixtures confirmed the
equivalent prop and light/dark theme updates on one DOM node and its content.

An accepted change to a pending delay cancels the old reservation as soon as
the native source publishes the change. Previously, a callback already queued
for the current frame could make the fallback visible before preparation read
the replacement delay. The deterministic regression queues a delay update
and a zero-delay callback in that order. The revised component stays hidden,
appears when the delay is cleared, and keeps its identity under later delay changes.
Four DX12 windows verified the same ordering in Nova and Vega light/dark.
The window test clears the replacement delay with a native button click and
checks that another delay change preserves the visible fallback's identity.

Run `node reference/check-avatar-loading.mjs` for the installed Avatar in
Nova and Vega light/dark. The browser fixture exercises ordinary and zero-delay
replacement, timer cancellation, failed and superseded requests, a warmed
image, cross-origin `srcSet` and cleanup. It records the observed image status
sequence in `artifacts/avatar-loading/browser-loading.json`. Native callers
publish equivalent loading states from their resource boundary.

### Authored image motion

Configure the image's Motion recipe before loading or while the same surface is
retained. This recipe applies an 800ms opacity tween to entry and exit:

```rust,ignore
use gfx_ui_shadcn::gfx_ui::motion::{Ease, MotionProps, tween, visual};

image.set_motion(
    ctx,
    MotionProps::new()
        .initial(visual().opacity(0.0))
        .animate(visual().opacity(1.0))
        .exit(visual().opacity(0.0))
        .transition(tween(800.0).easing(Ease::Linear)),
)?;
```

The image controller publishes loading status immediately so fallback content
can appear. Its keyed Motion surface keeps the previous decoded brush through
exit. A new decoded source before removal reuses the same key and updates its
brush. The keyed image opts into Motion's static root semantics until removal,
matching the accessible name and role of the still-painted image. Pointer and
keyboard input retire when exit begins. The image controller exposes the
retained element via `image_id()` until the host commits removal. Fallback
content exposes ordinary descendant text, including initials supplied as Text.
Mounted fallback content can bind live state and use its native children's handle
to insert or remove additional children. The browser and native lifecycle tests
exercise both operations while preserving the fallback and its original text node.

The native image surface uses the decoded brush for intrinsic measurement and
centered cover paint. Both stay attached to the same leaf through exit. This
preserves the image's flex contribution while the fallback is also mounted.
In the 32px fixture, the fallback starts 32px from the left edge until exit
ends. It fills the original slot after removal. The previous absolute
image child contributed an empty minimum width, placing the fallback at
14.425px in the DX12 capture. See
[CSS Flexbox automatic minimum size](https://www.w3.org/TR/css-flexbox-1/#min-size-auto).

The keyed host replaces the image's former single slot. Code styling the image
root can continue to use `AvatarImage` layout setters and `inner.surface_mut()`.
The ordinary recipe supplies no authored animation targets.

Authored single-run numeric tweens on Avatar use CSS reversal timing by default.
For the linear 800ms exit, interruption at 200, 400 or 600ms produces a
reversal of the same duration from the displayed opacity. The browser fixture
samples the 400ms case in all four profiles. Native regressions cover those
three progress values and an explicit `MotionProps::css_reversal(false)`
override, which uses the full authored duration. [CSS transition reversal](https://www.w3.org/TR/css-transitions-1/#faster-reversing)

The browser fixture verifies exit and reversal in all four profiles. Run the
`avatar_motion` Release example with `SHADCN_CAPTURE=1` to check actual DX12
paint while the previous image is exiting, the replacement brush on the same
image identity, centered crop of a wide replacement, and the final fallback
after removal.

On Windows, use `tools/check_avatar_exit_uia.ps1` with the Release
`avatar_motion.exe` and an output JSON path. It queries the platform UI
Automation tree through exit, reversal and terminal removal in Nova and Vega
light and dark. All four profiles matched the Chromium accessibility reference:
the painted image and fallback initials were both exposed during exit, reversal
kept the original image ID, and terminal removal left the initials accessible.

[DX12 exit paint](screenshots/native-avatar-motion-vega-dark-exit.png) and
[the resumed image](screenshots/native-avatar-motion-vega-dark-resumed.png).

## Source styling

Default/small/large root sizes are 32/24/40px. Fallback is 14px/20px, or 12px/16px under a small
avatar ancestor. Root overflow remains visible; images/fallback round themselves. The real
one-pixel pseudo border uses darken in light mode and lighten in dark mode, in its own retained
blend layer. Painted widths are configured with Rect.border_widths, not layout-only border
spacing; a real screenshot regression caught and fixes the initial missing paint. The retained
descriptor revision includes size, affine and mode, so resize/theme changes cannot reuse an old
blend boundary. Badge sizes are 10/8/12px with a 2px outside background ring; small hides direct SVG.

All matching Avatar ancestors participate in the badge rule. Small wins over
large, which wins over default. An independently placed badge uses intrinsic
content dimensions. Previously the default size was applied even with no
Avatar ancestor, and direct SVG styling depended on the caller using
`AvatarIcon`. The size cascade now uses the physical source ancestry. The
Badge and Count publish direct-child rules that apply to any native Svg.
Wrapped Svg children keep their intrinsic size. Hiding a direct child in a
small badge withdraws its layout, paint and accessibility without destroying
the widget. Live changes restore the same SVG element.

AvatarIcon preserves standard SVG subpixel stroke geometry instead of opting into integer glyph
fitting inherited from the native window. The source's 16px viewBox/stroke-2 cross at 20px is a
2.5px stroke; fitting had made it 3px and shifted its centerline. A real-image regression first
failed with 98 RGB-level error, and now verifies identical transect width/phase/coverage within
5 levels. Geometry/path/viewBox are unchanged; this is a source-rendering policy, not an icon
coordinate compensation. Two opposite intersection corners differ by up to 16 levels because
the browser and native rasterizers antialias those stroke contours differently.

Groups apply an 8px negative inline-end margin to every non-last source element child,
including ordinary wrappers. The previous per-Avatar physical right margin skipped wrappers
and stayed on the wrong side in RTL. The group now projects normal owner-scoped margins
through the native layout transaction. Each child's nearest `LayoutDirectionProvider`
determines its inline-end side. Explicit child margins, including zero, take precedence.
Hidden source elements still participate in last-child selection.

Direct Avatar roots receive the source's 2px background ring. Count uses 32px normally,
40px for a large descendant and 24px for any small descendant. Small wins when both sizes
match. The source selector reads effective `data-size` on any mounted descendant, including
hidden nodes and ordinary wrappers. Authored data attributes take precedence over the
typed Avatar size declaration. Structural facts and margin targets are cached by their
source revisions. Theme tokens and content typography stay reactive.

Source Portal boundaries now stop the Avatar size, Group descendant and
direct-child rules. Previously the selectors walked logical parents, so a
badge in a real DialogPortal stayed at 8px with a hidden SVG, and a portaled
Avatar could change its original Group's count size. The shared source
projection now gives the detached badge its intrinsic 16px SVG, uses the
14px fallback font, and keeps portaled content out of Group sizing and
overlap. Avatar's image loading context continues across the Portal, so a
successful load retires the portaled fallback through the same provider.

Badges register with the native window's foreground scopes. The previous
per-AvatarGroup scope gave one group's next sibling a chance to obscure
its badges and did not apply to independent Avatars. In the resulting
window projection, independent Avatars and adjacent groups share the
ordinary foreground queue. Native hard clips and each Portal surface own
their respective scopes. Paint and pointer order use the same accepted
frame's foreground targets with the original event paths and geometry.
The default and large Badge SVGs now paint over their surface. The same
element ID was previously promoted a second time inside its own foreground
scope, which moved the opaque surface after the SVG. Promotion now applies
to descendants of that scope and keeps the scope owner's surface at its base.

An authored transform establishes a paint and input boundary for its
descendants, including a zero translation. The runtime previously derived
scope only from a compositor layer, so a transformed Avatar's badge could
escape to the window's foreground. Motion now keeps the badge inside the
transformed subtree without adding an offscreen layer. The later Avatar
covers the badge in both the identity and 2px translation examples.
[CSS transform rendering model](https://www.w3.org/TR/css-transforms-1/#transform-rendering)

An authored foreground filter also establishes a stacking context. At `blur(0px)`, the
old renderer skipped the compositor filter and accidentally skipped its foreground scope
as well. A badge could paint and receive input above the following Avatar, including inside
an ancestor with its own opacity and transform. Motion now records the local scope at
zero radius and requests a frame when an identity filter is added or removed. A zero-radius
scope uses no offscreen blur pass. Fully opaque Avatars still share the enclosing scope.
[CSS Filter Effects](https://www.w3.org/TR/filter-effects-1/#FilterProperty)

Fallback, Count and Badge text use the renderer's layout-baseline fitting. The
prepared baseline of the default fallback was 69 logical px in both Chromium and
gfx_ui. At 125%, fitting the native content origin first moved the baseline used
for rasterization to 69.4 logical px. The shared text policy fits the complete
resting baseline on both grids and places that phase in the native glyph mask.
Line metrics, layout bounds and hit testing retain their original coordinates.
[Blink's inline text paint placement](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/paint/text_fragment_painter.cc#L85-L94)

## Evidence and commands

`tests/avatar.rs` and `avatar::children::tests` exercise actual source lifetimes, callback order,
retired/foreign ownership, stable loaded-image identity/props, hidden descendant selectors,
fallback delay changes, invalid delay rejection and pending layer membership.
`tests/avatar/render.rs` exercises authored root identity, invalid hosts,
media lifetimes and recovery from rejected image and fallback
factories. The source fixture in `reference/check-avatar-loading.mjs` and
`examples/avatar_render.rs` exercise direct group sizing, pointer and Enter
activation, and the fallback-to-image-to-fallback sequence in four Nova and
Vega light/dark profiles. `tools/verify_avatar_render.py` compares 32 exact
fallback fill and decoded portrait samples from those windows.
[Native capture](screenshots/native-authored-nova-light-image.png)
[Browser capture](screenshots/browser-authored-nova-light-image.png)
The nested scope checks cover all nine pairs of Avatar sizes, ordinary and
wrapped SVGs in Badge and Count, and independent Badge sizing. The matching
Chromium fixture uses the same live size changes in Nova and Vega light/dark.
The Portal fixture moves one real React Portal target in and out of a small
Avatar and verifies that the same badge, SVG and fallback update. The native
regressions exercise a real DialogPortal and verify Group sizing when a source boundary
changes without a logical tree mutation. `tests/avatar/group_layout.rs` tests live direction
changes, local direction overrides, ordinary wrappers, hidden last children, explicit zero
margins, and live size attributes with their authored removal. A native layout test
also moves the source boundary without reparenting the underlying Taffy nodes and
verifies that the previous last-child margin returns.
`reference/capture-avatars.mjs` mounts all six actual pinned official parts, both Nova/Vega styles
and light/dark themes. `examples/avatars.rs` opens real native windows from the same 22 authored
cases and records passive semantics, pixels and layout bounds. `tools/verify_avatars.py`
compares 476 nonempty native/browser boxes (maximum deviation 0.010406px) and
452 paint samples, including 56 text-free image/border/blend pixels, 320 SVG
stroke transect samples, 36 overlap pixels, 32 visible Badge stroke samples and eight
LTR/RTL Count fills. The overlap
cases cover a group, independent Avatars, adjacent groups, a hard-clipped row, zero and nonzero
translation, full opacity, and zero-radius blur with and without a transformed translucent
ancestor. Each overlap pixel distinguishes the foreground badge from the following Avatar's
fallback. Chromium hit testing checks the same overlap points.
Fractional side edges use geometry comparison because native and browser pixel
coverage differs there. The renderer regression validates pixels and hit targets in immediate
and retained DX12 recordings and checks redraws when the identity effects are added or removed.

For each style, the native example also shrinks, enlarges and restores the real window
through `resize_logical`. It verifies the presented backing size and checks that all four
LTR/RTL Count IDs, bounds and paint samples survive each resize.

An offscreen DX12 comparison using `CaptureSize` and Chromium device scale at 125%, 150% and
200% covered all 22 cases in Nova/Vega light and dark. It matched 1,428 geometry boxes within
0.010407px, 108 overlap samples within one RGB code value, 24 LTR/RTL Count fills within three
levels, and all 96 Badge stroke-arm visibility checks. Static transforms and filters are set
on the first native frame. SVG intersection coverage and fractional raster phase still differ
at individual pixels.

After baseline fitting, the maximum vertical glyph-ink centroid difference from Chromium
across 24 fallback and count text crops per scale dropped from 0.723 to 0.075 logical px
at 125%, and from 0.372 to 0.062 logical px at 150%. At 200% it stayed within 0.032 logical px.
The same Release pair passed the real fallback deadline replacement and retained surface
identity checks in all four Nova/Vega light/dark profiles.

The acceptance revision passed 1,798 workspace Release tests in 184 suites with seven ignored,
plus documentation checks, Rustfmt, strict Release Clippy and the current registry checks.

```text
cargo test --release --features dx12
cargo fmt --all --check
cargo clippy --release --features dx12 --all-targets -- -D warnings
cargo run --release --features dx12 --example avatars
node reference/capture-avatars.mjs
python tools/verify_avatars.py
```

Set SHADCN_CAPTURE=1 and SHADCN_STYLE=nova/vega for automated native acceptance.

![Native Avatar](screenshots/native-avatars-nova.png)
![Official browser Avatar](screenshots/browser-avatars-nova.png)

Initial comparison verification: 415 Release checks across 43 suites, formatting and strict
all-target Clippy passed. The pinned source hash audit passed; full registry verification is
still incomplete.

The loading lifecycle update passed 1,781 workspace Release tests across 184
suites, with seven ignored. Documentation tests, formatting, strict all-target
Clippy, and the independent installed-source consumer passed. The DX12 visual
rerun matched all 200 reference boxes and 376 paint samples, with a maximum
box deviation of 0.010406px.

The image Motion update passed 1,782 workspace Release tests across 184
suites, with seven ignored, including the independent installed-source
consumer. Documentation checks, formatting and strict all-target Clippy
passed. All four Nova and Vega light/dark profiles passed the browser and
DX12 lifecycle checks. The default DX12 appearance rerun passed all 200
reference boxes and 376 paint samples.

The intrinsic sizing update passed 1,783 workspace Release tests across 184 suites,
with seven ignored. The overlap regression covers six square, narrow and wide source
dimensions. Four DX12 profiles retained the 32px image contribution during the exit,
cropped a wide replacement and restored the full fallback slot after removal.

The nested effect update passed 1,793 workspace Release tests across 184 suites, including
the independent source-install consumer, with seven ignored. Documentation tests, Rustfmt,
strict Release Clippy, and all four native Avatar and UI Automation profiles passed.

The group layout update passed 1,798 workspace Release tests across 184 suites, with seven
ignored. The standalone CLI consumer installed Avatar and its direction dependencies from
source, compiled with warnings denied, and verified both ordinary child margins in native
layout.

## Acceptance scope

The six parts, all three sizes, authored roots, nested Avatar and Portal composition,
RTL group spacing, image lifecycle and accessible names are covered by Release regressions
and pinned source comparisons. Real DX12 windows cover client resizing, input, image
exit and reversal, deadline replacement and Windows UI Automation. Offscreen DX12 frames
cover display scales from 125% to 200% with the same native layout and paint path.
The test machine has one monitor. Moving the window between monitors at different system
DPIs was outside this comparison. Fractional SVG edge coverage can differ between the
native and browser rasterizers as described above. Application IO and source selection
belong to the application resource boundary.
