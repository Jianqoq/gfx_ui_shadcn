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

The source's Tooltip selector reads physical ancestors with `data-slot=tooltip-content`. A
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

The native Command sample now consumes one generated Lucide 0.474.0 SVG shared with
layout_parts. An incorrectly copied arc used -3 -3 instead of -3 3 and moved the upper
loop outside its intended geometry; the SVG meet/center transform was already uniform.
The new vector-asset regression compares the complete SVG exported by the unmodified
Lucide component, including its path, viewBox and stroke attributes, against hash-locked sources. The real
screenshot comparator also checks painted bounds in eight 20x10 viewports, rather
than relying only on matching layout boxes. Those ink bounds
now match exactly, including the 8x8 red glyph in the reported dark scene. This is an
asset root-cause fix, with no size, stroke-width or renderer compensation.

Regenerate the source oracle and shared native asset with:

```text
node reference/capture-lucide-icons.mjs
cargo test --release --locked --features dx12 --test icon_assets
```

The canonical source snapshots and ISC license are retained with the fixture. Future
examples should include assets/lucide/command.svg rather than retyping path data.

Kbd is verified for the supported Nova/Vega profiles. Full registry status is recorded in [parity](parity.md).

## Shortcut in a native Tooltip

The actual Popup in the Tooltip portal publishes `data-slot=tooltip-content`. A mounted descendant
with the effective `data-slot=kbd` reduces the popup's physical right padding from 12px to 6px,
including when the key is nested in KbdGroup. Removing that attribute restores the padding
while keeping the key's translucent Tooltip background and inverse text. Those colors depend
on the popup ancestor, and the padding depends on the descendant marker.

The earlier test used a rectangle with a manually supplied marker. The native popup itself
never published it and always applied 12px padding. The new regression failed with 12px in the
marked state before the fix. The implementation resolves the live selectors using the shared
structural index, including keys added during deferred construction. Stable frames reuse the
cached facts. Both selectors stop at portal boundaries.

Run the real Windows desktop comparison using a replica of the official Save shortcut composition.
The app under test toggles the live marker on the same key without remounting its popup.

```text
node reference/capture-kbd-tooltip.mjs
cargo build --release --locked --features dx12 --example kbd_tooltip
SHADCN_CAPTURE=1 SHADCN_STYLE=nova SHADCN_MODE=light <target>/release/examples/kbd_tooltip
python tools/compare_kbd_tooltip.py
```

Run the native capture for Nova/Vega and light/dark. The comparator checks each state's measured
popup and key geometry, samples both backgrounds, and verifies the captured source hashes.
Across four Windows DX12 windows, the 48 popup-local boxes differed from Chromium by at most
0.013672 logical pixels. The 24 flat paint samples differed by at most one RGB channel step.
The comparison covers the Tooltip and its contents. The trigger and toggle are test controls.

## Shortcut in an Input Group addon

Both Kbd and KbdGroup publish the source `kbd` element tag. InputGroupAddon uses that tag on
immediate source children for its corner and margin rules. Replacing or removing `data-slot`
therefore keeps the shortcut's appearance. Native-only assembly hosts are transparent to this
selector. Authored wrappers and portal boundaries keep their source meaning.

A directly placed Kbd or KbdGroup uses the addon's live theme radius minus 5px, clamped to zero.
Keys inside a directly placed KbdGroup keep their own corner recipe. A native surface radius explicitly
authored by the caller takes precedence over these defaults.

Inline addons move the matching physical margin inward by 2.4px for a direct keyboard hint,
including a KbdGroup. When the addon also contains a direct button, the installed Nova/Vega recipe
gives the keyboard hint's margin precedence. The old port read the `kbd` slot for margins,
missed the `kbd-group` root, prioritized buttons, and had no contextual corner rule. The
failed-first regression observed the default 6px key radius where Chromium used 5px.
Queued child construction can change these selectors after the addon prepares its layout. The
addon reconciles those facts before presentation so the first accepted layout uses the new margin.

Run `node reference/capture-kbd-input-group.mjs` and build the Release DX12 example
`kbd_input_group`. Run the example with `SHADCN_PROFILE` set to 0, 1, 2 and 3. It verifies the
pinned browser inputs and replays direct, wrapped, grouped, slot-only and mixed-button cases.
The native tests also verify live theme updates, corner precedence, and source boundaries.
The four desktop profiles matched Chromium in 136 measured part boxes within 0.016205 logical
pixels. Clicking a keyboard hint focused the corresponding input, and changing the radius or
source attributes preserved each rendered part's identity.
