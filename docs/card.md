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

Default/small Card spacing is 16px/12px for Nova and 24px/16px for Vega. A spacing override replaces
the nearest Card custom property, not every nested Card declaration. Standalone parts have zero
spacing where the custom property is absent. Nova removes bottom padding for any Footer descendant,
including hidden/nested footers; Vega preserves it. Only a direct first image removes top padding.
`CardImage` is an additional native image-surface helper for those direct first/last-image selectors;
it owns one real image-painted Rect. The application supplies its Brush, size and image semantics.
It is not an additional official Card export or a new downloader/image-cache layer.

## Native API and ownership

Configure each authored part with its theme and put arbitrary native content in its root's
`DynChildren` handle. Factories retain their own typed widgets and local control state. The native
scene and shared acceptance fixture in `examples/cards.rs` / `examples/support/card_fixture.rs`
show complete compositions without a fixed template. `CardProps` contains size, an optional live
size source and optional spacing; the obsolete title/description/footer/action template flags are
removed. `CardSectionProps::border` represents the caller's border-b/header or border-t/footer
class, because a separately authored numeric border does not imply a CSS class selector.

The real DynChildren surface paints background, rounded clips, ring and shadow at the same root
ID, with no surface/copy/body/rule layout wrappers. The ring reserves no border space; the Footer
border does reserve space. Shared inherited text declarations preserve each descendant's explicit
font/line-height/color setters. Later caller padding setters likewise override the default recipe
through actual structural updates.

Structural facts come from actual layout ancestry in a weak, window/tree-local typed registry.
A topology or membership/scope revision rebuilds the facts once; stable frames do no structural
walk, and palette-only updates do not rebuild membership or remeasure text. Registry entries do
not retain component callbacks, models or widgets. Actual removal, failed construction, widget
retirement and whole-context teardown retire leases; retained old size sources cannot publish into
a replacement. Equal numeric IDs in another window are unrelated. No process-global registry,
Taffy patch, manual positioning or component-specific layout compensation is used.

Nested queued factories commit on the Core's eligible native frames. Headless acceptance therefore
drives real frames until topology and redraw demand are quiet; one-frame layout retry completion
is not a claim that all later child transactions have committed. Actual-window acceptance waits
for native idle before capturing. This is test scheduling, not a component delay or fixed retry hack.

## Evidence and remaining work

`tests/fixtures/card-cases.json` drives both the official browser scene and the actual native
window. The browser records default/small, independent parts, hidden/nested selectors, nested
Card scopes, borders, custom spacing and direct edge images in both styles and color modes.
`tests/cards.rs` compares every visible authored box against that source evidence with a 0.03px
bound. Separate semantic/edge regressions cover empty cards, invalid settings, source replacement,
redraw scheduling, actual reparenting, removal, rejected factories, cross-window/retired configuration
and explicit descendant font/caller padding overrides.

The Card surface now also clips arbitrary external static hierarchies through every root alias,
without requiring a second caller-authored `#[clip]`. The regression fails on Core 546c972 when
an external child crosses the right edge, then passes on Core 9cdd697 at both that edge and a
rounded corner in both styles/modes. Explicit caller overflow overrides still work without
remounting. All seven parts in one external typed hierarchy additionally match the official
installed-source default composition (24 authored boxes across Nova/Vega, 0.03px bound).
Core owns the actual paint/input boundary, rather than a Card-specific clipping workaround.
Its separate actual-window acceptance covers static and runtime children, aliases and portals.

Full completion still requires arbitrary raw inline text/render/tag/attribute equivalents,
additional unusual image/content compositions and broad raster review. These remain work, not
a waiver or a verified Card. App migration and legacy retirement also remain part of the full
registry goal.


The current checkpoint passes 255 crate release tests, formatting and strict all-target Clippy;
its pinned Core and macro crates pass 1,274 release tests (one ignored). All ten actual native windows complete,
including physical Action-button focus/click in both styles. The browser reference rerun is byte
identical to the stored measurements. `python tools/compare_cards.py docs/screenshots` matches 440 authored boxes
with maximum difference 0.014648 logical px and checks 18 ring/shadow/surface pixel samples.
These checks prove the named cases, not unrestricted visual or API parity.

![Native composable Card](screenshots/native-cards-nova-composition.png)

![Official installed Card](screenshots/browser-cards-nova-composition.png)

![Native edge images and Vega shadow](screenshots/native-cards-vega-media.png)
