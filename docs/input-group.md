# Input Group port

All six pinned Base parts passed Windows desktop acceptance. The source installer supports
`cargo gfx-ui-shadcn add input-group`, including its shared editor and form dependencies.
[Windows desktop evidence and differences](#windows-desktop-acceptance)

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
shared fixture environment. Older captures made with the copied site base retain their
historical scope. Current paint comparisons use the installed registry generator.

## Native form actions

InputGroupButton forwards its form properties to the same Button form default action used by
standalone buttons. The source wrapper accepts button, submit and reset types, but the original
native wrapper discarded the form configuration when it built ButtonProps. Use the form field
on InputGroupButtonProps for ButtonFormProps including type, form owner, submitter name/value and
validation overrides. The default remains an ordinary button.

The input_group_form example drives the real grouped editor and buttons. It checks validation
focus, implicit Enter submission, explicit activation with the submitter entry, reset of the editor
and an ordinary button that leaves the form alone.

### Typed editors and writing direction

`InputGroupInput::configure_typed` forwards the input kind to the shared editor.
`configure_search` forwards the existing Search Input event handler. The group surface owns
the border and focus ring, while the editor owns the query, clear action, undo and form value.

Use `LayoutDirectionProvider` to declare the group's writing direction. The missing direction
binding had left the container, addon and inline text at the renderer's LTR default. They now
resolve direction from the live tree. Their flex order follows the inline axis, so an RTL change
moves the prefix and suffix while keyboard focus stays on the same control. The captured Nova
and Vega recipes use the official physical padding and margins.
The direction matrix exercises those declarations at both inline edges, including the end
addon's negative button margin.

```text
node reference/capture-input-group-direction.mjs
cargo test --release --locked --features dx12 --test input_group_direction
cargo run --release --locked --features dx12 --example input_group_direction
```

Set `SHADCN_INPUT_GROUP_DIRECTION_PROFILE` to `0` through `3` for the four Nova/Vega and
light/dark combinations. Four Windows DX12 windows matched 12 direction phases and 96 layout
readings within 0.06 logical pixels. They also matched the Chromium focus behavior during
direction changes, Tab and addon clicks, and retained the search field's focus after Escape.
Screenshots are written to `artifacts/input-group-direction`. [Chromium reference measurements](../tests/fixtures/input-group-direction-browser.json)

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

The remaining differences are recorded with the Windows desktop acceptance below.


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


## Windows desktop acceptance

The 96 Nova/Vega light and dark windows produced 396 composition records. Bounds, values,
availability, activation counts and sampled paint match within the recorded tolerances.
The 12 Shift+Tab differences occur in scenes with no eligible input before the outside button.
Chromium leaves the document and the native focus chain wraps to that button. The strict
comparison retains all 12 differences. The Windows desktop comparison accepts these exact
focus outcomes and reports any other difference as a failure.

The 48 Button/Text scenes match all 240 behavior, geometry and paint-sample readings. Separate
native tests verify the 520px and 920px column widths, eight ButtonGroup theme/orientation
combinations, and grouped button validation, submission and reset. Run the comparisons with:

```powershell
python tools/check_input_groups.py --windows-desktop
python tools/check_input_group_parts.py
```

[Native acceptance report](input-group-native.json)

The same unchanged browser oracle recorded 672 differences before the root-alias hit/opacity-ring
fixes (520 geometry / 36 focus / 116 paint), and 556 after those fixes (520 / 12 / 24). Native
placement ordering then reduced that to 116 (88 geometry / 12 focus / 16 paint), including the
original prefix failure. Correct percentage basis and single-line font-content metrics remove
all remaining geometry and paint differences at the captured 760px viewport. No source
expectations or component coordinates were adjusted. The independent 48-scene / 240-state Button/Text parts matrix was also recaptured and
still has zero differences in its behavior, geometry and paint-sample gate; it does not establish
full component parity.

The original prefix, block-start, block-end and both-block scenes each now have zero differences
in their four-scene / 16-state focused gates. The remaining twelve focus differences are browser
chrome traversal versus native window Tab wrapping when no earlier control is eligible. That
window-level distinction must not be disguised with component-specific key handlers. The verifier
retains every such difference. Separate Inputs, Fields and Button Group native interaction
sequences were also rerun; successful recording is not a claim of full component raster parity.

The contact sheet preserves native and browser pixels at their original scale.

![Native and official composition](screenshots/input-group-composition-comparison.png)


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

## Single-line intrinsic metrics and the browser flex shorthand

Two independent root causes affected block layouts. The core flex helper claimed a percentage
basis but stored a zero length, and editable controls/Field Content repeated that hand-written
expansion. An actual unmodified official Input Group browser fixture measured a 36px Nova control;
changing only flex-basis from 0% to 0px reproduced the former 32px native control, and restoring 0%
restored 36px. The core helper and component use sites now preserve browser percentage semantics,
retire every replaced shorthand source, and share one expansion. No special grouped-control height
is introduced. Failed-first core/Field/Input Group regressions guard these actual properties.

After that correction, using the paragraph's 24px line box as the single-line input content box
made the native control 40px instead of 36px. Default single-line input content uses resolved
normal font extents (Inter 20px at 16px type, 17px at 14px type), while a textarea retains its
explicit paragraph metrics. Both actual text and placeholder use Text::line_height_normal.
Font metrics come from the primitive's existing font resolution, not font-size ratios. Caret/IME
fallbacks read TextEditHandle::line_height from the same prepared buffer; the duplicate CSS line
state is removed. Explicit text line-height overrides still use the primitive's normal precedence.
Semantic editor tests load the same declared Inter resource as real windows rather than relying
on missing/host-dependent font metadata. The sizing regression checks empty/nonempty content,
alignment changes, retained identity, both default styles and the supported responsive cases.

## Known upstream indefinite-percentage difference

At the 900px Vega breakpoint a 17px normal font box plus 16px padding should size a column input
to 33px even though its preferred height is 36px. Taffy 0.15 keeps 36px. This is independently
reproduced without gfx_ui or the component library: an auto-height column containing a flex:1,
height:36px item with a fixed 17px payload and 16px padding measures 33px in Chrome and 36px in
raw Taffy. A plain-div browser model gives the same result with or without the native-style inner
wrapper, separating this from font, control or wrapper compensation.

The raw-Taffy and actual wide-Vega regressions retain the strict 33px browser expectation and are
explicitly ignored pending an upstream correction. They can be rechecked with:

```powershell
cargo test --release --features dx12 --test input_group_sizing -- --ignored
```

They currently fail as documented. The component uses official Taffy 0.15.1. The regression
retains the browser expectation and records this as a known upstream sizing difference.

## ButtonGroup composition and sequential keyboard focus

InputGroup supplies the actual direct slot surface to ButtonGroup. Membership joins that
surface's corners and leading border as the group orientation and committed child order
change. The existing editor owns focus and the addon forwards pointer focus to that editor.
The editor's focus-visible state supplies the InputGroup ring. The direct-slot foreground
rule only raises a member when that member itself receives visible keyboard focus.

The browser fixture compares five group positions across Nova and Vega, both color modes,
both orientations, and viewport widths of 320px, 520px and 920px. The release comparison
reads the actual slot border, editor bounds and addon bounds. The native example resizes the
same window across the text breakpoint and back, then edits the value in place.

Chromium selects the existing single-line value on both forward and reverse Tab. The earlier
native focus handler discarded the immutable focus origin,
so Tab entry preserved a collapsed caret. The editor now selects the value only on real
keyboard traversal into a single-line control. Programmatic and pointer focus preserve the
caret, multiline controls keep their existing selection, and OTP retains its own selection
policy. The real-window test covers both Tab directions, replacing the selected value, and
adding text after pointer focus through an addon.

## Single-line natural width

The original native automatic-width editor sized itself from the retained text subtree.
For the same value, its width was 54.58px where the browser measured 240px. A text entry
widget has a default size of 20 columns, so the editor now contributes its own intrinsic
content width. The font's lowercase x advance and full horizontal extent reproduce the
measurement used by Chrome on Windows for the bundled Inter face. Both metrics are read once
from OpenType and converted at the responsive font size.

The existing editor viewport uses an inline-size-contained grid. Its first track supplies
the preferred content width and its second track fills free space. The editable content spans
the complete viewport. The outer layout continues to supply padding, borders and the used
width. Projections and multiline controls follow their original measure policy.

An unbounded editor with an inline-end addon measures 240px at a 520px viewport and 215px
at 920px. Adding text beyond the visible width preserves the preferred width and uses the
editor's horizontal scrolling. The [HTML rendering rules](https://html.spec.whatwg.org/multipage/rendering.html#the-input-element-as-a-text-entry-widget)
specify the widget's independent intrinsic width.

### Explicit column count

The official Input forwards the HTML size attribute to the text control. Native Input and
InputGroupInput expose the same positive preferred count through their `columns()` state.
The default is `DEFAULT_INPUT_COLUMNS` (20). Publishing a different count updates layout on
the existing editor, with the allocation of space still governed by its parent.

```rust
use gfx_ui_shadcn::input::DEFAULT_INPUT_COLUMNS;
use std::num::NonZeroU32;

let columns = input.columns();
columns.set(NonZeroU32::new(10).unwrap());
columns.set(DEFAULT_INPUT_COLUMNS);
```

The browser pairs check 1, 10, 20 and 30 columns. At the 520px window width, the standalone
input measures 75px, 156px, 246px and 336px. The grouped editor measures 69px, 150px, 240px
and 330px, using its own padding and addon. An authored 128px width keeps its fixed measure.
The native scenario changes the count while the grouped editor is focused and replaces its
existing selection with text longer than the preferred count.

- [Browser compact Nova input](screenshots/browser-input-columns-nova-light-520.png)
  and [native compact Nova input](screenshots/native-input-columns-nova-light-520.png).
- [Browser wide Vega input](screenshots/browser-input-columns-vega-dark-920.png)
  and [native wide Vega input](screenshots/native-input-columns-vega-dark-920.png).

### Known upstream fit-content case

At a 320px window width, a horizontal automatic-width ButtonGroup with two buttons and a
single input group has 280px of space. Chrome shrinks the group to fit. Taffy 0.15.1 uses
the maximum-content width in this configuration. An equivalent three-child flex row with
an empty grid supplying the preferred contribution gives 280px in the browser and 382px
in raw Taffy. The source oracle keeps this case and the focused raw-Taffy regression keeps
the strict 280px assertion. The normal native comparison excludes this one configuration
pending an upstream fix.

- [Browser Nova keyboard focus](screenshots/browser-button-group-input-group-nova-light-horizontal-focus.png)
  and [native Nova keyboard focus](screenshots/native-button-group-input-group-nova-light-horizontal-focus.png).
- [Browser Vega vertical](screenshots/browser-button-group-input-group-vega-dark-vertical.png)
  and [native Vega vertical](screenshots/native-button-group-input-group-vega-dark-vertical.png).

The [Kbd composition acceptance](kbd.md#shortcut-in-an-input-group-addon) covers source tag matching,
theme-derived corners, placement with adjacent buttons, and focusing the editor from a shortcut.

## Remaining differences

Native text selection uses the Windows palette and glyph rasterization differs from Chromium.
The documented Vega block sizing and narrow fit-content cases retain the official Taffy results.
Overlapping authored add-ons, arbitrary descendant opacity overflow, SVG inheritance, more
complex provider and combobox composition, transitions, extra display scales and other platforms
remain outside the measured scope.
