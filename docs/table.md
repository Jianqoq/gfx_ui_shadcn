# Table

The eight pinned Base exports now have actual native parts: Table, TableHeader, TableBody,
TableFooter, TableRow, TableHead, TableCell and TableCaption. They depend only on gfx_ui primitives.
This is in_progress; the unverified source contracts below remain required for the full port.

## Formatting and composition

Each part's handle() queues caller-authored native children through the ordinary retained child
transaction. Header, body, footer, rows and captions are independent parts, not generated template
rows. Table has the source's separate overflow viewport and inner document table; StyleExt applies
to that viewport, while inner.content is the actual table. Ordinary groups/cells have native
anonymous formatting hosts for their authored content. They are not independently named shadcn parts.

Cells share one window-local formatting family. After actual native layout, each unwrapped content
host publishes its natural width plus actual horizontal padding. Source changes invalidate one
cached structural pass; it collects constraints across every row, keeps nested tables separate,
resolves increasing colspan constraints and distributes surplus space proportionally. A viewport
smaller than the content minimum scrolls instead of crushing the columns. It never guesses widths
from string lengths or defines a different grid per row. The automatic-width model follows the
unwrapped case of the [CSS table formatting model](https://www.w3.org/TR/CSS22/tables.html#auto-table-layout).
Official Taffy remains unchanged and owns ordinary container/content measurement and placement.

The source uses 14px/20px table and caption text, 40px header cells, 8px horizontal header padding,
8px body padding and medium header/footer weight. Column spans normalize 0 to 1 and clamp to 1000,
as with the HTML colspan property. CellAlign models the caller's left/center/right declaration.
Formatting includes each adjacent collapsed border half in cell height and the outer half in
table height. Header minimum height includes those halves; adding a full border after a 40px cell
would incorrectly produce a 41px header. Native row rules paint separately from allocation.

Captions retain authored logical order but format at the bottom, even when authored first.
Every measured caption reserves its own height and 16px top margin. A failed-first regression
exposed multiple captions all being positioned at bottom:0; the formatting pass now computes
following-caption offsets, repairing the actual layout cause rather than adding fixture offsets.
Hidden wide rows release their column constraints, and showing them restores their contribution.

## Semantics, state and input

The inner table exposes a static Table role and its real row count. Groups publish RowGroup,
heads ColumnHeader, body cells Cell and captions Caption. Plain parts add no focus or activation
and do not imply the interactive Grid keyboard contract. The core's distinct native role mappings
and row-count metadata have a failed-first adapter regression. TableRowState.selected is the
source data-state visual input; it does not invent aria-selected or a row-click transaction.

Hover binds one retained color transition to the actual row. Shared-column inputs, child handles
and text content are not replaced by hover/selection. Reconfiguration retires the prior selected
source and timeline. Validation rejects foreign/retired windows before retiring working bindings.

The overflow viewport clips its retained content, consumes actual horizontal wheel/semantic scroll
movement and leaves vertical continuation untouched. Changing the range clamps the offset once.
Scrolling applies a retained native view transform; it does not reshape text or recompute columns.
The scroll model rejects non-finite deltas without changing its previous offset.

## Evidence

The permanent public tests cover empty document semantics, cross-row column constraints, resize
without remount, hidden/restored rows, source replacement, foreign windows, colspan normalization
and multiple caption order. Pure model tests cover spans, zero-content columns, intrinsic overflow
and clamped scroll consumption. The native tables example renders the exact same authored case
inputs as reference/tables.tsx and verifies noninteractive row capabilities and stable hover identity.

reference/capture-tables.mjs imports generated official parts using the pinned installer transform.
It records both styles and both palettes, including intrinsic columns, colspan, footer, empty body,
selected/hovered rows, narrow overflow and multiple captions. tools/compare_tables.py compares raw
native/browser bounds, without position normalization or expected-value repair. Final measurements
and captures are recorded with this change after the complete verification run.

Reproduce with cargo test --release --features dx12, cargo fmt --check and
cargo clippy --release --features dx12 --all-targets -- -D warnings. Build --example tables, set
SHADCN_CAPTURE=1 and run with SHADCN_STYLE=nova and vega. Generate the independent browser capture
with node reference/capture-tables.mjs, then python tools/compare_tables.py.

## Remaining fidelity gates

Rowspan and its group-relative zero semantics, explicit/min/max/percentage column constraints,
non-default wrapping and empty/misparented HTML table repair remain required. The complete
checkbox-descendant padding and aria-expanded descendant selectors need native tree evidence.
Multiple header/footer groups and arbitrary group reorderings, nested/hidden controls, keyboard
and native scrollbar interaction, table header/cell accessibility relationships, alternate directions,
DPR/reduced-motion matrices and full raster review are also open. Current real-window measurements
prove the tested paths; they do not prove every Table contract or complete the 64-component port.


The final real-window run matched 316 independent native/browser boxes across both styles and
palettes, including actual 80px horizontal pointer-wheel movement. Maximum raw coordinate/size
delta was 0.061890 logical pixels. Fourteen actual background/selected/footer/hover samples matched
within 2 levels per RGB channel. Both native windows verified real table row counts, noninteractive
part capabilities, and retained identities/bounds after hover and scroll. Capture files and initial/
scrolled native measurements are preserved under docs/screenshots. Multiple-caption order also
matches the independently running installed official implementation.

The full private Release run passed 403 checks across 42 suites; fmt --check and strict all-target
Clippy passed. Core static table roles passed their full 1,318-check Release run plus strict
Clippy. The pure-font/native geometry matrices from prior components remain separate evidence.
