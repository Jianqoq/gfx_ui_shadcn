# Combobox native checkpoint

The full pinned component has 16 public exports. This checkpoint implements ten native
parts: Combobox, Input, Content, List, Item, Group, Label, Empty, Separator and Value.
It also provides typed selection/query/open proposals, default locale search and selection
submission projection. It is not full Combobox parity or a completed App migration.

## Native ownership and editing

The logical Root owns one retained popup factory. Input uses the native Input Group and
shared Input editor. Actual keyboard focus remains on the editor; an active-descendant
reference identifies the highlighted option. The input uses EditableComboBox so text/IME shortcut classification stays active. Options use preserving-focus activation: pointer selection and assistive focus retain the input owner, while assistive virtual focus does not select a value. Filtered-out retained rows are excluded from native semantics.
Disabled options remain keyboard-navigable but reject selection and pointer hover.
Home/End retain caret semantics. IME composition does not select options. Enter with an
active option is consumed; Enter without one closes the popup and leaves submission to
the surrounding form policy. That surrounding form integration remains unfinished.

A query edit is a cancelable proposal, not an external buffer replacement. The editor
publishes its own accepted transaction, then the Root updates filtering/open policy.
A failed-first regression found that publishing from the proposal callback erased native
undo/redo history. The editor now retains that history. Controlled input publications and
reentrant application updates keep their ownership; callbacks run without selection borrows.
External single-selection publications synchronize the input without opening the popup. Highlight callback indices refer to the visible filtered collection, not retained hidden rows. Part ownership is validated before clearing bindings: numeric element IDs can coincide across windows, and a rejected foreign rebind must leave the original disabled/editor state reactive. These root-cause fixes have failed-first regressions.

The clear button is mounted visually only when it has a selection. The source's
`group-has` trigger rule depends on that presence, not simply on the showClear option.
A real-window comparison and failing native geometry test caught a 24px width error here.
Base's anchor sizing additionally rounds each physical edge at the current monitor scale;
rounding just the width or keeping the raw 250.8px value differed from its 251px CSS variable.
This is the source sizing algorithm, not a Taffy compensation.

Mutating the provided reactive state does not recreate Input or popup content. When binding
a different state object, configure the Root and the corresponding Input with that object.
Popup content is retained across close/reopen. Opening intent survives a list registering before its queued item factories; a failed native comparison and regression caught initial selected highlight being consumed before any row existed. The intent settles once when rows arrive and does not overwrite subsequent navigation. Highlight, open and invalid-paint changes do not rerun the item filter. Derived filtering is keyed by the actual configuration, query, selection, catalog, membership, topology and limit revisions. A failing callback-count regression exposed redundant filtering during Arrow navigation; the derived inputs are now separate from visual invalidation. No gfx_components code is used.

## Differential evidence

`reference/capture-combobox.mjs` runs the actual pinned shadcn/Base UI modules in Chrome,
recording 12 scenes (Nova/Vega, light/dark, single/selected/multiple), 17 states per scene,
and nine locale filter matrices. Source hashes include the real anchor-positioning and
filter implementations. Source snapshots are evidence, not native implementations.

The native `examples/combobox.rs` acceptance drives mouse clicks, native editor SetValue,
Arrow keys, Enter, Escape, clear, outside focus and disabled/read-only changes. Its static
captures opt into reduced motion: an ordinary focused input deliberately has a repeating
caret animation and therefore cannot satisfy a whole-window animation-idle barrier.
Normal-motion layout convergence is covered separately by the native frame test.

Run the currently supported single/selected matrix:

```shell
cargo build --release --locked --features dx12 --example combobox
python tools/capture_combobox.py --exe /absolute/path/to/combobox.exe
```

The comparator checks real semantic focus/active-descendant relationships, pointer focus ownership, callback order,
selection/query/open state, visible options and native part boxes. It reports uncovered
multiple-chip scenes and always leaves full-component parity false. It does not equate a
model-only test or a final screenshot with complete interaction/animation fidelity.

The current scoped comparison passes 8 native scenes, 136 states and 320 measured boxes
with zero geometry error. Focus owners, exposed active rows, visible option membership,
callback order and value/query/open state match those source records. The final screenshots
were reviewed visually; this is not a full per-pixel raster comparison.

[Scoped comparison](combobox-comparison.json)

![Native filtered Combobox](screenshots/native-combobox-nova-light-selected-filtered.png)

![Official browser final state](screenshots/browser-combobox-nova-light-selected.png)

## Search data

Base's default filter uses `Intl.Collator` search/primary sensitivity with punctuation
ignored, comparing fixed UTF-16 windows. Lowercasing or accent stripping cannot reproduce
that contract. The native filter uses official ICU4X 2.4.0 search data, without a browser
runtime, a dependency fork or a private rasterizer.

The compiled-data default does not contain the full search tables, so the checked-in
`assets/combobox-collation.postcard` is generated by official icu4x-datagen 2.4.0:
CLDR 49.0.0, ICU export release-79.1rc, Unicode 18.0.0, all locales, search-all collations.
The nine marker names and exact flags are in `tools/generate_combobox_collation.py`.
Reproduction writes a new file and verifies SHA-256 rather than overwriting the asset.
The verified output is 1,191,894 bytes, SHA-256
`742166194cf3e9c127549faba20125491764c1ad717a9cc42fbf7f516bfba049`.
The Unicode license is retained in `assets/unicode-license.txt` and copied by the source installer. A failed-first installer regression caught a font/text-only bundling filter dropping the binary tables. Asset bundling now preserves files independently of extension; installation still copies only referenced component data plus required license notices.

A fixed UTF-16 window can cut a surrogate pair. ICU4X normally substitutes U+FFFD for that
unpaired unit, while Intl preserves a distinct collation weight. Because both Rust input
strings are valid Unicode, only the sliced boundaries can be broken. The native comparison
rejects broken boundaries before collation, fixing the recorded emoji/replacement-character
false match without special cases for any locale, word or fixture label.

## Release verification

This checkpoint passes 812 Release tests across 80 suites (three existing ignores),
formatting and strict all-target Release Clippy. The source installer compiles and executes
all 44 available native entries in an independent Cargo workspace, including constructing
Combobox from copied source and loading its ICU search asset. The pinned gfx_ui controlled-popup
fix separately passes 1,429 Release tests, formatting and strict all-target Release Clippy.
The final rebuilt native executable passes the scoped 8-scene comparison again.

## Remaining full-component work

- Collection, Chips, Chip, ChipsInput, standalone Trigger and useComboboxAnchor exports.
- Group-label association, arbitrary source render composition and non-selection modes.
- Native form registration/reset, inherited FieldSet cases and implicit submission counts;
  current form_snapshot only projects the selected values and required validity.
- Full input-inside-popup/modal/inline focus, dismissal, portal and lifetime cases.
  Virtual accessibility focus policy has frame/semantic tests; native platform assistive
  focus requests remain unverified. Programmatic focus automation is a different operation.
- Available-height sizing, automatic active-option scroll reveal and broad overflow cases.
- Source 100ms entrance/exit retention, interrupted transitions, all reactive reconfiguration
  cases and expanded raster/interaction comparisons. Static reduced-motion evidence does
  not close these gates.
- Configurable collator options beyond the default pinned filter contract.

These remain requirements of the original all-component port, not accepted exceptions.
