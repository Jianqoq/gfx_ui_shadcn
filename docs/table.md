# Table

The eight pinned Base exports now have actual native parts: Table, TableHeader, TableBody,
TableFooter, TableRow, TableHead, TableCell and TableCaption. They depend only on gfx_ui primitives.
The standard Windows desktop layout, painting and interaction paths passed the
acceptance matrix below.

## Formatting and composition

Each part's handle() queues caller-authored native children through the ordinary retained child
transaction. Header, body, footer, rows and captions are independent parts, not generated template
rows. Table has the source's separate overflow viewport and inner document table; StyleExt applies
to that viewport, while inner.content is the actual table. Ordinary groups/cells have native
anonymous formatting hosts for their authored content. They are not independently named shadcn parts.

Cells share one window-local formatting family. After actual native layout, each unwrapped content
host publishes its natural dimensions plus the actual padding. Source changes invalidate one
cached structural pass; it collects constraints across every row, keeps nested tables separate,
resolves increasing colspan constraints and distributes surplus space to eligible columns. A viewport
smaller than the content minimum scrolls instead of crushing the columns. It never guesses widths
from string lengths or defines a different grid per row. The automatic-width model follows the
unwrapped case of the [CSS table formatting model](https://www.w3.org/TR/CSS22/tables.html#auto-table-layout).
Official Taffy remains unchanged and owns ordinary container/content measurement and placement.

The source uses 14px/20px table and caption text, 40px header cells, 8px horizontal header padding,
8px body padding and medium header/footer weight. Column spans normalize 0 to 1 and clamp to 1000,
as with the HTML colspan property. CellAlign uses the source default for each part. Callers can
choose logical Start or End, Center, or physical Left or Right.
Formatting includes each adjacent collapsed border half in cell height and the outer half in
table height. Header minimum height includes those halves; adding a full border after a 40px cell
would incorrectly produce a 41px header.

The scrolling grid owns the collapsed horizontal rules and paints them after the row and footer
surfaces. Previously the preceding row painted the shared rule inside its own subtree, where the
following selected or tinted row could cover it. A single foreground canvas reads the resolved
row and span boundaries, keeps each rule's theme color, and inherits the grid's scroll transform
and viewport clip. The rule's vertical edges fit the presented device-pixel grid for uniform
axis-aligned transforms. This keeps one-pixel rules on their intended boundary without changing
layout, input, or semantic ownership.

Set `cell.set_row_span(2)` on a TableCell or TableHead to cover two rows. Zero extends through
the last row of the current group. Positive spans cap at 65,534 and stop at the group boundary.
Covered slots advance later cells to their available columns. Earlier each row started assigning
cells at column zero. The formatter now resolves the occupied slots and shared row heights together.
A spanning group's cells keep their authored row and native identity while their boxes follow the
grid. The border rule follows each cell's covered bottom edge, leaving the internal lines open
only where a spanning cell crosses them.
[HTML table forming algorithm](https://html.spec.whatwg.org/multipage/tables.html#forming-a-table)

The automatic-height pass starts from ordinary cells. An enclosed span sizes before its enclosure.
A spanning cell can add height to an inner span's origin, grow nonempty rows proportionally,
or give the whole height to the last row of an otherwise empty range. Layout depends on measured
content and row-group membership. A retained-row removal is covered by a regression.
[Chromium row size distribution](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/layout/table/table_layout_utils.cc)

Captions retain authored logical order and format after the bottom edge of the grid. Each caption
reserves its own height and 16px top margin. The first caption follows the outside half of the
last collapsed border. Hidden wide rows release their column constraints, and showing them
restores their contribution.

Only the first visible header and footer sections take the first and last formatting positions.
Other sections keep their authored relative order and their original row rules and colors. Empty
header and footer sections participate in ordering with zero row height. Section boundaries also
separate consecutive runs of bare rows for rowspan. The earlier sort ranked every header and
footer together and skipped empty sections because it started from rows. Collecting sections
before assigning tracks fixes that cause and preserves the native identities and parentage when
the first section is removed. Native layout order puts those two sections around the ordinary
grid flow. A leading footer with rows paints its own exterior top rule.
[CSS table row-group ordering](https://www.w3.org/TR/css-tables-3/#table-structure)

## Inline size declarations

`Table::width` sets the scroll viewport's width. `Table::set_inline_sizing` applies border-box
width, min-width, and max-width to the document grid. The same method on TableHead and TableCell
contributes a constraint to the shared column allocator. A declaration can be fixed or backed by a
`StateCell<TableInlineSizing>`. Replacing it retires the previous subscription and retains the
table's nodes and their identities.

The source grid fills the viewport by default. Explicit auto width fits the available inline space
using the grid's intrinsic measures. Grid percentages resolve against the viewport, and column
percentages resolve against the used grid width. Cell percentage maximums limit percentage width
contributions. As in Chromium's automatic table layout, cell percentage minimums are ignored.

Previously the allocator used a single natural width and always distributed against the viewport.
It now reserves each column's minimum before distributing width toward its percentage or specified
preference. Surplus goes to automatic columns first, weighted by their preferred widths. A
spanning declaration contributes to its full logical column range, including in RTL.
[CSS table width distribution](https://www.w3.org/TR/css-tables-3/#width-distribution-algorithm)

### Percentage widths inside cells

A cell uses an intrinsic measurement to contribute to the shared columns. Percentage-sized
content then resolves against the allocated cell content width. Previously the native content
wrapper always shrink-wrapped to its intrinsic width in a non-wrapping cell. A 50% child could
stay at 18px even after the cell's content box grew to about 79px.

Cells containing explicitly block-level children in normal flow use Taffy's block formatting
context. An auto-width block fills the available inline space, percentage minimum and maximum
widths constrain its box, and consecutive blocks stack in logical order. Nested blocks inherit
the resolved width, including in RTL. The content group uses the existing cell block-height
policy and safe centering when the block height is definite.

`cargo test --release --test table_inline_descendants` checks the seven installed Nova and Vega
cases and a live return to automatic sizing. It covers width, minimum and maximum percentages,
overflow, nested blocks with an explicit RTL direction and retained native identities. The
actual Nova and Vega windows also match 456 browser boxes and 24 paint samples in the expanded
inline sizing capture. A separate package installed the component source and passed the same
percentage-width regression with compiler warnings denied.
[CSS intrinsic percentage sizing](https://www.w3.org/TR/css-sizing-3/#min-percentage-contribution)

## Cell and heading wrapping

`TableCell::set_content_wrapping` and `TableHead::set_content_wrapping` accept a fixed or live
boolean. The default keeps the source's unwrapped content. With wrapping enabled, the inner
content uses its allocated column width. Text children keep their authored native break policy.
Use `TextWrap::Word` for ordinary wrapping and `TextWrap::WordOrGlyph` to include emergency
break opportunities in the smallest intrinsic width.

A single unwrapped width formerly served as both the minimum and preferred contribution.
The renderer now measures the enabled subtree in both intrinsic modes using temporary
layout results and text snapshots. The formatter includes cell insets, author width constraints
and the covered column range before allocating the grid. It measures the laid-out cell height
from the assigned width, so ordinary and spanning rows reflect their actual wrapped lines.
An ordinary wrapped heading keeps a 40px floor and can grow to fit its text.
[CSS Tables column measures](https://www.w3.org/TR/css-tables-3/#column-measures)
[CSS Text overflow-wrap](https://www.w3.org/TR/css-text-3/#overflow-wrap-property)

## Declared columns

Add `TableColumn` to `Table::handle()` or insert it under `TableColumnGroup`. The parts contribute
to the shared layout without creating a cell, focus target, or pointer target. Use
`set_inline_sizing` for the track's preferred and minimum width, and `set_span` to repeat its
declaration. The group span applies only when it has no visible column children. A group's pixel
width supplies the default for explicit children with automatic width. Its percentage applies to
implicit columns. The current Chromium reference applies a track's pixel minimum and ignores its
maximum.

The formatter expands the declarations in source order and merges them with cell measurements
before spanning cells contribute. A preferred width may shrink when space is limited by the
grid's width. An explicit minimum and the cell content minimum still contribute to the grid's
width floor. Declared tracks can extend past the final cell and count in the native table model
without creating a data cell. RTL moves the first logical track to the right.

A track has no measured size of its own. Hiding a declaration therefore publishes visibility as
a layout input and rechecks the table and cell allocations before the frame settles. Previously,
an allocator driven only by cell measurements had no place to apply a declaration shared by rows.
Width-source changes, visibility changes, and group removal preserve existing cell identities.

Set `SHADCN_TEST_TABLE_COLUMNS=1` for the native example and browser capture and run
`python tools/compare_tables.py --columns --paint`. The eleven fixtures agree across Nova and
Vega in both palettes. They match 396 boxes within 0.020828 logical pixels and 264 solid samples
within two levels per channel. The fixtures cover implicit group spans, explicit group defaults,
the width floor, intrinsic grid width, extra tracks, and RTL order.
[Nova DX12](screenshots/native-table-columns-nova.png) and
[Nova Chromium](screenshots/browser-table-columns-nova.png) show the same cases.

## Collapsed columns

`TableColumn` and `TableColumnGroup` accept `set_column_visibility` with a fixed or live
`TableColumnVisibility`. `Inherit` follows the authored group, `Visible` overrides a collapsed
group, and `Collapse` removes the track's used width. An ordinary hidden declaration leaves the
source track list, which can change the logical slots and their allocation.

Tracks contribute to the initial inline allocation even when collapsed. Row heights use the
initial content widths. Cells then take the remaining inline extent of their span, and their
contents reflow at that width. If the new lines exceed the original row height, they start at
the cell's top inset. Cells keep their logical positions and accessible names. The caption's
minimum width contributes to the initial allocation and limits how far the presented grid can
shrink. The renderer measures row height at the pre-collapse width without changing the live
text layout.

The pinned Chromium recipe paints overflowing content from a partially collapsed cell and
clips it at the table viewport. A fully collapsed cell suppresses foreground paint while its
children remain in the accessibility tree and can receive pointer events within the viewport.
Tests distinguish border-box geometry, paint and actual pointer activation in both cases.
[Chromium's collapsed cell paint condition](https://chromium.googlesource.com/chromium/src/+/65f927068251dc7461f138da7a5a97062ea200f4/third_party/blink/renderer/core/layout/table/table_layout_utils.cc#1419)


Set `SHADCN_TEST_TABLE_COLUMN_COLLAPSE=1` for the native example and the browser capture, then
run `python tools/compare_tables.py --column-collapse --paint`. Nine cases in Nova and Vega
cover both palettes. They match 516 geometry boxes within 0.011719 logical pixels, 17,924
solid paint samples within two levels per channel, and eight visible text-line positions.
Both runs exercise actual pointer input and the browser also checks the accessible cell and
control names.
[Nova DX12](screenshots/native-table-column-collapse-nova.png) and
[Nova Chromium](screenshots/browser-table-column-collapse-nova.png) show the same cases.

## Column and column-group backgrounds

Use `set_column_background` on `TableColumn` or `TableColumnGroup` with a native brush or a
reactive brush source. Each cell takes the paints from the declaration and group at its
logical starting column. The group paint is underneath the column. An undecorated or
uncovered slot never creates a painted cell. A fully collapsed cell has no background
area. A solid paint from a collapsed originating column can still fill a surviving
spanning cell. Gradients and images require a nonzero tile width.

The declaration's presented horizontal bounds and the union of row sections position
gradient and image tiles. The cell's presented bounds clip them. A spanning cell repeats
those tiles without shifting their origin. The scrolling plane presents the column Canvas
below the cells, row fills and rules. Brush rebindings update the retained scene while
leaving width, row height and semantic positions intact. A new capture renderer registers
the same decoded image sources before it reuses the cached Canvas scene.
[Chromium column painting](https://chromium.googlesource.com/chromium/src/third_party/+/refs/heads/main/blink/renderer/core/paint/table_painters.cc)

Set `SHADCN_TEST_TABLE_COLUMN_PAINT=1` on both capture runners and run
`python tools/compare_tables.py --column-paint --paint`. Six cases cover both palettes
in Nova and Vega. All 288 boxes match exactly, and 3,084 paint samples match within two
levels per channel. The matrix covers alpha layering, both span axes, uncovered slots,
RTL with a collapsed origin, gradients, a real PNG and horizontal viewport clipping.
[Nova DX12](screenshots/native-table-column-paint-nova.png) and
[Nova Chromium](screenshots/browser-table-column-paint-nova.png) show the initial state.
[Nova DX12 after scrolling](screenshots/native-table-column-paint-nova-scroll.png) and
[Nova Chromium after scrolling](screenshots/browser-table-column-paint-nova-scroll.png) show the scrolled state.

## Caption width and wrapping

The layout uses the largest min-content contribution of the captions as a width floor. An
unbreakable run can exceed the viewport or the grid's preferred width and maximum. A caption
with regular word breaks wraps and keeps its own measured height. Caption width and maximum
width use the ordinary native style setters on `TableCaption`.

Previously the absolute captions could reserve vertical space, but their width could not affect
the grid. They now participate in normal layout at its trailing edge. Native min-content sizing
combines their width floor with the existing column budget. Containment on the row groups and
ungrouped rows excludes assigned column widths from the intrinsic query. The column allocator
uses the actual grid width for its tracks, so a live caption can shrink the grid again when its
minimum falls. The same retained viewport scrolls the caption and the table rows.
[CSS Tables caption width minimum](https://www.w3.org/TR/css-tables-3/#computing-the-table-width)

The caption's automatic-width children receive the available inline extent. Text centers each
fitting line within that extent and aligns each overflowing line to the caption's logical start.
When a caption sets its own direction, that direction controls the overflow edge. Previously,
centering the entire measured child meant a single long word could widen the line alignment box
and shift unrelated short lines. The caption measures intrinsic width as before and uses the
shared native text layout for placement. Authored child widths and align-self declarations still
participate in layout.

## Block size declarations

`Table::height` sizes the viewport. `Table::set_block_sizing` applies border-box height, minimum
and maximum to the document grid. TableHeader, TableBody, TableFooter, TableRow, TableHead and
TableCell use the same setter for a height contribution. The source's automatic formatting uses
the height declaration on these parts and applies the minimum and maximum on the grid.
Omitting the head cell height preserves the source's 40px default. Each setter takes a fixed
declaration or a live `StateCell<TableBlockSizing>`.

Previously the formatter could reserve space for row spans but had no shared allocation for
authored heights. It now collects intrinsic and authored row floors, determines the grid's used
height, and allocates extra height to the groups before distributing it to their rows. Natural
height, including the outside collapsed border halves, sets a floor on the grid. A body group
receives surplus before the specialized header and footer. A spanning cell contributes its
measured height or authored pixel height across the covered rows.

A grid percentage uses the content height of a definite viewport. An auto-sized viewport still
gets its height from the content. Within a section, row and cell percentages use the shared
section height, with competing percentages bounded in row order. Captions reserve their measured
space outside this allocation. Changes use the retained measurement pass and preserve native
row and cell identity.
[CSS Tables height distribution](https://www.w3.org/TR/css-tables-3/#available-height-distribution)
[Chromium table block-size distribution](https://chromium.googlesource.com/chromium/src/+/8666e8454af6fedd422d24e6f94a48d1474d7b12/third_party/blink/renderer/core/layout/table/table_layout_utils.cc)

### Percentage heights inside cells

An authored grid height or a pixel height on the cell lets its direct in-flow content use the
final cell content box as the percentage basis. The rule includes the source's default 40px head
height and a declared grid percentage in an auto-height viewport. A tall sibling, an explicit
row height, and a grid minimum can increase the used row height while the content basis remains
indefinite. The renderer preserves those children's authored percentages for later changes.

Previously the content wrapper's auto height served as a percentage basis in native flex layout.
This could shrink the child even in an auto-height table. The table now communicates when the
basis is indefinite. For a definite cell, the layout allocator measures the subtree with an
indefinite block constraint before applying the final height, so even a 150% child can overflow
without growing the row. Content that fits stays vertically centered. Overflow starts at the
cell's content edge.

The installed Nova and Vega examples give the same heights and offsets for nine combinations of
row, cell and grid declarations. `cargo test --release --test table_block_descendants` exercises
those transitions against the native tree and checks retained identities.
[CSS Tables cell content layout](https://www.w3.org/TR/css-tables-3/#table-cell-content-layout-second-pass)

## Semantics, state and input

The inner table exposes a static Table role and its real row count. Groups publish RowGroup,
body cells Cell and captions Caption. Plain parts add no focus or activation and do not imply
the interactive Grid keyboard contract. The core's distinct native role mappings
and row-count metadata have a failed-first adapter regression. TableRowState.selected is the
source data-state visual input; it does not invent aria-selected or a row-click transaction.

TableCaption publishes the live text of its authored descendants through the native semantic tree.
The platform uses the first visible caption for the table's accessible name. An authored name or
usable name reference takes precedence and leaves the caption available as the description.
An authored description has priority. Previously the caption published a role but its ordinary
text and its relationship to the document table were missing from the native name calculation.
The caption now uses the shared descendant text and table name rules. Edits and visibility changes
retain the table and caption identities. The Chromium acceptance scene verifies the first caption,
authored name precedence, and both hiding and removing the first caption in Nova and Vega.
[HTML table name and description mappings](https://w3c.github.io/html-aam/#table-element-accessible-name-computation)

TableHead accepts a fixed or live TableHeadScope through set_scope. Row and RowGroup publish
RowHeader. Column and ColumnGroup publish ColumnHeader. Auto follows the pinned Chromium role
algorithm on authored siblings. A heading between two headings remains a column heading.
Authored content in an adjacent data cell or near a row edge can supply evidence for a row
heading. Hidden data cells and whitespace children still participate in this inference.
Previously every TableHead published ColumnHeader. The selector pass now reads the row's
mounted source children through the same assembly projection as other authored selectors.
A scope change updates the existing semantic node and preserves its geometry and identity.
The seven shared role cases are checked with `node reference/capture-table-header-roles.mjs`
and `cargo test --release --test table_headers`. The browser matrix inspects 84 cells across
both styles and palettes.
[Chromium TableHead role mapping](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/modules/accessibility/ax_node_object.cc#L1697-L1724)

TableHead and TableCell allow their visible semantic content to supply the platform Name.
Authored names and usable name references take precedence. A nested document table contributes
its own accessible name. Before this change Windows UIA returned an empty Name for plain invoice
headers and values. Run `tools/capture_table_uia_names.ps1 -Executable <release tables.exe>`
with `-Style nova` and `-Style vega` to validate the native Name, AriaRole and ControlType.
The two real Windows windows matched 108 exposed nodes and omitted all four hidden cells.

Table publishes logical row and column coordinates from the same placements that size and draw
its cells. The semantic snapshot reports dimensions, zero-based anchors, spans and header
identities. A spanning cell retains its identity in every occupied slot. Section order and live
visibility follow the committed grid, while RTL changes where slots are drawn. Hiding a row
shortens spans that ended in that row and updates the following section's indexes.
`cargo test --release --test table_structure` covers these updates and an empty table.
The updated native RTL scenes match the browser on 296 boxes, 44 paint samples and 20
text alignment samples. The Windows UI Automation bridge continues to expose all 108 expected
names and roles across Nova and Vega, with the four hidden nodes absent.
An independent Cargo package installed `table` with `cargo gfx-ui-shadcn add table` and
compiled its copied source in Release mode with warnings denied. The copied component
published the same empty-table dimensions.

In Chromium's Windows UI Automation tree for the RTL span fixture, `GetItem(2, 1)` and
`GetItem(2, 2)` both resolve to the same two-column cell. Its separate `GridItem.Column`
reports 0. The native snapshot consistently uses column 1, the first occupied slot, for the
cell's anchor and header lookup.

Hover binds one retained color transition to the actual row. Shared-column inputs, child handles
and text content are not replaced by hover/selection. Reconfiguration retires the prior selected
source and timeline. Validation rejects foreign/retired windows before retiring working bindings.

A mounted descendant declaring `role="checkbox"` removes the right padding on its TableHead
and TableCell ancestors. A descendant declaring `aria-expanded="true"` gives its TableRow
ancestors the hover tint. Selection keeps its full background when either tint condition applies.
These selectors follow source ancestry, so mounted hidden children count and Portal content
matches only inside its own physical source tree. Previously Table used fixed cell padding and
only read its own hover and selected state. Source declarations now publish through their existing
control bindings, with a dedicated selector revision. An expansion change updates the row's
Motion binding while the column formatter keeps its measured layout. Checkbox padding changes
flow through the usual content measurement and shared column pass.

`DataAttributes::set_source_role` and `DataAttributes::bind_source_expanded` let a caller declare
these source attributes on a custom native root. A declaration overrides the wrapped root's
value until it is removed. Native semantics remain independently configurable on that root.

The overflow viewport clips its retained content, consumes actual horizontal wheel/semantic scroll
movement and leaves vertical continuation untouched. Changing the range clamps the offset once.
Scrolling applies a retained native view transform; it does not reshape text or recompute columns.
The scroll model rejects non-finite deltas without changing its previous offset.

## Inline direction

An enclosing `LayoutDirectionProvider` supplies the inherited direction independently to the
viewport and the document table. `Table::set_grid_direction` corresponds to `dir` on the source
table element. It can take a fixed declaration or a live source and can remove the override to
resume inheritance. A grid-only declaration leaves the viewport at its own inline start.

Previously the viewport followed the surrounding direction while flow rows and absolute span
offsets remained left-to-right. Table keeps source-order column slots and applies the
resolved grid direction to flow rows and the physical inline positions of spanning cells. The
source header recipe keeps `text-left`. Body cells default to logical Start. Explicit Left and
Right stay physical in either direction.
Changing direction retains node identities, row ancestry and collapsed-rule ownership.

The viewport uses a signed offset relative to its own inline start. The range is nonnegative
in LTR and nonpositive in RTL, so both wheel and semantic scrolling consume the same physical
deltas in either direction. Changes to direction or overflow clamp the existing offset.

## Evidence

The permanent public tests cover empty document semantics, cross-row column constraints, resize
without remount, hidden/restored rows, source replacement, foreign windows, colspan normalization
and multiple caption order. Pure model tests cover spans, zero-content columns, intrinsic overflow
and clamped scroll consumption. The native tables example renders the exact same authored case
inputs as reference/tables.tsx and verifies noninteractive row capabilities and stable hover identity.

reference/capture-tables.mjs imports generated official parts using the pinned installer transform.
It records both styles and both palettes, including intrinsic columns, colspan, footer, empty body,
selected/hovered rows, narrow overflow and multiple captions. tools/compare_tables.py compares raw
native/browser bounds in logical pixels.

Reproduce with cargo test --release --features dx12, cargo fmt --check and
cargo clippy --release --features dx12 --all-targets -- -D warnings. Build --example tables, set
SHADCN_CAPTURE=1 and run with SHADCN_STYLE=nova and vega. Generate the independent browser capture
with node reference/capture-tables.mjs, then python tools/compare_tables.py.

For the row-spanning fixtures, set `SHADCN_TEST_TABLE_ROW_SPAN=1` for both captures and run
`python tools/compare_tables.py --row-spans --paint`. They cover combined column and row spans,
positive and zero spans at group boundaries, tall content, enclosed spans, and empty rows.
The native harness presents the text before sampling geometry so the recorded bounds include
the measured tracks. The paint checks sample the collapsed rule in covered and uncovered columns.
The DX12 and pinned-browser captures matched 288 boxes across Nova and Vega in both palettes,
with a maximum coordinate or size difference of 0.036987 logical pixels. All 12 sampled
rule-coverage differences were within two levels on the sampled channel.

For direction, set `SHADCN_TEST_TABLE_RTL=1` for both captures and run
`python tools/compare_tables.py --rtl --paint`. The scene covers inherited RTL overflow, a local
RTL grid in an LTR viewport, RTL tracks with combined row and column spans, real wheel input
in both physical directions, and the border clip and spanning gaps. The raster comparison checks
the text positions of physical-left headers and a logical-start body cell. Native tests exercise
retained direction changes, source replacement, override removal and physical cell alignment.
Nova and Vega in both palettes match 296 boxes within 0.036987 logical pixels, 44 rule and clip
samples within two RGB levels, and 20 text positions within two logical pixels.
[Nova DX12 after scrolling](screenshots/native-table-rtl-nova-scroll.png) and
[Nova browser after scrolling](screenshots/browser-table-rtl-nova-scroll.png) show the retained
scroll positions and span gaps.

For inline sizing, set `SHADCN_TEST_TABLE_SIZING=1` for both captures and run
`python tools/compare_tables.py --inline-sizing --paint`. The six cases exercise a preferred pixel
width under a smaller grid width, a column minimum that overflows the viewport, capped percentages,
an intrinsically sized auto grid, percentage spans in RTL, and a maximum on the grid width.
Fixed-size inline content makes both track width and content placement measurable. The native
regression changes the live grid width and restores the source default through the same API.
Nova and Vega in both palettes match 400 boxes within 0.009949 logical pixels and 12 clipping
and boundary paint samples within two RGB levels.
[Nova DX12 sizing](screenshots/native-table-sizing-nova.png) and
[Nova browser sizing](screenshots/browser-table-sizing-nova.png) show the same six cases.

For block sizing, set `SHADCN_TEST_TABLE_BLOCK_SIZING=1` for both captures and run
`python tools/compare_tables.py --block-sizing --paint`. The five cases cover extra grid height,
a fixed section, grid height limits, competing row percentages in a fixed viewport and an
authored height on an RTL row span. Nova and Vega in both palettes match 208 geometry measurements
within 0.025909 logical pixels and 20 collapsed-rule coverage samples within two levels.
The live native regression changes the grid height from 300px to 400px, verifies retained cell
identity, then clears the declaration and confirms that the old source can no longer resize it.
[Nova DX12 heights](screenshots/native-table-block-sizing-nova.png) and
[Nova browser heights](screenshots/browser-table-block-sizing-nova.png) show all five cases.

For caption sizing, set `SHADCN_TEST_TABLE_CAPTION_SIZING=1` for both captures and run
`python tools/compare_tables.py --caption-sizing --paint`. The scenes cover unbreakable and
wrapped content, width limits, multiple captions, and both inherited and locally authored text
direction. Two cases combine fitting lines with an unbreakable overflow line in the same caption.
The browser checks all three line intervals. The native regression changes the available width
from 120px to 560px and back, checks reflow, and verifies that the caption and text retain their
identities. Real horizontal wheel input moves the caption and its table 80px together. The paint
check compares line anchors and the visible glyph pattern inside the viewport. Matching clipped
edges alone would miss an error where the wrong section of a long line filled the viewport.
Nova and Vega in both palettes match 244 geometry measurements within 0.014648 logical pixels.
All 68 caption line samples meet the two logical pixel anchor tolerance and the glyph pattern check.
[Nova DX12 captions](screenshots/native-table-caption-sizing-nova.png) and
[Nova browser captions](screenshots/browser-table-caption-sizing-nova.png) show the cases.

For cell wrapping, set `SHADCN_TEST_TABLE_WRAPPING=1` for both captures and run
`python tools/compare_tables.py --cell-wrapping --paint`. The fixture covers the default,
normal wrapping, an automatic grid, a maximum cell width, an unbreakable word, emergency
word breaks, a wrapping header and a wrapping row span. The comparator uses browser text
rectangles to locate each line and compares its visible glyph pattern in the native screenshot.
The live regression toggles wrapping in place and verifies the cells retain their identities.
Nova and Vega in both palettes match 184 native geometry measurements within 0.015625 logical
pixels. All 100 line samples meet the two logical pixel anchor tolerance and glyph pattern check.
[Nova DX12 wrapping](screenshots/native-table-cell-wrapping-nova.png) and
[Nova browser wrapping](screenshots/browser-table-cell-wrapping-nova.png) show the cases.

For mixed flow, set `SHADCN_TEST_TABLE_MIXED_FLOW=1` for both captures and run
`python tools/compare_tables.py --mixed-flow --paint`. A block child ends the previous
inline run. The next inline run starts below the block and uses the available cell width.
An absolutely positioned sibling stays relative to the cell content and contributes neither
width nor height. The same anonymous rows feed native intrinsic and committed layout. Text
and control widgets keep their existing layout identity and semantics. The fixture tests
an overhanging overlay, percentage-width blocks, wrapping, RTL and a live expand button.
Nova and Vega in both palettes match 132 native/browser boxes within 0.011719 logical pixels
and 196 paint samples within two RGB levels. Real pointer clicks expand the button without
moving or replacing it. A separate regression hides and restores a block while checking that
the surrounding widgets keep their identities.
[Nova DX12 mixed cells](screenshots/native-table-mixed-flow-nova.png) and
[Nova browser mixed cells](screenshots/browser-table-mixed-flow-nova.png) show the same cases.

### Keyboard scrolling and focus

An overflowing Table viewport participates in Tab traversal when its visible content has
no sequential focus target. A Table with native controls uses their authored focus order.
A viewport that becomes wide enough to fit leaves the Tab order while a current focus owner
can finish its interaction. An unclaimed Left or Right arrow moves the physical scroll
offset by 40 logical pixels and routes to a containing scrollport at an exhausted edge.
The Motion runtime runs the Chromium 150 ms ease-in-out for arrow input. Repeated arrows
accumulate the pending destination and continue from the sampled offset. A wheel or focus
reveal takes ownership of that offset, and a changed range reclamps it. Shift redirects
an otherwise vertical wheel into the horizontal viewport. Ordinary vertical wheel movement
continues through the containing layout.

Tab and programmatic focus center an entirely clipped child when there is room in the
scroll range. A partially visible child keeps the current offset. The viewport uses
pre-clipping geometry from the existing scene traversal while it overflows, so a transformed
child's focus box is measured in the scroll plane. The original child and its handlers keep
their ownership. The fallback viewport draws the theme's auto focus outline.
[Chromium keyboard scroll curve](https://chromium.googlesource.com/chromium/src/+/HEAD/cc/animation/scroll_offset_animation_curve.cc)

Run `node reference/capture-table-keyboard.mjs`, capture the native Table example with
`SHADCN_TEST_TABLE_KEYBOARD=1` for Nova and Vega, and run
`python tools/compare_table_keyboard.py`. In both palettes, 56 focus and offset observations
matched Chromium with maximum offset delta 0.178711 logical pixels. All 112 focus-outline
samples matched within two levels per RGB channel. The native run also verified Space
activation and retained control identity.
[Nova native focus](screenshots/native-table-keyboard-nova-light.png) and
[Nova browser focus](screenshots/browser-table-keyboard-nova-light.png) show the focused viewport.

### Classic scrollbars

The Windows Table scrollport reserves a 15 px gutter along each overflowing axis. The
gutters reduce the measured content window, so either scrollbar can create overflow
in the other axis. Resizing or changing the document retries the available space
without gutters before committing both ranges. This lets both disappear when the
document fits again. The clipped content window applies a single translation to
the table, its background and its collapsed rules. In an RTL viewport the vertical
gutter sits on the physical left and the horizontal range starts at the right edge.
The viewport and grid resolve direction separately.

Each rail has two 18 px endpoint targets and a draggable thumb with a 17 px minimum
length. A click on the track pages by seven eighths of the visible extent. The
focused scrollport accepts arrows on both axes and Page Up, Page Down, Home and End
on the vertical axis.
[Chromium Windows scrollbar metrics](https://chromium.googlesource.com/chromium/src/+/e49578f1f70f957b18fc61f0349f4de2275eca43/ui/native_theme/native_theme_fluent.h)
[CSS Overflow Level 3](https://www.w3.org/TR/css-overflow-3/#overflow-properties)

`Table::set_scrollbar_mode` accepts a fixed or live `TableScrollbarMode`. `Classic` is
the Windows default. `Hidden` omits both gutters and retains wheel, keyboard and focus
scrolling. It defaults to `Hidden` on other platforms. Each axis's controller handles
programmatic reveal, wheel, keyboard, thumb drag and direct rail input. Resizing or
changing presentation keeps the table and cells mounted.

Pressing an endpoint or the rail starts a smooth step through Motion. Holding for
250 ms starts linear autoscroll at twenty steps per second. Moving outside the
pressed part pauses it, returning resumes it, and releasing ends the hold. The
initial step completes after a quick release. Fast clicks accumulate their pending
destination. On the rail, automatic motion pauses after the frame that brings the
painted thumb under the pointer. Wheel, keyboard and programmatic input can take
ownership of the position.
[Chromium compositor scrollbar interaction](https://chromium.googlesource.com/chromium/src.git/+/25da0a8d274a8ca255715e0679e3e40edf6a4264/cc/input/scrollbar_controller.h)

Run `node reference/capture-table-scrollbar.mjs` with Windows Chromium, capture the
DX12 Table example with `SHADCN_TEST_TABLE_SCROLLBAR=1` for Nova and Vega, and compare
using `python tools/compare_table_scrollbar.py`. The checks cover fitting and overflowing
tables, thumb drag, track paging, both endpoints, scrolling over the rail, preserved
keyboard focus, and RTL. The comparison covers sixteen layouts, 44 discrete input
checks, 252 sampled rail pixels and four held endpoint and track sequences across
the two styles and palettes. The held cases check pause, re-entry, release, fast clicks
and the RTL edge. Both runs applied 80 px for two rapid clicks. In this run the
held tracks stopped within 5.2 logical pixels across the native and browser frame
schedules. Centered 9 px thumbs were within one raster
row, and the RTL drag differed by one logical pixel because pointer offsets are floored
in the native controller. The pinned styles leave the browser's default color-scheme
in both palettes, so the rail uses the same platform colors.
[Nova DX12 scrollbar](screenshots/native-table-scrollbar-nova.png) and
[Nova Chromium scrollbar](screenshots/browser-table-scrollbar-nova.png)

Run `node reference/capture-table-dual-scroll.mjs` with Windows Chromium and capture
the DX12 Table example with `SHADCN_TEST_TABLE_DUAL_SCROLL=1` for Nova and Vega.
`python tools/compare_table_dual_scroll.py` compares client dimensions, scroll ranges,
vertical keyboard and rail input, wheel input on both axes and the scrollbar corner
in LTR and RTL. Sixteen layouts matched exactly. All 88 input measurements were
within one logical pixel, and 216 scrollbar pixel samples matched within two
levels per RGB channel. The 180 × 20 px fixture with one fitting row leaves a 165 × 20 px
client. A 172 px document minimum introduces the horizontal gutter and reduces the
client to 165 × 5 px. A native resize regression verifies that both gutters clear
after growth, return after shrinking, and preserve the table and cell identities.
Classic scrollbars can also appear in an auto-height viewport when a collapsed
column causes text to wrap beyond a row's retained height. Chromium reduced the
300 px client to 285 px in that case, and the native regression checks the same
199.21875 px used grid width.

### Nested scrollports

The nearest Table viewport that can move owns an independent wheel input. When the
movement reaches its edge, that input ends there. A subsequent input at the edge
can start in the enclosing viewport. Semantic scrolling continues to account for
the exact consumed and remaining distance on each axis.

Focus reveal runs inside out. Each viewport reports the movement it actually
applied after clamping. The outer viewport projects the focused control from its
updated location, so a control already revealed by the inner viewport stays in
view without an unnecessary jump of the outer viewport.
[Chromium nested scroll into view](https://chromium.googlesource.com/chromium/src/+/3d627c11389dc4fe09c777f92377d0726dd79a2e/third_party/blink/renderer/core/scroll/scroll_into_view_util.cc)

Run `node reference/capture-table-nested-scroll.mjs` and capture the DX12 Table
example with `SHADCN_TEST_TABLE_NESTED_SCROLL=1` for Nova and Vega. The comparator
`python tools/compare_table_nested_scroll.py` checks the two scroll offsets,
focus order, arrow key fallthrough and Space activation across both palettes.
All 60 checkpoints matched Chromium, including both offsets at each step.

Set `SHADCN_TEST_TABLE_SECTIONS=1` for both captures and run
`python tools/compare_tables.py --sections --paint` to compare repeated headers and footers,
empty first sections and a footer-only table. Both styles and palettes matched all 180 geometry
boxes exactly, and 20 footer background and exterior rule samples matched within two RGB levels.

Set `SHADCN_TEST_TABLE_CONTROLS=1` for both captures and run
`python tools/compare_tables.py --controls --paint` for head and body checkboxes, passive
table parts, and real button activation on ordinary and selected rows. The fixture checks
retained row bounds and paint before expansion, while expanded, and after closing.
Across both styles and palettes, all 76 measured boxes matched within 0.036026 logical
pixels and all 36 row background and shared rule samples matched within two levels per RGB channel.

The standard-layout real-window run matched 316 independent native/browser boxes across both styles
and palettes, including actual 80px horizontal pointer-wheel movement. Maximum raw coordinate or
size delta was 0.061890 logical pixels. All 22 samples matched within two levels per RGB channel,
including the shared rule above the selected row and pixels just inside and outside the narrow
viewport after scrolling. Native windows also verify table row counts, passive part capabilities,
and retained identities and bounds after hover and scroll. The standard captures and measurements
are under docs/screenshots. The test for the rule raster grid separately covers fractional vertical
phase, unchanged alignment after horizontal scrolling, and rotated transforms.

## Windows desktop acceptance

The current release passed 36 DX12 layout and interaction windows and two Windows
UI Automation windows. The layout and paint comparisons cover 3,580 rectangles
with a maximum difference of 0.061890 logical px and 21,646 sampled pixels within
the two-unit RGB tolerance. The matrix covers row and column spans, hidden and
collapsed columns, RTL, captions, wraps, checkboxes and controls. Separate
keyboard, scrollbar and nested-scroll runs verify focus, activation and actual
offsets. The nested wheel and focus run matched all 60 checkpoints exactly.
Held scrollbar track motion has a separate stopping-position measurement, with
a maximum difference of 5.720184 logical px.

The Windows platform runs verified 108 visible nodes' names, ARIA roles and
control types and confirmed the omission of four hidden cells. Chromium
independently checked the header role and text of 84 cells. The renderer
continues to publish the table and cell relationships used by its semantic
snapshot. The installed Windows adapter exposes names and roles and currently
omits the Grid, Table, GridItem and TableItem patterns. The upstream issue remains
open. [AccessKit platform adapter issue](https://github.com/AccessKit/accesskit/issues/871)

[Current evidence](screenshots/table-windows/evidence.json) ·
[Native Table](screenshots/table-windows/native-tables-nova.png) ·
[Chromium Table](screenshots/table-windows/browser-tables-nova.png)

## Further fidelity coverage

Arbitrary mixed-content baselines and line breaking, more percentage and out-of-flow
sizing with spans, HTML parser table repair, overlay scrollbar preferences,
additional continuous gestures and RTL combinations, multi-DPI and complete raster
comparisons retain separate verification needs.

The Windows relationship check found Grid and Table patterns on Chromium's table and GridItem and
TableItem on its data cell. The cell returned Asset as its row header and Balance as its column
header. The native renderer now publishes the underlying coordinates and associated header
identities in its semantic snapshot. The Windows adapter still needs to expose those UI Automation
patterns to external clients.
[AccessKit platform adapter issue](https://github.com/AccessKit/accesskit/issues/871)
[Windows TableItem provider contract](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationcore/nn-uiautomationcore-itableitemprovider)

The original Table release passed 403 checks across 42 suites, formatting, and strict all-target
Clippy. Core static table roles passed their 1,318-check Release run and strict Clippy. The
pure-font/native geometry matrices from prior components remain separate evidence.
