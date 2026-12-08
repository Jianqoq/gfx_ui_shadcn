# Badge

The pinned Base implementation has six variants and accepts a caller's render
element. Native Badge styling can be used on the standard text label or on the
actual root of an authored widget. [Official Badge source behavior](https://ui.shadcn.com/docs/components/base/badge)

`Badge::configure(theme, BadgeProps { .. })` remains the convenience path for a
single label and an optional leading SVG. Use `BadgeRender<DynChildren>` for
arbitrary children or `BadgeRender<Rect>` for a static hierarchy. An application
widget can implement `BadgeSurface` by exposing its actual Rect root. The
alias adds no layout, paint, focus or semantic node.

```rust
badge.configure(
    ctx,
    &theme,
    BadgeRenderProps {
        variant: BadgeVariant::Outline,
        anchor: true,
        ..Default::default()
    },
)?;
badge.root
    .semantic_role(SemanticRole::Link)
    .semantic_url("#verified")
    .accessible_name("Verified")
    .activation_keys(ActivationKeys::Enter);
badge.root.interaction_handle().set_focus_target(true);
badge.root.on_activated(ctx, move |event| navigate(event));
```

The authored host owns activation, URL, accessible name and focus eligibility.
`anchor` selects the source's anchor-only hover rules. An anchor placeholder
can use those rules without an activation handler. The wrapper observes native
hover and focus-visible without replacing the host's callbacks or promoting it
into Tab order. Live variant and invalid sources preserve the host identity
and replace the previous bindings when configured again.
[Runnable composition](../examples/support/badge_fixture.rs)

A hovered Link applies its underline to direct and nested in-flow native
`Text` automatically. The line follows the Badge's foreground even when a
descendant has its own glyph color. Local text decoration can add its own
line. Absolute positioning ends propagation from outside that subtree.
For atomic inline content, declare the boundary on its native root with
`ctx.set_text_decoration_boundary(root.id(), true)?`. The existing
`BadgeRender::underline()` signal remains available to callers that need the
geometry separately.
[CSS decoration propagation](https://www.w3.org/TR/css-text-decor-3/#line-decoration)

`badge_variants` exposes the same typed recipe used by both paths. Ghost
inherits its resting foreground. Default, Secondary, Outline and Destructive
apply anchor hover recipes. Ghost and Link also react on plain label hosts.
Invalid updates the accessible state and border. The 3px focus ring and
Chromium's two-band automatic outline share the real painted surface.

## Layout and input invariants

`BadgeProps::label` and the composable `TextNode` share one anonymous inline
formatter. Ordinary runs of spaces, tabs and line breaks collapse. Nonbreaking
spaces retain their width and a line feed adjacent to a zero-width space
disappears. A whitespace-only run removes the label from native layout, so
the default Badge is 18×20 empty and 28×20 with only a marked leading icon.
Reconfiguration keeps the Badge, label and SVG owners while changing the
displayed label and its presence. [CSS white space processing](https://www.w3.org/TR/css-text-3/#white-space-processing)

The former fixed Badge stretched in a 280px column. The root now uses
fit-content width and preserves the 20px border box, 4px gap, rounded clip,
nonshrinking layout and unwrapped text. Caller-authored widths and ordinary
text or layout declarations can override the local defaults.

A direct `Svg` child, including a root alias like `DataAttributes<Svg>`, gets
the recipe's 12×12 size and defaults to pointer transparency. An explicit
`PointerEvents::Auto` on the SVG can restore targeting. Nested SVGs keep
their authored size and pointer behavior. All SVG descendants without a
custom color follow the nearest native currentColor. Moving an SVG out of
the Badge restores its authored layout and pointer defaults. `BadgeIcon`
is a convenience alias for marking an edge. A raw SVG can use
`DataAttributes<Svg>` to supply the same `icon` attribute. Author child
order directly. The nearest layout direction controls that order. The pinned
LTR install retains the source's physical left and right padding declarations
when a caller sets RTL. Marked descendants also participate in the appropriate
padding selector, including hidden but source-present nodes.

The scope owns all live inputs and motion on the actual Badge node. The
initial style applies immediately. Subsequent padding, theme radius, color and
focus-ring spread use the existing native Motion driver. The rounded-4xl radius
is 2.6 times the theme radius. Layout is recalculated for padding changes.
Color, radius and focus paint preserve the retained root and children.

## Verification

`node reference/capture-badges.mjs` captures the hash-recorded installed Nova
and Vega sources in Chromium. `cargo build --release --features dx12 --example badges`
builds the native scenario. Run it with `SHADCN_CAPTURE=1`, `SHADCN_STYLE=nova`
or `vega`, and `SHADCN_MODE=light` or `dark`.
`python tools/compare_badges.py artifacts` compares actual layouts, keyboard
order, hover paint, underline placement, focus layers and the live Badge.
The four actual windows match 336 layout boxes within 0.047 logical pixels,
32 Tab stops and 228 structural paint samples, including 48 literal text and
icon configurations. Each captures an in-flight
padding width between the original and final boxes.
`tests/badge.rs` checks recipe endpoints, invalid and focus semantics, fit-content
layout, literal whitespace and label presence, atomic icon failure, and
retired-owner rejection. The same literal cases are consumed by the
browser and both native composition paths.

[Native literal text](screenshots/native-badges-nova-light-literals.png) ·
[Chromium literal text](screenshots/browser-badges-nova-light-literals.png)

[Native focus](screenshots/native-badges-nova-dark-focus.png) ·
[Chromium focus](screenshots/browser-badges-nova-dark-focus.png)

[Native Badge](screenshots/native-badges-vega-light.png) ·
[Chromium Badge](screenshots/browser-badges-vega-light.png)

[Native live radius](screenshots/native-badges-nova-dark-live.png) ·
[Chromium live radius](screenshots/browser-badges-nova-dark-live.png)

The SVG fixture uses raw, attribute-aliased, and convenience SVG children.
The native tests also verify nested sizes and real hit routing, including
explicit pointer overrides.

The underline fixture compares direct Text, a nested label with separate ink,
a direct blockified inline child, an atomic inline boundary and an absolute
child. The pixel comparator checks the originating color and the stroke row,
and verifies that the last two cases have no inherited underline. All five
labels return to their idle appearance when the pointer leaves. SDK tests
cover paint-only invalidation, live flow changes, source replacement and
reparenting.

[Native underline comparison](screenshots/native-badges-nova-light-decoration-hover.png) ·
[Chromium underline comparison](screenshots/browser-badges-nova-light-decoration-hover.png)

The verification covers the default installed themes on Windows. The dedicated four-profile
selection oracle confirms dragging across passive spans and anchor placeholders selects text;
linked anchors and buttons retain their native drag behavior. A root-owned native document now
automatically admits prepared text and applies inherited None/Text and actual host policy.
Later checkpoints cover explicit selected glyph ink, host policy and mixed-size inline leading.

## Shared selection model checkpoint

The ordinary-pointer oracle now runs all four Nova/Vega light/dark profiles from the pinned
installed Badge. Passive spans and anchor placeholders allow text selection. A linked anchor
and a button use their native drag behavior instead. The source capture also records 12 forward,
backward, cross-node and empty-boundary text ranges per profile, including atomic and absolute
children. [Capture driver](../reference/capture-badge-selection.mjs)

Rendered separators are not simply text-node concatenation. Blockified items contribute LF even
between empty endpoint fragments. An atomic item's trailing break appears only when that item's
text participates. The shared native TextSelectionGroup represents literal and AfterText boundaries
and projects a logical range onto the existing TextSelectionHandles. It does not create a second
text buffer or reshape glyphs. The independent consumer test runs all 48 source ranges on real
Badge children and checks that their layouts remain clean. [Native model regression](../tests/badge_selection_model.rs)

Membership and range updates preserve live native owners, retire removed highlights, reject
invalid UTF-8 boundaries atomically, and reconcile source-text changes. Publication owns unfinished
leaf writes so a reentrant clear cannot leave a superseded disjoint highlight behind. Appending an
unrelated member does not collapse/reselect retained text. This is shared selection infrastructure,
not a Badge-specific copy buffer or a temporary drawing workaround.

The native document owns ordinary pointer registration and inherited selection policy for
prepared Text, Button, TextLink and isolated editors. The later pointer comparisons include
horizontal padding, repeated presses and Shift extension. Broader formatting remains in review.

## Shared selection commands checkpoint

The same native model now supplies stable Copy / Select all commands, registered on an actual
document root with `BuildContext::register_fallback_command`. It adds no focus target or raw key
interceptor. Authored commands on the active route have priority over document defaults, including
when the authored input's copy action is disabled. Owner availability, modal boundaries, keymap
profiles and event retirement use the existing native command route.

The source-backed model regression checks Copy availability against all 48 browser-extracted
ranges, including literal breaks and empty atomic boundaries, without dirtying text layout.
`has_selection` queries live endpoints and separator rules without allocating selected-text Strings.
Commands keep only weak authority; retained actions disable when their final group retires.
A failed-first regression also fixed empty-to-populated source updates leaving Select all disabled
when there was no current range. This is state reconciliation, not a rendering workaround.

The [native command example](../examples/badge_selection_commands.rs) runs real primary-pointer
drags, Shift-click, keyboard and clipboard operations in Nova/Vega light/dark. Forward and reverse
drags cross the actual prepared Badge labels; Shift keeps the original document anchor. Labels
remain unfocusable. Input commands retain priority, a collapsed input blocks stale document copy,
and clearing the document disables Copy. The scenario restores the prior text clipboard.
Ordinary labels join the root-owned TextSelectionDocument automatically. Stable preparation
reuses membership revisions; a changed label reconciles its own native range without a source scan.

The shared SDK transaction also preserves word/line granularity across buffers. Semantic
regressions cover reentrant cancellation, superseded ranges, invalid hits and custom word callbacks
replacing their own rule or text. Pointer moves reuse native glyph geometry without reshaping or
copying selected-text Strings. Event-time modifiers survive queued button dispatch. This fixes
shared input/state ownership, not a Badge-local drag implementation.

## Rendered-host selection policy oracle

The [policy capture](../reference/capture-badge-selection-policy.mjs) tests 26 caller-authored host
cases in all four source profiles. It records both actual pointer selection and programmatic
Selection ranges; those are different capabilities.

| Actual source host / caller policy | Ordinary pointer | Programmatic range |
|---|---|---|
| Span, including a span with role=button | Selects text | Selects text |
| Anchor without href | Selects text | Selects text |
| Linked anchor | Alt selects characters. All enables whole-scope selection with the ordinary pointer. | Selects text |
| Button | An explicit Text or All declaration enables selection, including through inheritance. | Selects text |
| user-select:none without a child override | Excluded | Excluded |
| Span with user-select:none; child user-select:text | Selects text | Selects text |
| Draggable span under source preflight | Excluded, including Alt | Excluded |

The native application can declare `TextUserSelect::All` on the Badge's actual root. A click or
partial drag starting inside the label or on either side of its padding selects the complete
label. Ordinary drags from the padding start at the nearest prepared glyph edge. Pressing inside
an existing All selection preserves it until a stationary release. Moving retains the selection,
and Shift can trim a range already covering the All scope. The source fixture records these
gestures with the actual tag, inherited policy, platform and pinned source commit.

The native example contains real Badge, Button, TextLink and Input components under one
TextSelectionDocument. Its checks include inherited membership, forward/reverse
drags, Shift-click, command priority, explicit Button Text policy, style reset, linked-anchor Alt,
a keyboard-focused Link, a placeholder and live source changes. The actual Windows windows in
Nova/Vega light/dark compare native clipboard text with Chromium for text and padding clicks,
forward and reverse partial drags, repeat timing, movement and Shift.
Clearing the declaration restores ordinary selection. The native document replaces the
former component-local pointer adapter and manual member list. Pure focus paint is pointer-inert;
Input pseudo-content is fenced by the actual editor root. The source-installed consumer exercises
the same API. [Shared document contract and remaining work](document-selection.md)

The 104 source policy cases include ancestor declarations and child overrides. Explicit selected
glyph ink has a separate 20-case source/native checkpoint in the shared document contract.

The [Portal capture](../reference/capture-badge-portal-selection.mjs) uses the official Badge
inside actual React Portals in eight cases. The matching
[native example](../examples/badge_portal_selection.rs) exercises two inherited policies, a partial
drag in the Portal, and copied order before and after reordering the logical owners. All four
Windows profiles match the source clipboard text. Before the renderer fix, clicking the local
Badge copied the nested Portal labels too.

The [Badge and Alert oracle](../reference/capture-badge-alert-selection.mjs) covers 16 forward,
reverse and multi-fragment drags. Alert captions now use document selection when embedded in its
scope and preserve their local behavior elsewhere. The previous standalone path stopped the
selection at the first caption boundary. The [native example](../examples/badge_read_only_selection.rs)
matches the reference clipboard text in four actual Windows profiles. The same
profiles retain independent Copy behavior without an installed document.

The [inline-leading oracle](../reference/capture-badge-inline-leading.mjs) compares 12 actual
Badge layouts using fixed and unitless leading. In the fixed mixed-size case, the owning 14 px
style and the 22 px span both specify 28 px leading. The browser's line measures 31 px and its
baseline sits 16.5 px from the top of the fixed 20 px Badge. The old native row measured 28 px
and placed the baseline at 18 px. The renderer combines each run's leading before measuring the
row and shares that placement with paint, hit testing and selection. The native regression
checks the same line height, baseline and offset against pinned Chromium.

The [selection-decoration oracle](../reference/capture-badge-selection-decoration.mjs)
and [native window scenario](../examples/badge_selection_decoration.rs) exercise original,
authored and transparent foreground in Nova/Vega light/dark. An existing underline keeps its
normal ink outside the selected letters and follows the selection foreground inside. A clear
foreground removes the covered stroke. The renderer previously drew one line with its original
brush after painting the highlighted glyphs. It now partitions the stroke by visual row and the
prepared horizontal range, including when the underline extends below the highlight background.

Reproduce with `node reference/capture-badge-selection-decoration.mjs` and
`cargo run --release --features dx12 --example badge_selection_decoration`, with
`SHADCN_STYLE` set to `nova` or `vega` and `SHADCN_MODE` set to `light` or `dark`.

The [default selection oracle](../reference/capture-badge-default-selection.mjs) checks
selected text over black, white, red and blue Badge fills in all four Windows theme profiles.
When the browser window is active, the blue highlight exposes the underlying fill and the
selected glyphs are white. The native recipe supplies those default colors through Text
inheritance on the actual Badge root. An explicitly authored foreground or background retains
its local authority, and an authored background alone keeps the original glyph ink. The
old fixed opaque highlight lost the underlying Badge color.

Reproduce with `node reference/capture-badge-default-selection.mjs` and
`cargo run --release --features dx12 --example badge_default_selection` on Windows, using the
same theme environment variables as above.

The same oracle checks the selected range before focus leaves the window, while the window is
inactive and on return. In the 48 Chromium and Windows DX12 cases the inactive default is
translucent gray with dark text. On reactivation the original colors return and the selected
letters remain the same. Prior native draws kept using the active colors on blur. The renderer
now chooses the paint palette from the recorded window focus state and preserves local color
declarations, layout, selection cursors and copying.

An [authored selection-only underline](../reference/capture-badge-authored-selection-underline.mjs)
uses `TextStyle::selection_underline`. The 20-case source and native comparison covers three
offsets, an existing underline at a different offset, and an exact overlap. The added line is
restricted to the selected text. In an overlap its ink is above the original line and beneath
the text. Prepared layout and clipboard ownership are shared with the existing selection.

The [accessibility oracle](../reference/capture-badge-accessibility.mjs) verifies four static
captions, an authored link and an authored button in every style and mode. The
[Windows UIA capture](../tools/capture_badge_uia.ps1) checks the same six surfaces in the actual
native window. Ordinary Badge text had been absent from the platform accessibility tree because
the Badge left passive descendants without a text naming scope. The render root now opts into
the existing native descendant text semantics. The caption becomes static text. Explicit
control names, roles, activation handlers and focus eligibility remain owned by the render
target. The source installer regression also builds and reads the copied Badge independently.

## Windows acceptance

Badge and its variant recipe are verified against the pinned Base source. The evidence covers
the six variants, passive and authored interactive roots, live bindings, clipboard behavior,
and independent compilation and execution of the copied source. The Windows accessibility
and Chromium capture agree on the names and roles of all six cases across Nova and Vega in
light and dark. [Windows UIA receipt](screenshots/badge-windows-uia.json)

Native DX12 and Chromium render the plain, leading-icon and outline examples at 100%, 125%,
150% and 200% in both styles and color modes. The sampled ink has matching vertical extents.
Chromium and DirectWrite can produce different edge coverage at the same scale.
[Chromium at 125%](screenshots/browser-badge-dpi-nova-light-125.png)
[Native DX12 at 125%](screenshots/native-badge-dpi-nova-light-125.png)

The accepted native code uses renderer revision
`fedcbb67b4bf7aed50272432f2550b4fce1bd4cb`. This record applies to the stock component
and its supported native composition API on Windows. Shared selection and text layout
capabilities are tracked in [Document selection](document-selection.md).
