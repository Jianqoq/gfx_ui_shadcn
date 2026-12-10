# Native Card composition

The completion target is all seven pinned Base exports: Card, CardHeader, CardTitle,
CardDescription, CardAction, CardContent and CardFooter. They are independent native containers;
none creates another part or assumes that an application has authored one. Card stays
`in_progress` until its complete composition/render/attribute and raster contract has been reviewed.

## Source behavior

The reference uses the pinned official install transform, then compiles those installed components
against the pinned Tailwind/Base dependencies. This distinction matters for Vega: the official
style-map transform flattens the raw questionnaire-choices selector into an unconditional
`flex flex-col gap-3` CardContent recipe. The native component follows that real installed output.
The raw immutable source and its hashes are unchanged.

| Part | Native defaults |
| --- | --- |
| Card | Column, 14px/20px inherited body metrics, card foreground/background, rounded overflow, outside 1px ring; Vega additionally has its independent outer shadow. |
| Header | Actual grid, 4px gap, min-content implicit rows; any Action descendant enables `1fr auto` columns and any Description descendant enables two auto rows. |
| Title | Neutral container, heading font, weight 500; 16px with Nova 22px/Vega 24px line height. Any small Card ancestor selects 14px with 19.25px/21px line height. No implicit accessibility heading. |
| Description | Neutral container, inherited 14px/20px metrics and muted foreground. |
| Action | Grid column 2, row 1 spanning two rows, start/end alignment. Arbitrary retained controls are children, not replaced text. |
| Content | Inherited horizontal spacing; Nova block flow and installed Vega column flow with 12px gap. |
| Footer | Row with centered cross-axis alignment. Nova has muted/50 fill, top border and padding; Vega has horizontal padding, with optional border-class top padding. |

Default/small Card spacing is 16px/12px for Nova and 24px/16px for Vega. Each Card can
override its spacing property independently. Standalone parts have zero spacing where
the custom property is absent. Nova removes bottom padding for any mounted descendant
with the card-footer slot, including hidden and nested descendants. Vega preserves its
bottom padding. A direct first image removes top padding.
`CardImage` applies the direct image corner recipe to a Rect. Use `CardImageRender<W>`
to apply it to an authored native image surface. Both publish the source image tag and
let the application supply its brush, size and image semantics. See
[authored images and first/last selectors](card-authored-images.md).

## Native API and ownership

Configure each authored part with its theme and put arbitrary native content in its root's
`DynChildren` handle. Factories retain their own typed widgets and local control state. The native
scene and shared acceptance fixture in `examples/cards.rs` / `examples/support/card_fixture.rs`
show complete compositions without a fixed template. `CardProps` accepts static or live size
and spacing. `CardSectionProps::border` represents the caller's border-b/header or border-t/footer
class. A separately authored numeric border width has independent layout behavior.

The real DynChildren surface paints background, rounded clips, ring and shadow at the same root
ID, with no surface/copy/body/rule layout wrappers. The ring reserves no border space; the Footer
border does reserve space. Shared inherited text declarations preserve each descendant's explicit
font/line-height/color setters. Component defaults and authored root fields have independent
sources: changing only family retains CardTitle's size/line height/weight, and a recipe
reconfiguration preserves the application's live source. See [native text styles](text-style.md). Later caller padding setters likewise override the default recipe
through actual structural updates.

Structural facts come from actual layout ancestry in a weak, window/tree-local typed registry.
Topology, source presence, attributes and scope changes invalidate cached facts. Stable frames
skip structural work, and palette-only updates preserve membership and text measurements. Registry entries do
not retain component callbacks, models or widgets. Actual removal, failed construction, widget
retirement and whole-context teardown retire leases; retained old size sources cannot publish into
a replacement. Equal numeric IDs in another window are unrelated. No process-global registry,
Taffy patch, manual positioning or component-specific layout compensation is used.

Nested queued factories commit on the Core's eligible native frames. Headless acceptance therefore
drives real frames until topology and redraw demand are quiet; one-frame layout retry completion
is not a claim that all later child transactions have committed. Actual-window acceptance waits
for native idle before capturing. This is test scheduling, not a component delay or fixed retry hack.

## Overflow in constrained layouts

Card applies the source's overflow-hidden to both layout axes. Its rounded surface
also clips painting and hit testing. A paint clip alone left the automatic
minimum size at the content size, so a 200px child forced Card beyond a 96px
Flex parent. With the official Taffy overflow rule, the Card fits the parent and
the child retains its authored dimensions. Callers can override the layout
overflow independently through StyleExt.

The regression covers Nova and Vega in a horizontal flex row, a vertical flex
column and a grid. In all six cases the installed official Card measures 96×80px
around a 200×144px child. An explicit overflow-visible override restores the
automatic content minimum. Reproduce the browser measurement with
node reference/check-card-overflow.mjs and the native geometry with
cargo test --release --features dx12 --test card_clipping.

The broader actual-window matrix also passed with this layout rule enabled. Across
20 Nova/Vega scenes, 800 Card boxes, 16 inline anchors, 144 live spacing boxes,
12 query boxes and 86 structural paint samples match the installed browser
reference. Maximum measured geometry deviation is 0.028137px.

## Positioned children and rounded overflow

The seven official Card parts are static by default. A Card can contain an
absolutely positioned child anchored by a positioned ancestor outside the Card.
That child can paint and receive pointer input outside the Card's rounded
padding box. In-flow children and children positioned relative to the Card
still use its clipping boundary. The old hard subtree clip and the renderer's
default Relative position both prevented that behavior.

The native parts establish the static default once at construction. A caller
can set its own positioning before or after configuration and keep it across
theme and spacing changes. The Card's rounded mask uses the renderer's
containing-block chain, and `card.root.clip_children(false)` disables the
same boundary. The Chromium checker compares direct and CardHeader-nested
children in Nova and Vega light and dark. The native regression checks their
coordinates and hit regions on the same mounted Card as its position changes.
The four actual DX12 windows agree on all 16 geometry, paint and dispatched
pointer probes. Run the `card_positioned_overflow` Release example with
`SHADCN_STYLE=nova|vega` and `SHADCN_MODE=light|dark` for the native checks
and captures. The existing structure scenes also pass with 136 layout boxes
and 40 paint samples across the same profiles.

## Live spacing and edge-to-edge content

`CardProps::spacing` is a fixed override in logical pixels. Bind `spacing_source` to a
`StateCell<CardSpacing>` to update the same declaration while the Card is mounted.
`CardSpacing::pixels` accepts finite nonnegative lengths, including zero. A live source has
priority over the fixed override. Publishing `CardSpacing::default()` returns to the active
theme and effective size.

```rust
use gfx_ui_shadcn::{card::{CardProps, CardSpacing}, gfx_ui::var::StateCell};

let spacing = StateCell::new(CardSpacing::default());
card.configure(ctx, &theme, CardProps {
    spacing_source: Some(&spacing),
    ..Default::default()
})?;
// In the handler for a spacing control.
spacing.set_if_changed(CardSpacing::pixels(20.0)?);
```

Previously the override was captured as a constant during configuration. Changing it required
reinstalling the part's style bindings, and arbitrary children could only repeat that value
by hand. The retained source now updates the existing spacing scope. Card gap and padding,
section padding, and caller styles can use one value. Each nested Card supplies its own scope.
Reparenting uses the actual new ancestry, and replacing the source retires its old subscription.

Each part exposes `resolved_spacing()` for a caller's styles. The nearest Card drives the
result after native preparation. Use negative inline margins on an auto-width child to reach
both edges and a negative bottom margin on CardContent to cancel the gap before a footer.
This follows the [official spacing example](https://ui.shadcn.com/docs/components/base/card#spacing).

```rust
use gfx_ui_shadcn::gfx_ui::{
    layout::StyleExt, lib::taffy::LengthPercentageAuto, var::DerivedCell,
};

let spacing = content.resolved_spacing();
let bleed = DerivedCell::computed_eq([spacing.dependency()], move || {
    LengthPercentageAuto::length(-spacing.get_val())
});
content.margin_bottom(&bleed);
paper.margin_left(&bleed).margin_right(&bleed);
```

Keep the derived binding in the caller's widget for the lifetime of those layout declarations.
[The native spacing example](../examples/support/card_spacing_fixture.rs) also binds a positive
inset for the text inside its full-width surface.

## Authored attributes and source presence

The seven parts publish their source slots and Card publishes its live size. Wrap any part
in DataAttributes to apply authored values on the same native node. An empty value
is an explicit attribute. Use `Attributes::without` to remove the effective attribute and
an empty declaration set to reveal the component default.
For example, this uses the small recipe through the effective attribute.

```rust
use gfx_ui_shadcn::{
    card::{Card, CardProps},
    data::{Attributes, DataAttributes},
    gfx_ui::{build::Widget, var::State},
};

let mut card = DataAttributes::<Card>::build(ctx)?;
let attributes = State::new(Attributes::default().with("size", "sm"));
card.configure(ctx, &attributes)?;
card.root.configure(ctx, &theme, CardProps::default())?;
```

Header and Card detect action, description, and footer slots on arbitrary mounted
descendants, including ordinary native hosts. A typed part keeps its recipe after
renaming its slot. The effective size of the nearest Card controls inherited spacing.
A Title uses the small font recipe whenever any Card ancestor has the effective small size.
An ordinary host carrying size and slot attributes does not create a named Card group.

The structural cache resolves effective values through the existing window-local attribute
index. It visits matching providers and their ancestors once per revision and leaves stable
frames untouched. First and last image rules filter source-absent subtrees and project the
children of native assembly hosts into their source order. CSS-hidden elements remain present.
Each parent with direct images resolves its two source-element edges once.

## Structure on the first committed frame

A queued child can commit after its ancestor consumed the Card facts. A later Card part may
even refresh the shared index before the layout pass. The old Card could present one frame
with previous padding, grid tracks or title metrics while the new structure was already live.

Card parts now check the facts they consumed against the committed structure after
preparation. A changed fact retries preparation within that frame before layout and paint.
The checks use the existing cached structural index and weak part ownership.
A newly queued nested factory still becomes eligible at its normal native frame boundary.
Once its child commits, the same frame uses the new selector values.

Three regressions assert the first settled frame after a hidden Footer marker mounts or
retires, an inset leading image mounts or retires, and a later sibling publishes size, Action,
Description and Footer attributes. The image test also checks the rounded hit shape at an
inset corner. The attribute test places a CardContent after the publisher so the shared
cache refreshes before the final comparison.

The real-window scene cycles default, small with a visible Footer, small with a hidden Footer,
and restored default. It verifies the same retained title and action on both sides and exercises
Tab, Space and pointer activation. The four Nova and Vega light and dark scenes compare
136 live boxes and 40 structural paint samples, with at most one RGB unit of paint difference.

At the earlier checkpoint, the unmodified browser's implicit Title and Description
columns differed by at most 0.592773px when the Action slot was removed. Chromium
measures a 16px Inter title advance of 134.890625px with its default optical sizing
and 136.0625px in the optical-none control. The two implicit tracks share the
available space, moving the column by about half the change in advance.

With the theme's prepared Inter face at 16px, the 136 native boxes now match
unmodified Chromium within 0.013672px. The separate optical-none control differs
by up to 0.586914px across the 16 affected cells. All 40 paint samples and the
retained control interactions pass again.

Run `node reference/capture-card-structure.mjs`, then the `card_structure` release example
with `SHADCN_CAPTURE=1`, `SHADCN_STYLE=nova|vega` and `SHADCN_MODE=light|dark`.
`python tools/compare_card_structure.py` gates unmodified Chromium and reports the control.

[Native Nova default Card](screenshots/native-card-structure-nova-light-initial.png) ·
[Chromium Nova default Card](screenshots/browser-card-structure-nova-light-initial.png)

[Native Vega expanded Card](screenshots/native-card-structure-vega-dark-expanded.png) ·
[Chromium Vega expanded Card](screenshots/browser-card-structure-vega-dark-expanded.png)

## Inline content and literal text

Use `InlineText` for mixed text, explicit span weights, hard breaks and links inside CardTitle,
CardDescription or CardContent. It inherits the Card part's typography and shapes one text
source. Each real link receives a separate native input and accessibility target. The application
supplies its navigation callback via `TextLinkEvents`. An anchor without a destination remains
ordinary text. The Card module reexports both text helpers, so installing Card includes their
source.

Use `TextNode` for a consecutive run of direct literal strings in a flex Card. The old edge
check treated every native layout node as a source element. That incorrectly disabled edge
image styling when literal text occurred next to the image. The new source-element projection
skips the text for selector matching and preserves its native layout space. Normal whitespace
collapse also removes an empty anonymous flex item. These follow the
[CSS flex item](https://www.w3.org/TR/css-flexbox-1/#flex-items) and
[first-child selector](https://www.w3.org/TR/selectors-4/#first-child-pseudo) rules.

```rust
use gfx_ui_shadcn::card::TextNode;

card.root.handle().push_with::<TextNode, _>(|text, _| {
    text.set_text("Image credit")
})?;
```

See [Prose](prose.md) for mixed runs and [the shared example](../examples/support/card_fixture.rs)
for a Card with emphasis, a wrapping link and an image between literal text runs.

The [segment-break comparison](prose.md#segment-breaks-across-text-leaves)
covers source whitespace around inline links within title and description.
CardTitle and CardDescription can host an actual Badge or Button between text
runs. The paragraph uses the control's natural size and baseline to wrap the text,
and repositions the same native instance as the Card resizes. See [Prose](prose.md#native-controls-between-text-runs)
for the binding and measurement rules.

The native DX12 and pinned Chromium fixtures each exercise Nova/Vega, light/dark,
LTR/RTL, and two additional cases with links on both sides of the Button. Across
Card widths of 260px, 172px and 122px, both surfaces preserve Button focus and
identity, support Enter and pointer activation, and place the Button between the
links in Tab order. In all 30 states, the Card, Title and Description boxes
match exactly. The Badge and Button also match the browser's vertical position
and height. Their widths differ by at most 0.0078125px.

The narrow Vega title leaves the Badge alone on a 24px row. Previously, the
renderer used the Arial fallback metrics of the U+FFFC marker, moving that
row's baseline to 17px. The shared text projection now uses the paragraph's
resolved Inter metrics and keeps the 18px baseline used by Chromium. The
browser comparator gates all vertical coordinates exactly and still checks
focus, keyboard and pointer activation after wrapping.

The bundled theme now loads a prepared Inter face at the title's 16px optical
coordinate. With the original Chromium defaults, the maximum Badge horizontal
offset drops from 0.671875px to 0.015625px. The Button's maximum remains 0.028321px.
The automated comparison gates these residual horizontal advances and exact
vertical coordinates. [Optical font coverage](cosmic-text-optical-sizing.md)
describes the shipped instances and the remaining coordinate and raster checks.

Build with `cargo build --release --locked --features dx12 --example card_inline_widgets`.
Run `node reference/capture-card-inline-widgets.mjs --capture-native` to reproduce
the native and browser screenshots, interaction checks and comparison in
`artifacts/card-atomic-inline`.

## Inline layout direction

Apply `LayoutDirectionProvider<Card>` for a direction declaration on the Card itself.
A provider on an authored ancestor also reaches the Card. The closest declaration controls
its native layout, including the logical grid columns in CardHeader, CardAction placement
and Footer row order. Nested Cards can declare their own LTR or RTL scope. These rules use
the official Taffy direction on the actual retained nodes.

```rust
use gfx_ui_shadcn::{
    card::{Card, CardProps},
    gfx_ui::{build::Widget, var::StateCell},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
};

let direction = StateCell::new(LayoutDirection::Rtl);
let mut card = LayoutDirectionProvider::<Card>::build(ctx)?;
card.root.configure(ctx, &theme, CardProps::default())?;
card.configure(ctx, &direction)?;
```

Card's default text styles align to the declared inline start. CardContent keeps
caller-authored typography and inherits the Card defaults for unspecified fields.
A later native layout or text declaration can override the corresponding local style.
Changing the direction preserves retained widgets, semantic order and Tab order.
Moving a part to another scope switches its inherited declaration. Replacing a
provider input retires the previous source.

The failed-first regression showed that applying native direction only to an outer
node left the header action and footer order unchanged. The fix propagates the
declaration to the Card parts that actually perform layout. The Base UI keyboard
direction continues to use [its own context](direction.md).
The shared scene uses `dir="rtl"` and nested `dir="ltr"` on the browser side, and
the native layout provider on the same parts. See [shadcn's RTL guidance](https://ui.shadcn.com/docs/rtl).

## Header inline size

CardHeader implements the installed `card-header` named inline-size container.
Its children determine block height and their own placement. For an auto-sized
Card, the Header contributes its own padding and explicit grid tracks and gaps.
A Header with an Action in a max-content Card therefore contributes 36px in
Nova or 52px in Vega. A width supplied by CardContent or the caller still gives
the Header its normal layout width.

`use_card_header_inline_size(ctx, owner)` observes the closest ancestor Header's
content box in logical pixels. A Header can read an outer Header. The reading
starts at `None` and publishes when native layout commits a width. It follows
reparenting, and a retained reading stops receiving updates when its owner
retires. Keep the reading in the caller widget and call `prepare(ctx)` from
its prepare hook.

```rust
let query = use_card_header_inline_size(ctx, marker.as_ref())?;
let width = query.source().clone();
let fill = Derived::computed_eq([width.dependency()], move || {
    Brush::Solid(if width.get_val().is_some_and(|width| width >= 230.0) {
        Color::rgba(22, 163, 74, 1.0)
    } else {
        Color::rgba(100, 116, 139, 1.0)
    })
});
marker.color(&fill);
// Retain query and fill in the caller widget.
```

[Native width query example](../examples/support/card_container_fixture.rs)

The earlier native grid allowed its title and action to widen an auto-sized Card.
The layout adapter now isolates intrinsic inline measurement with the official
Taffy algorithms. The normal layout pass still sees every child. The actual
window test holds the Header at 280px and changes its padding. The content width
crosses the 230px breakpoint and updates the caller's paint on the same marker.
The two color panels can update independently. [CSS container size queries](https://www.w3.org/TR/css-conditional-5/#size-container)

## Relative leading

CardTitle retains the source's unitless leading declaration: 1.375 in Nova and 1.5
in Vega, including the small Card. Card/CardDescription text-sm defaults retain
20/14 leading. A caller changing only font size therefore keeps the same rule
instead of the original configured pixel height. Explicit descendant fonts resolve
that inherited rule against their own effective size.

The retained [text-style matrix](text-style.md) adds root 18/24px, child 28px,
small and small-with-authored-size cases. Default-source line declarations and all
288 part boxes per condition match exactly across four profiles. This does not
close the independent [optical-size font boundary](cosmic-text-optical-sizing.md)
or arbitrary styled inline-content review.

## Evidence

`tests/fixtures/card-cases.json` drives both the official browser scene and the actual native
window. The browser records default/small, independent parts, hidden/nested selectors, nested
Card scopes, borders, custom spacing, direct edge images, authored slot and size overrides,
mixed inline content and Header inline containment in both styles and color modes.
`tests/cards.rs` compares every visible authored box and inline anchor against that source
evidence with a 0.03px bound. Separate semantic and edge regressions cover empty cards,
invalid settings, source replacement, redraw scheduling, actual reparenting, removal,
rejected factories, cross-window and retired configuration, literal text collapse, and
explicit descendant font and caller padding overrides.

The Card surface now also clips arbitrary external static hierarchies through every root alias,
without requiring a second caller-authored `#[clip]`. The regression fails on Core 546c972 when
an external child crosses the right edge, then passes on Core 9cdd697 at both that edge and a
rounded corner in both styles/modes. Explicit caller overflow overrides still work without
remounting. All seven parts in one external typed hierarchy additionally match the official
installed-source default composition (24 authored boxes across Nova/Vega, 0.03px bound).
Core owns the actual paint/input boundary, rather than a Card-specific clipping workaround.
Its separate actual-window acceptance covers static and runtime children, aliases and portals.

The actual spacing scene clicks the 16, 20, 24 and 32 pixel controls on independent Cards
and restores the default and small recipes. It checks that those operations retain all native
parts and that the edge-to-edge surface still meets the footer. The matching Chromium run
proves the same behavior using the installed components and one inherited CSS declaration.

The direction scene verifies an RTL header, Arabic copy, right-aligned inline links,
and a nested LTR Card. Each theme matches the source Tab order for all 16 focus targets.
The Arabic sample explicitly uses Arial in both renderers to compare the same system
font. The Windows theme now prefers fallback families by the window's document language.
The mixed-script [font fallback comparison](card-font-fallback.md) gates actual selected
families and ink against Chromium using the same language in each profile.

A Card root or any native subtree can declare a font fallback locale through
`TextStyle::fallback_locale`. The language joins the existing inherited text
style and can change on retained children. The [local language matrix](card-font-fallback.md#local-language-in-a-card)
compares the installed Card and DX12 with the same English window language
and a separate language on the Card subtree.

[Inline text spans](card-font-fallback.md#languages-in-one-card-paragraph) can
supply their own preferred fallback locale in the same paragraph. The shared
text flow keeps span metadata and selects each physical face before layout.

The [mixed-font RTL order reproduction](card-font-fallback.md#official-upstream-recheck)
records the visual order difference in the official Cosmic Text dependency.

The browser capture scopes dependency scanning to its own entry. The 20 DX12 windows
cover both styles and color modes, including physical Action-button focus and click, and
Tab, Space and Enter on inline links. The previous browser measurements were reproduced
exactly before recording the new cases. 800 initial layout boxes, 16 inline anchors,
144 live spacing boxes and 12 live query boxes match, with a maximum delta of 0.028137
logical pixels. The 86 structural paint samples cover the ring, shadow, surface,
image corners and the custom container-query colors.
Run `node reference/capture-cards.mjs` to capture the browser and
`python tools/compare_cards.py docs/screenshots` to check the stored geometry and
surface samples. The regression tests also exercise live attribute changes and
distinguish hidden elements from retained source-absent siblings.

[Native Header query](screenshots/native-cards-nova-containment-compact.png) ·
[Chromium Header query](screenshots/browser-cards-nova-containment-compact.png)

[Native RTL Card](screenshots/native-cards-nova-direction.png) ·
[Chromium RTL Card](screenshots/browser-cards-nova-direction.png)

[Native 32px spacing](screenshots/native-cards-vega-spacing-32.png) ·
[Chromium 32px spacing](screenshots/browser-cards-vega-spacing-32.png)

[Native mixed inline content](screenshots/native-cards-vega-inline.png) ·
[Chromium mixed inline content](screenshots/browser-cards-vega-inline.png)

[Native attribute composition](screenshots/native-cards-nova-attributes.png) ·
[Chromium attribute composition](screenshots/browser-cards-nova-attributes.png)

![Native composable Card](screenshots/native-cards-nova-composition.png)

![Official installed Card](screenshots/browser-cards-nova-composition.png)

![Native edge images and Vega shadow](screenshots/native-cards-vega-media.png)

## Display scale and fractional edges

The installed Card fits its box edges in logical pixels before applying display
scale. Device-pixel fitting shifted the ring, image and border to different rows
when the same authored box had fractional dimensions. Card, Header and Footer
use the renderer's layout pixel grid. CardImage takes that fitted box and aligns
the image draw again at the device scale. The positioning-aware overflow mask
uses the owner's fitted padding edge for visual clipping, while pointer geometry
continues to use the exact layout bounds.
[CSS rounded overflow clipping](https://www.w3.org/TR/css-backgrounds-3/#corner-clipping)

Run `node reference/capture-card-scales.mjs`, capture the `cards` example with
`SHADCN_CAPTURE=1` and `SHADCN_CARD_SCALES=1` for both styles, then run
`python tools/compare_card_scales.py`. The matrix includes the default and small
compositions, first and last image corners, and authored fractional positions,
widths and heights. The example captures through the live DX12 device at
100%, 125%, 150% and 200%, without altering Windows display settings.

The 24 frame pairs agree across 768 authored boxes within 0.014648 logical
pixels. The 1,376 paint samples differ by at most two RGB levels, or three on
the composited Vega shadow edge. All 128 image corner masks match within one
physical pixel. The separate positioned-overflow fixture also passes native
paint and pointer checks in each style and palette.

[Comparison report](screenshots/card-scale-comparison.json) ·
[Chromium edge capture at 150%](screenshots/browser-card-scale-vega-raster-150.png) ·
[DX12 edge capture at 150%](screenshots/native-card-scale-vega-raster-150.png)

## Authored alignment inheritance

Card, Title and Description previously installed physical left/right alignment as part of their
direction fallback. Unlike the pinned source, that shadowed an authored parent text-align such
as Center, Left or Right. Their recipes now preserve sparse native ancestor alignment and use
logical Start only when none is declared. The native Text leaf resolves Start/End against its
inherited alignment direction, so a nested LTR Card does not inherit a frozen outer right edge.
The alignment direction does not override glyph bidi shaping. Header, Content, Action and
Footer retain their existing declarations. Nearest local container styles and explicit Text setters
keep priority. Clearing/replacing a parent style and changing the unscoped direction preserve the
same Card and Text nodes. This fixes the cascade root cause; no typography offset, descendant
mutation or Taffy modification is involved.

The SDK's complete-style and currentColor readers share a cached native ancestry/lifetime protocol.
These Card readers exclude their own owner to avoid self-feedback. Stable frames reuse sources and
subscriptions; color-only changes do not change the resolved alignment or reshape text. The text
recipe lives in its own module, separately from layout and surface decoration.

Run the [native example](../examples/card_alignment.rs) with:

```powershell
cargo run --release --features dx12 --example card_alignment
```

Its physical controls change the authored parent's alignment and restore the RTL/LTR default.
Five integration regressions cover both styles, both directions, physical alignments, live updates,
default restoration, nearer/explicit overrides, nested opposite directions and unscoped Latin/Arabic
text. The official source scene is generated from the
same pinned installed components: run node reference/capture-card-alignment.mjs, capture the four
native style/mode combinations, then python tools/compare_card_alignment.py docs/screenshots.
The native fixture records buffer alignment/font size after child preparation, and the comparator
checks final screenshot ink directly. It does not read uncommitted text geometry during preparation.

The 24 retained source/native states match all 144 part boxes exactly and all 96 actual font sizes
and alignment values. The 96 screenshot ink pairs differ by at most one physical pixel horizontally,
with glyph bearings and rasterization measured separately from the layout boxes.

[Native centered composition](screenshots/native-card-alignment-nova-light-initial.png) ·
[Official centered composition](screenshots/browser-card-alignment-nova-light-initial.png) ·
[Native restored RTL default](screenshots/native-card-alignment-vega-dark-default_rtl.png) ·
[Comparison report](screenshots/card-alignment-comparison.json).

The final SDK revision also reruns the original 20 DX12 scenes: all 800 part boxes, 16 inline
anchors, 144 live spacing boxes, 12 container-query boxes and 86 structural paint samples retain
their official-source match (maximum box delta 0.028137px). The nested opposite-direction geometry
is part of this existing source oracle, as well as the new direct text-alignment regression.

## Composed native controls

The Card form example authors Input, Checkbox, Switch, Label and Button into the seven independent
parts. It uses only public native APIs. Application-owned input, checkedness, action count and
Card size remain separate from presentation. Label pointer activation, Input editing/Tab,
Checkbox Space, Switch Enter, Save disabled state, actions and Reset are compared with the pinned
installed components. Palette and default/small size changes retain the actual control identities
and their state. Nova and Vega are tested as separate official install products; changing a CSS
wrapper does not turn one installed source component into the other.

This review found an unrelated but blocking composition error in Checkbox/Switch: both rejected
an omitted explicit name even though the source permits external Label naming. The shared native
checkable installation now clears an omitted/whitespace explicit declaration, retaining its Label
relations. The old invented constraint and its missing-name rejection test are removed. Three
failed-first regressions cover default configuration, Label associations and retired-name cleanup;
real foreign-window atomic-failure coverage remains.

The four source/native profiles compare 52 retained interaction states, 156 live Label relations
and 572 actual part/control boxes. All state, focus, disabled and relation records match.
The maximum box difference is 0.009765625px.

The Windows UI Automation capture reads the actual provider names and roles for the three
form controls and four buttons in each profile. It sets the text through ValuePattern,
uses TogglePattern for Checkbox and Switch, and invokes the size, theme and reset buttons.
The input value and checked states survive the size reflow, and each control retains its provider through
those operations. Chromium exposes the same names through its textbox, checkbox, switch and
button roles. Windows exposes the Switch as a Button with TogglePattern.

Run `tools/capture_card_form_uia.ps1 -Executable <path-to-card_form.exe>` for the native
platform check. [Windows UI Automation receipt](screenshots/card-form-windows-uia.json)

Run cargo run --release --features dx12 --example card_form. To reproduce the source comparison,
run node reference/capture-card-form.mjs, capture all four native profiles with SHADCN_CAPTURE=1,
then python tools/compare_card_form.py docs/screenshots.

[Native Card form](screenshots/native-card-form-nova-light-initial.png) ·
[Official Card form](screenshots/browser-card-form-nova-light-initial.png) ·
[Interaction/layout report](screenshots/card-form-comparison.json).


## Physical Portal composition

Card selectors and inherited spacing follow the projected physical source tree.
The default Portal surface starts its own spacing, descendant selectors, Header queries
and CSS direction scopes. React-style direction context follows logical ownership.
[Root cause and reproduction](card-portals.md)

## Windows acceptance

All seven exported Card parts and both sizes are verified against the pinned Base source
on Windows DX12 in Nova and Vega, light and dark. The window comparisons exercise layout,
spacing, media edges, borders, inline content, form controls, and the default Portal boundary.
The composed form also passes the platform accessibility checks above.

The prepared native text layout corrects mixed-font, right-to-left word order while using
the official Cosmic Text dependency. All eight mixed-font Card text boxes match Chromium's
visual run order in the strict comparison.
[Font fallback reproduction and comparison](card-font-fallback.md#languages-in-one-card-paragraph)

The full desktop Card matrix used renderer `fedcbb67b4bf7aed50272432f2550b4fce1bd4cb`.
The mixed-font RTL check used renderer `8f60bce6c96ef033a9e00900331490e73ef15891`.
