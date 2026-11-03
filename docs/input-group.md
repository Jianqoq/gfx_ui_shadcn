# Input Group port

The fixed official Base export surface contains six parts. Native `InputGroupButton` and
`InputGroupText` are implemented. `InputGroup`, `InputGroupAddon`, `InputGroupInput` and
`InputGroupTextarea` are still required. The component remains in_progress, has no source-install
module and is not verified. This milestone does not replace the full six-part contract.

## Installed defaults versus documentation-site styling

Reference generation must use the fixed official `BASE_STYLE.css` object in
`upstream/build/base-registry.ts`, whose Git blob matches
`75ee621ec45a17ade5073580928a11042c854f4d` at the manifest's upstream commit.
[Official registry source](https://github.com/shadcn-ui/ui/blob/24a16429815cc4d691f38b49d0f4ffc11a9daef4/apps/v4/registry/bases/base/registry.ts). Its base rules supply
standard border/outline tokens and body background/foreground. The documentation website's
`app/globals.css` also contains mobile active opacity, sticky-header offsets, page-wrapper rules
and language selectors. Those site rules are not component installation defaults.

Copying the website's entire base layer made a 400px-wide browser button fade to opacity .6 while
Space was held, even though neither Button nor InputGroupButton declares that behavior. A real
48-scene native comparison exposed 120 pressed-state sample differences. A failed-first generated
CSS regression now asserts the actual CLI base object, and `registry-base.mjs` reads that object
with the TypeScript AST instead of executing the registry or deleting individual failing rules.
The renderer component is not changed to imitate a website-only effect.

The Inter asset, root font/line sizing, font-synthesis policy and shaping setting remain explicit
shared fixture environment. Older captures made with the copied site base must not establish
installed-component paint fidelity without recapturing under this generator. Existing components
remain unverified; previous narrow semantic evidence does not become full visual acceptance.

## Current native parts

`InputGroupButton` delegates activation, focus, disabled/invalid state, icon parsing and controlled
recipe changes to this new library's Button, then applies the source wrapper's declarations.
It always starts from Button's default size: `sm` is 32px in Nova and 36px in Vega, not the separate
Button small-size recipe. Xs is 24px with 14px text and 14px immediate icons; icon-xs is a 24px square
with Button's default 16px icon, and icon-sm is a 32px square. Xs corners use radius minus 3px in
Nova and minus 5px in Vega. The actual surface and focus ring share that radius. The wrapper
removes the Button shadow in all recipes and retains the source's gap/padding overrides.

Its own data provider adds only data-size. It keeps Button's data-slot=button; the upstream wrapper
does not declare input-group-button. The initial implementation incorrectly invented that slot;
a failed-first native test uses the real browser projection and verifies caller attribute overrides
replace only the keys they supply. Bad SVG/name or foreign-window configuration fails before
retiring existing part state. Theme/style changes keep the same native element identity.

`InputGroupText` has one real flex root, 8px gaps, 14px type, a 20px line box and muted foreground.
Its weight inherits from the caller; it does not add a data-slot. Arbitrary authored static and
runtime children remain owned by the caller. Explicit descendant size/weight declarations retain
their normal priority. General automatic descendant SVG sizing remains a composition acceptance
axis, independent of the sample's authored 16px SVG.

## Evidence and next required work

- `input-group-cases.json` and `capture-input-groups.mjs`: 96 untouched official-source composition
  scenes / 396 states. Cases cover four addon alignments, input/textarea/plain input, multiple
  controls, read-only/disabled/invalid controls, disabled/nested buttons and caller click overrides.
- `input-group-parts-browser.json`: 48 independent official Button/Text scenes / 240 initial,
  hover, keyboard-focus and Space down/up states across three recipes, four sizes and two themes.
  Source/host/capture/generator/registry hashes guard both oracle files.
- `tests/input_group_button.rs`: real intrinsic dimensions, inherited typography, atomic asset
  failure, reconfiguration/identity and foreign-window rejection. `input_group/tests.rs` covers
  native data-slot composition against actual browser metadata.
- `examples/input_group_parts.rs` and `check_input_group_parts.py`: actual native windows, focus,
  activation counts, pressed translation, dimensions, fill/ring/shadow pixels and separately recorded
  text/vector raster deltas. This is Button/Text evidence, not a complete Input Group rendering.

Next implement the remaining four native parts with the existing shared editor, not a second
buffer/history/IME implementation. Root state must aggregate actual descendant state: Nova has
its own disabled background and group opacity; Vega does not use that Nova-only rule. Group focus
rings respond to input-group-control focus-visible, and any slotted invalid descendant supplies
invalid paint. A disabled button can affect group paint without disabling an enabled input.

Addon default clicking queries the first single-line input under its immediate parent, including
plain Input. It does not focus textarea, skip a disabled first input to find another one, or redirect
a nested button's focus. A caller onClick replaces that default handler. Disabled/read-only focus
must follow the editor's existing native availability policy. Queries must reflect live structure,
not a stale layout result or a permanently cached configured target.

Direct block addons select column layout and automatic height; textarea is content-sized and
has no resize affordance in its grouped wrapper. Plain Input retains its ordinary decoration.
Visual addon order and original keyboard/semantic order are separate requirements. Do not reorder
an authored tree or install special Tab handlers to conceal missing general visual-order support.
Use official Taffy only; no fork, component-specific size probes or fixed fixture corrections.
Full group styling, reparenting/dynamic changes, live selectors, all API parts, form integration,
focus routing and retained/native visual acceptance remain required before installation/verification.

## Reproduce this milestone

Run the reference tests before capture so generated components and CSS match the recorded source:

```shell
npm --prefix reference test
node reference/capture-input-groups.mjs
node reference/capture-input-group-parts.mjs
cargo test --release --locked --workspace --features dx12 -- --test-threads=1
cargo clippy --release --locked --workspace --features dx12 --all-targets -- -D warnings
cargo build --release --locked --features dx12 --example input_group_parts
# SHADCN_CAPTURE=1; SHADCN_STYLE=nova|vega; SHADCN_MODE=light|dark;
# SHADCN_GROUP_SIZE=xs|sm|icon-xs|icon-sm; SHADCN_GROUP_VARIANT=ghost|default|outline.
# Capture every combination with the compiled example, then:
python tools/check_input_group_parts.py
```

The current run matches 48 native part scenes / 240 states with zero recorded behavior,
geometry or paint-sample differences. Glyph/vector raster differences are recorded separately
and do not establish full raster parity or full component completion.

![Actual native and browser parts at original pixel scale](screenshots/input-group-parts-comparison.png)
