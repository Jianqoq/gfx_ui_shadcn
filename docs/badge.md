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
label.underline(&badge.underline());
```

The authored host owns activation, URL, accessible name and focus eligibility.
`anchor` selects the source's anchor-only hover rules. An anchor placeholder
can use those rules without an activation handler. The wrapper observes native
hover and focus-visible without replacing the host's callbacks or promoting it
into Tab order. Live variant and invalid sources preserve the host identity
and replace the previous bindings when configured again.
[Runnable composition](../examples/support/badge_fixture.rs)

`badge_variants` exposes the same typed recipe used by both paths. Ghost
inherits its resting foreground. Default, Secondary, Outline and Destructive
apply anchor hover recipes. Ghost and Link also react on plain label hosts.
Invalid updates the accessible state and border. The 3px focus ring and
Chromium's two-band automatic outline share the real painted surface.

## Layout and input invariants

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
The four actual windows match 216 layout boxes within 0.047 logical pixels,
32 Tab stops and 156 structural paint samples. Each captures an in-flight
padding width between the original and final boxes.
`tests/badge.rs` checks recipe endpoints, invalid and focus semantics, fit-content
layout, atomic icon failure, and retired-owner rejection.

[Native focus](screenshots/native-badges-nova-dark-focus.png) ·
[Chromium focus](screenshots/browser-badges-nova-dark-focus.png)

[Native Badge](screenshots/native-badges-vega-light.png) ·
[Chromium Badge](screenshots/browser-badges-vega-light.png)

[Native live radius](screenshots/native-badges-nova-dark-live.png) ·
[Chromium live radius](screenshots/browser-badges-nova-dark-live.png)

The SVG fixture uses raw, attribute-aliased, and convenience SVG children.
The native tests also verify nested sizes and real hit routing, including
explicit pointer overrides. The verification covers the default installed
theme styles on Windows. Automatic Link decoration for arbitrary native
text descendants and broader raster review remain open.
