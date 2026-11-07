# Authored native text styles

Use a sparse native `TextStyle` on the actual component part whose text you want
to change. Supply a value, a `State<TextStyle>`, or an owned derived source.
The component retains its ordinary children, semantic identity and local state.

```rust
use gfx_ui_shadcn::gfx_ui::{
    Brush, Color,
    build::Widget,
    text::{Family, TextStyle, TextWeight},
    var::State,
};

// In native setup, with title and ctx in scope:
let authored = State::new(TextStyle {
    family: Some(Family::Serif),
    weight: Some(TextWeight::BOLD),
    color: Some(Brush::Solid(Color::rgb(20, 60, 180))),
    ..Default::default()
});
ctx.provide_text_style(title.id(), &authored)?;

// Update the existing part; its default font size and line height remain intact.
authored.update(|style| style.weight = Some(TextWeight::MEDIUM));

// Remove the authored fields and resume the current component defaults.
authored.set(TextStyle::default());
```

Registering before or after component configuration has the same priority.
Reconfiguring the component replaces only its recipe producer. It does not
replace the application's source, including its later live updates.

## Resolution and ownership

At each native owner, authored Some fields overlay the default Some fields.
Missing fields continue through that owner's defaults, then native ancestors.
A local component declaration takes priority over a parent's inherited field.
An explicit setter on an individual Text leaf has highest per-field priority.
Replacing an authored source replaces that entire authored declaration; it
does not merge two application sources. Set an individual field to None to
resume its current default or inherited value.

The underlying `BuildContext::provide_default_text_style` is the component and
theme recipe entry point. Production recipes consistently use that layer,
while application calls to `provide_text_style` use the authored layer.
The two sources share one native registry, cached ancestor collection and
owner cleanup. Color-only updates retain existing measurement. Removing an
owner releases both sources and their owned producers.

The root cause fixed here was storing the component recipe and authored
declaration in one slot. A family-only CardTitle override replaced its 16px
recipe with the surrounding Card's 14px declaration; a standalone Label
instead fell back to the window's 16px default. Separate ownership with
per-field resolution fixes that cause without copying recipes into callers
or walking descendants to patch their Text setters.

## Choosing the customization entry point

For Button colors, state-dependent interaction colors and metrics, pass a
Rust type implementing [ButtonStyle](button-style.md) to
`Button::configure_with_style`. Its paint and geometry dependencies remain
separate. Other component parts expose their own configuration and native
layout/paint setters. This text declaration API covers inherited native Text;
an explicitly styled leaf keeps its own corresponding fields.

`TextStyle::line_height` currently represents an absolute logical-pixel value.
When authoring a different font size and line height together, supply both
values. CSS unitless/normal line-height authoring remains a separate native
text capability; this change does not claim that parity.

## Runnable example and evidence

```powershell
cargo run --release --features dx12 --example text_style
```

**Customize** changes only family, weight and color on CardTitle and Label.
**Reset** clears those fields. **Theme** changes the live palette while
retaining the authored ink. Neither action rebuilds either part.

[Native example](../examples/text_style.rs) ·
[Scene setup](../examples/text_style/scene.rs) ·
[Regression tests](../tests/root_text_overrides.rs) ·
[Official browser reference](../reference/text-style.tsx) ·
[Comparison report](text-style-comparison.json)

The four Nova/Vega light/dark profiles cover 24 retained source/native states,
144 part boxes and 48 actual text-attribute rows. The comparator checks family,
weight, size, line height, resolved color, text/part geometry and screenshot
foreground presence. The comparison additionally checks screenshot ink widths in all 48 text rows.
The original 21px serif title-width error came from SDK initialization pointing
both serif and sans-serif at the first proportional face, Agency FB on the test
machine. It now preserves resolvable mappings and independently repairs missing
families from the official font database defaults. Native glyph font IDs and
Chromium's actual platform-font records agree on Times New Roman in the retained
serif state. Headless and actual windows now use the same initialization policy.

Native after_prepare can precede lazy shaping, so actual font IDs are asserted
in the retained palette state, where the glyph buffer is already shaped. Other
available shaped records are checked as well. Sixteen actual font-family sets
match; the eight retained serif PostScript face records also match.
The 144 part boxes still match exactly and all screenshot ink-width differences
are at most two pixels. Variable-font optical axes, broader script/platform
fallback and glyph-raster equality remain separate gates.

The release workspace gate passed 1,150 tests with five existing ignored cases,
including the independent copied-source consumer. The native SDK gate passed
1,728 tests with two existing ignored cases. Documentation tests, formatting
and strict all-target Clippy passed in both affected repositories.

![Native authored root text](screenshots/native-text-style-nova-light-styled.png)
