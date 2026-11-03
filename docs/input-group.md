# Input Group port

All six fixed official Base parts now have native implementations: `InputGroup`, `InputGroupAddon`,
`InputGroupButton`, `InputGroupText`, `InputGroupInput` and `InputGroupTextarea`. The component remains
in_progress, has no source-install module and is not verified. The composition acceptance gate
records remaining visual ordering/layout differences; six exported parts do not establish parity.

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

The grouped input wrappers use the existing Input/Textarea editor, history, IME, selection and
form adapter. They alias the same native element; the source wrapper skin removes its own border,
radius, fill and ring. Grouped textarea retains multiline/content sizing while disabling its
resize affordance. Root state aggregates registered descendant Input/Textarea/Button state: Nova has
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

## Composition architecture and remaining acceptance

`input_group_context` is shared structural support. It has no dependency on public Input Group
wrappers. The first implementation put that support under `input_group::context`; an actual CLI
regression then found that installing bare Input also installed Textarea through the composition
module. Splitting the support module fixes the dependency direction. The existing failed-first
source-install test now additionally rejects unintended Input Group installation for either bare
input wrapper. This is an isolation root-cause fix, not a relaxed installer check.

Family preparation recomputes on committed hierarchy, registered state or data-attribute changes;
geometry-only frames reuse facts. Invalid paint requires a present data-slot, including an empty
one. Focus paint requires the exact grouped-control slot. Disabled state aggregates through nested
groups, while direct addon alignment and direct input padding selectors remain immediate-child
rules. Authored data-disabled on a group is separate from a disabled descendant.

Addon clicking queries the live immediate parent's first single-line input. Its query reader has
weak leases and validates window ownership; it does not retain a widget or a last-layout target.
The query keeps depth-first authored order and does not filter disabled inputs. Accepted native
focus requests retain the editor's normal availability checks. A caller click handler replaces
this default, and the addon does not acquire a keyboard Tab stop.

`examples/input_groups.rs` creates actual native windows for the official composition cases.
`tools/check_input_groups.py` checks actual focus/activation, values, availability, bounds and
root paint samples. It reports differences instead of adjusting the source order or expected
geometry. Reports remain separate from recording completion and full component verification.

The original prefix capture exposed a missing placement-order capability: source CSS order-first
puts an addon before an input even when it follows that input in the authored tree. The addon now
binds its alignment to the core layout_order rank (i32 minimum/maximum for first/last), while
logical children, actual editor identity and Tab order remain authored. The core projects only
Taffy's placement sequence; it does not reparent Widgets, translate already-computed rectangles or
maintain a Taffy fork. Live alignment and binding replacement are checked by actual native layout.
The original four-scene / 16-state prefix gate now has zero differences.

Grouped single-line block sizing, CSS order-modified painting/hit stacking, general descendant
opacity overflow, broader custom-control participation, SVG inheritance, transitions, nested
combobox border inheritance and provider/full-raster acceptance remain explicit review axes.
The source-install and full-parity gates stay closed while these requirements are outstanding.


## Actual installed selector priority

`capture-input-group-focus.mjs` records eight official-source combobox-ancestor scenes / 28
resting, input-focus, button-focus and outside-focus states. The installed :has(slotted-invalid)
and :has(grouped-control:focus-visible) selectors have higher specificity than the ancestor's
focus-within rule. Their error/input focus rings therefore remain visible inside this ancestor.
Only the lower-priority default border inherits the parent's border while another child owns
focus. In the default theme this is visibly different in dark mode: the parent border is white
at 10% alpha while input border is white at 15% alpha.

An initial native unconditional ancestor suppression failed a focused regression. Native state
now distinguishes an exact grouped input's focus from any descendant's actual focus, including
pointer-focused buttons, and preserves the installed selector priority. The source-backed palette
regression validates all 28 states. Canvas source bytes are unpremultiplied; comparisons use
premultiplied color plus alpha so a one-bit coverage rounding at 10% alpha is not mistaken for a
ten-level RGB color error. This does not establish full native provider/raster acceptance.
Explicit caller-supplied parent border inheritance remains a separate composition review axis.


## Current complete composition run

The current real-window run covers all 96 official scenes / 396 states. It records 116 strict
differences: 88 geometry fields, 12 focus outcomes and 16 paint samples. Activation counts,
input values, read-only/disabled/invalid state have no recorded differences in this scope.
This is a failing composition gate, not full component acceptance.

The same unchanged browser oracle recorded 672 differences before the root-alias hit/opacity-ring
fixes (520 geometry / 36 focus / 116 paint), and 556 after those fixes (520 / 12 / 24). Native
placement ordering then removed another 432 geometry and eight dependent paint differences,
including the original prefix failure. No source expectations or component coordinates were
adjusted. The independent 48-scene / 240-state Button/Text parts matrix was also recaptured and
still has zero differences in its behavior, geometry and paint-sample gate; it does not establish
full component parity.

The remaining measured geometry is confined to single-line block-start/block-end/blocks cases:
Nova native controls are 32px tall where the source reports 36px, affecting group height, following
addon positions and below-boundary focus-ring samples. The installed height and replaced-control
intrinsic contracts still need review; do not assume this is a Taffy bug or add fixture-specific
minimums. The remaining twelve focus differences are browser chrome traversal versus native
window Tab wrapping when no earlier control is eligible. That window-level distinction must not
be disguised with component-specific key handlers. The verifier retains all these differences.

The contact sheet preserves actual source/native pixels at original scale and deliberately shows
remaining gaps. `InputGroup` stays in_progress and unavailable to the source installer.

![Current actual native and official composition gaps](screenshots/input-group-composition-comparison.png)


Addon reconfiguration clears only that part's root handlers. Calling DynChildren::drop_events
would also remove the caller's retained runtime button callbacks; a failed-first handler-ownership
regression exposed this. Semantic invokable metadata alone did not detect the loss, so the
regression checks real registered pointer callbacks and stable native/child identity as well.
The fix changes the ownership boundary rather than rebuilding the caller's children.

Named group-data selectors match any matching ancestor, including through a nearer named group
whose data-disabled is false. The source capture additionally verifies .5 addon opacity in eight
such nested scenes. The initial nearest-group shortcut failed a focused native regression and is
replaced by ancestor aggregation; the condition applies once, not once per matching ancestor.

The protruding-addon click discrepancy was a core generated hit-test delegation bug: a root alias
queried its wrapped widget only after a root-rectangle hit, while the direct DynChildren already
supported overflow-visible private descendants. The general macro now delegates outside the root
box with the inherited clip, leaving the wrapped widget to enforce its own private child boundary.
Four regressions, including the failed-first overflow case, cover multiple aliases and mixed
authored/runtime descendants,
declared/inherited clips, an explicit ancestor clip and hidden/disabled roots. No component-local
hit targets, layout padding or focus shortcuts are added.

Nova's disabled outer error ring was also painted correctly before being cut off by its own core
opacity mask. The native surface now unions its live ring and shadow outsets, including antialias
fringes, rather than masking an outside ring with the root-only rounded rectangle. Focused
regressions cover live width, zero/cleared rings and simultaneous shadow/ring removal. This fixes
that surface's own ring; arbitrary descendant overflow and backdrop sampling retain their separate
review axes. Both core fixes are pinned through the ordinary Git dependency and version lock.


## Reproducible byte-pinned inputs

All browser oracle reference inputs and fixture specifications are stored with Git text conversion
disabled, like upstream/assets. Captures hash actual file bytes. A post-push audit found five
measured inputs whose working CRLF bytes matched their oracles but whose Git blobs had silently
been normalized to LF; a fresh checkout would fail despite a green local run. Preserving those
measured bytes at the repository boundary fixes the root cause. Oracle digests are not rewritten,
and no capture input bytes or rendered behavior change as part of this correction.

A failed-first reference regression checks every source-map digest, requires byte-pinned attributes,
and compares Git's filtered/raw object identities. This keeps future captures portable between
Windows and other checkouts without making the hash verifier normalize or ignore differences.
