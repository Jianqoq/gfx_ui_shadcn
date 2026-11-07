# Native keyboard hints

Kbd's actual root is DynChildren. Optional convenience icon/label parts and all caller-authored
static/runtime children belong to that same root. There is no content wrapper or visibility prop.
Use `key.root.handle()` to add runtime children. Styling the root or its surface after configure
preserves those declarations across theme rebinding, and does not remount content.

```rust
key.configure(&theme, KbdProps { label: "K", icon: Some(COMMAND) })?;
key.root.height(px(24.)).gap(px(6.));
key.root.surface_mut().border_radius(BorderRadius::all(4.));
key.root.handle().push_with::<Text, _>(|text, _| {
    text.text("Alt".to_owned());
    Ok(())
})?;
```

Text descendants inherit the pinned 12px/16px Inter Medium declaration. Explicit native Text
properties keep priority. All nested SVGs receive a 12px fallback per automatic dimension and
inherit currentColor. Explicit SVG dimensions/colors retain their bindings. The SDK caches SVG
ancestry resolution; stable paint does not traverse the subtree or rewrite its layout.

The source's Tooltip selector reads any real ancestor with `data-slot=tooltip-content`. A
DataAttributes host can publish, change or withdraw that marker while Kbd remains mounted. The
root's own slot does not match an ancestor selector. Normal/Tooltip colors follow live theme tokens.
There is no separate Tooltip-context enum to keep synchronized with the actual hierarchy.

Kbd publishes `data-slot=kbd`; KbdGroup publishes `data-slot=kbd-group`. Authored DataAttributes
aliases may override, suppress or restore these defaults on the same root.

Kbd's pointer-events:none is independent of enabled/focus/activation state. Ordinary descendants
do not accept pointer hits. A child may explicitly set PointerEvents::Auto to restore pointer
targeting. An otherwise enabled native Button still supports Tab and keyboard activation inside
a pointer-inert hint. Kbd itself supplies no activation behavior, role or keyboard handler.

KbdGroup retains the pinned preflight's UI mono fallback stack for raw text; nested Kbd supplies
its own Inter declaration. The shared theme selector resolves available SFMono-Regular, Menlo,
Monaco, Consolas, Liberation Mono and Courier New in source order, then uses the real generic
monospace fallback. Collapsing that list to an unrelated generic face produced a 1.376953px
width error in the two raw plus signs on the Windows reference machine. Source-order font
selection fixes the cause without altering size, tracking, gap or glyph coverage. Code Block
uses the same selector rather than a separate Windows-only font constant. Both components observe native ancestor layout direction without offsets.
The regression reverses real child positions under an outer RTL provider, and preserves an
explicit Inter declaration on an individual group child.

The old fixed template styled only its internal label, lacked native slot and pointer declarations,
and required callers to synchronize Tooltip context manually. Moving declarations onto the actual
root fixes these root causes; it does not add per-child styling mutations or layout offsets.

## Acceptance

Run the release semantic tests and actual windows:

```text
cargo test --release --locked --features dx12 --lib kbd::tests
cargo test --release --locked --features dx12 --test layout_parts
cargo build --release --locked --features dx12 --example kbd_composition
node reference/capture-kbd-composition.mjs
SHADCN_CAPTURE=1 SHADCN_STYLE=nova SHADCN_MODE=light <target>/release/examples/kbd_composition
python tools/compare_kbd_composition.py
```

Repeat the native capture for Nova/Vega and light/dark. The source browser harness uses the pinned
official Kbd, KbdGroup and Button implementations. Both environments click the pointer-inert and
explicit-auto controls, then use Shift+Tab/Space to activate the inert control through the keyboard.
The differential tool checks actual composed boxes and flat background pixels, not a drawing mockup.

Manual review of the light/dark native and Chromium captures found the source composition and
paint aligned. Across Nova/Vega, 104 real boxes differ by at most 0.031250px, and 24 flat background
samples differ by at most one RGB channel step. The acceptance includes raw + separators inside the group, and both scenes explicitly author
the same 14px/20px body context. A Windows regression checks actual shaped Consolas font IDs
for raw group text while nested Kbd keeps Inter; separate tests cover source-order selection
and unavailable named families. The independent source-install test copies Kbd
and its private skin into a consumer workspace, compiles it against the pinned Git renderer, and
executes dynamic-child composition there. Font edge rasterization remains renderer-specific.

![Native Kbd composition](screenshots/native-kbd-composition-nova-light-tooltip.png)

![Pinned browser Kbd composition](screenshots/browser-kbd-composition-nova-light-tooltip.png)

Kbd is verified for the supported Nova/Vega profiles. Full registry status is recorded in [parity](parity.md).
