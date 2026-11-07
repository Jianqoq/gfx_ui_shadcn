# Authored native text styles

Use a sparse native `TextStyle` on the actual component part whose text you want
to change. Supply a value, a `State<TextStyle>`, or an owned derived source.
The component retains its ordinary children, semantic identity and local state.

```rust
use gfx_ui_shadcn::gfx_ui::{
    Brush, Color,
    build::Widget,
    text::{Family, TextLineHeight, TextStyle, TextWeight},
    var::State,
};

let authored = State::new(TextStyle {
    family: Some(Family::Serif),
    weight: Some(TextWeight::BOLD),
    color: Some(Brush::Solid(Color::rgb(20, 60, 180))),
    ..Default::default()
});
ctx.provide_text_style(title.id(), &authored)?;

// Missing line_height preserves the component's unitless leading.
authored.update(|style| style.font_size = Some(18.0));

// Explicitly choose a unitless multiplier or an exact pixel length.
authored.update(|style| style.line_height = Some(TextLineHeight::Multiple(1.5)));
authored.update(|style| style.line_height = Some(TextLineHeight::Pixels(26.0)));

// Clear authored fields to resume current component defaults.
authored.set(TextStyle::default());
```

Registering before or after configuration has the same priority. Reconfiguration
replaces only the component's recipe producer and preserves the application's source.

## Resolution and ownership

At each native owner, authored Some fields overlay default Some fields. Missing fields
continue through that owner's defaults, then native ancestors. A local declaration
takes priority over a parent's inherited field. An explicit Text setter has highest
per-field priority. Replacing an authored source replaces the complete authored
declaration; setting a field to None resumes its default or inherited value.

`BuildContext::provide_default_text_style` is the component/theme recipe entry point.
It shares the native registry, cached ancestry and owner cleanup with authored styles.
Removing an owner releases its sources and owned producers. When sharing a
`Derived<TextStyle>`, pass an owned clone to each provider. Borrowing its State alone
retains a value, and the caller must then retain the producer itself.

Independent default/authored ownership fixes family-only overrides erasing unrelated
size, line height or weight. The caller does not copy the component recipe, and no
callback walks descendants to patch individual Text setters.

## Line height

The native declaration preserves three different policies:

| Declaration | Meaning |
| --- | --- |
| `TextLineHeight::Pixels(26.0)` | An exact logical-pixel length, including fractions. `26.0.into()` has this meaning. |
| `TextLineHeight::Multiple(1.375)` | A unitless factor inherited unchanged and resolved against the consuming Text's effective font size. |
| `TextLineHeight::Normal` | Native default-font ascent, descent and leading. |

CardTitle uses 1.375 in Nova and 1.5 in Vega, including the small variant. ItemTitle uses
1.375 and ItemDescription uses 1.5 in both profiles. Label uses 1.0; FieldLabel uses 1.375.
Card and CardDescription's text-sm defaults retain the 20/14 ratio. Previously these recipes computed pixels during configuration, so a later
font-size-only override kept the old height. This is a native declaration/root-cause
fix, not a component offset.

A live explicit child font-size binding also updates inherited unitless leading even
when ancestor declarations are unchanged. An explicit child pixel height or normal
setter shields the inherited policy. `inherit_text_style()` retires old bindings and
resumes inheritance without replacing content or selection.

Stable frames reuse ancestry and subscriptions and do not reshape unchanged text.
Color-only changes retain measurement. Invalid winning declarations or a relative
product that overflows/underflows to zero reject preparation until corrected.

`TextSpanStyle::line_height` accepts the same declaration. A missing span height inherits
its owner's uncomputed rule; a local font size then resolves the inherited multiplier.
A local pixel height remains fixed, and Normal uses the span's effective font attributes.
A raw policy change still invalidates rich formatting when the owner's computed pixels
happen to be equal. Invalid span products are rejected before changing authoritative
characters. Style-only updates preserve edited text, line endings and retained character
storage; selection callbacks publish after prepared inputs are consumed, preserving newer
reentrant source changes.

Fixed-pixel declarations elsewhere retain their existing semantics during the API
migration; this does not claim that every component recipe has been audited for relative
leading. Item's real mixed-font and link fixtures now author only the font size supplied
by the source scene; they no longer compute a matching pixel height themselves.

## Choosing the customization entry point

For Button colors, interaction colors and metrics, implement
[ButtonStyle](button-style.md) and use `Button::configure_with_style`. Paint and geometry
dependencies remain separate. Other parts expose configuration and ordinary native
layout/paint setters. Text declarations cover inherited native Text; an explicitly
styled leaf keeps its corresponding fields.

## Runnable example and evidence

```powershell
cargo run --release --features dx12 --example text_style
node reference/capture-text-style.mjs
node reference/capture-text-style.mjs --optical-none
```

Customize changes family, weight and color. Reset clears those fields; Theme changes
the palette. Size cycles 18px, 24px, an explicit 28px descendant, the small Card, an
18px small Card override and restoration. All operations retain the same native parts.

[Scene](../examples/text_style/scene.rs) ·
[Regressions](../tests/root_text_overrides.rs) ·
[Official browser reference](../reference/text-style.tsx) ·
[Comparison report](text-style-comparison.json)

Four Nova/Vega light/dark profiles cover 48 retained states, 288 part boxes and 96
text rows **per browser condition**. Default-source font declarations, line heights,
resolved color and full-width part/text geometry match, with zero box difference.
Sixty-six available shaped font-family sets and ten retained serif PostScript
records match. Native after_prepare can precede lazy shaping, so the retained
palette state must expose actual font IDs; other available records are checked too.

The original generic-family bug selected Agency FB for serif. Shared native font
initialization now preserves available mappings and independently repairs missing
aliases. Actual native and browser serif faces agree on Times New Roman.

Default optical-auto glyph widths remain different: this expanded matrix measures
up to 14px at 28px Inter. The unmodified source PNGs and measurements are retained.
A separately labelled, authored optical-none condition matches the current official
Cosmic Text axis support and has at most 2px of ink-width difference. The comparator
reports both results and explicitly records default-auto ink fidelity as false.
See [the upstream optical-size boundary](cosmic-text-optical-sizing.md).
The matched condition does not establish default font parity or glyph-raster equality.

The typography checkpoint at SDK `df44bdacc56f5562fdca6264df6d720bd4ed2968` passed
1,744 SDK tests and 1,155 component tests. The current SDK
`99dbb6b8776418bef8e82731a4f3b1bdb7f00515` adds the independent readable numeric value
channel; its release gate passes 1,751 tests with two existing ignores. The component
workspace now passes 1,158 tests in 104 suites with five existing ignores, including the
independent copied-source consumer. Documentation tests, formatting and strict all-target
release Clippy pass.

The typography checkpoint also re-ran Kbd's four real windows (104 boxes within 0.031250px,
eight non-square icon viewports matching painted bounds exactly) and Code Block's
24 scenes / 50 states (302 bounds within 0.007812px; 41 screenshot pairs). These retained
captures identify that checkpoint's exact inputs; a later SDK pin does not relabel them.
The current SDK is separately checked against 24 actual Code Block windows / 48 states,
292 bounds and 40 image pairs in [this report](code-block-native-current.json). Its two
clipboard-writing states were omitted to preserve the user's existing image/rich data;
the older complete Copy/expiry evidence remains associated with its original revision.
The complete registry, broader fallback, remaining component recipes and App migration
remain in progress.

![Native authored root text](screenshots/native-text-style-nova-light-styled.png)
