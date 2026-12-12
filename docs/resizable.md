# Resizable

Build a `ResizablePanelGroup` with direct `ResizablePanel` children and optional
`ResizableHandle` separators. A panel's public `content` host owns the caller's
widgets and decoration. The group uses the actual native child order, including
parts inserted or removed through `children()`. Nested groups have independent
layouts.

Use `PanelLength::Percent(35.)` for 35% or `PanelLength::Px(180.)` for 180 logical
pixels. The `Em`, `Rem`, `Vh`, and `Vw` forms use the panel font size, root font
size, and the current window viewport. Set `ResizableHandleProps::with_handle`
to display the centered grip. The [native example](../examples/resizable/scene.rs)
shows both the explicit and implicit dividers.

Call `group.group_ref().get_layout()` to read the current layout by panel ID.
Pass a saved map as `default_layout`, or apply it later with `set_layout`.
The two layout callbacks separate live changes from commits. Use
`on_layout_changed` for writing the layout to application storage. A
`ResizablePanelRef` reads its size and supports resizing, collapse, and
expansion. Imperative writes validate their input before publication.

## Invariants

- Taffy computes native layout using flex weights. The available span is measured
  from the panes. Separator thickness and interleaved static children therefore
  do not count towards the pane percentages. Panel content cannot grow the outer
  pane through its intrinsic minimum size.
- A pointer gesture captures its start point, starting weights, and measured
  span. Each move solves from that original coordinate system. Clamping at one
  limit and reversing direction follows the pointer without accumulated error.
  Captured pointer events apply the layout and publish the cursor together. The
  one-pixel separator and its pointer hit area are independent.
- Constraints propagate outward from the two adjacent panes. The pointer uses
  the collapse midpoint. A keyboard arrow can enter or leave a collapsed pane
  from the corresponding limit in one step. Home and End move to the feasible
  extremes, F6 cycles separators, and Enter toggles a collapsible leading pane.
  A double click restores the first explicit default size in the adjacent pair.
- The native splitter publishes its actual controlled pane, orientation, numeric
  range and current value. Disabled groups preserve Tab reachability and block
  user resizing. Changing visibility, orientation or membership retires a
  captured pointer transaction when its original target is unavailable.
- Direct children retain stable identities while resizing. Reconciliation reads
  the committed hierarchy. Removing a panel retires its weak reference. Drag
  layouts are retained by ordered panel IDs so a previously dragged composition
  can be restored after a conditional panel is removed and reinserted.
- Callbacks see the committed weights and run outside the layout's mutable
  borrow. A reentrant write supersedes an older pending commit notification.
  Release sends a layout commit only when the final weights differ from the last
  published commit.

## Collapse after a host resize

Shrinking the host can raise a panel's pixel minimum enough that the constraint
solver collapses it. The layout commit records the previous expanded weight in
this case, using the same rule as pointer, keyboard and imperative updates.
Initial registration uses provisional weights until measurement, so those
weights cannot supply a previous expanded size.

The pinned Chromium fixture starts at 30%, shrinks the pane span from 500 px to
160 px with a 100 px minimum, then grows back to 500 px. The panel stays
collapsed until Enter restores 30%. The prior native measurement path skipped
the expansion history and reopened at 20%, the new minimum. The
failed-first regression covers both axes, the retained splitter reading, and
one change/commit pair per actual layout change.

## Verification

The oracle uses `react-resizable-panels 4.5.8` from the
[pinned shadcn lockfile](https://github.com/shadcn-ui/ui/blob/24a16429815cc4d691f38b49d0f4ffc11a9daef4/pnpm-lock.yaml).
Its license is included with installed source. The reference dependency is
isolated from the browser lock used for earlier components.

Run `npm ci --prefix reference/resizable-deps --legacy-peer-deps`, then
`node reference/capture-resizable.mjs`. Build the native example with
`cargo build --release --locked --features dx12 --example resizable`.
Run it with `SHADCN_CAPTURE=1`. Select the scene with `SHADCN_STYLE`,
`SHADCN_MODE`, `SHADCN_ORIENTATION`, `SHADCN_DIRECTION` and `SHADCN_EDGES`.
`python tools/compare_resizable.py` checks the reports and screenshots.
Add `--freeze` to archive them.

The 16-scene Windows DX12 comparison covers 248 states and 1,680 bounds. The
maximum geometry difference is 0.0094 logical pixels. The sampled line, focus
ring, grip and surfaces differ by at most one RGB channel level. The matrix
covers horizontal and vertical groups, RTL, implicit
edges around static content, constraint propagation, keyboard focus, drag
reversal, commit notifications, double-click reset, resizing the group,
imperative writes, disabling, and conditional panel restoration. A browser
measurement can round its available pane widths one pixel differently when a
pane is reinserted. The maximum difference in advertised limits is 0.029
percentage points. The native scenarios also exercise the splitter's semantic
value setter.
[Native and browser evidence](resizable-native.json)

## Directional drag cursors

The hover cursor describes the resize axis. The first movement that changes the
layout retains the axis cursor. A further axial move with a nonzero displacement
that produces the same layout points away from the blocked direction. Moving
only across the axis preserves that direction. When the layout moves again or
the pointer returns to the press coordinate, the axis cursor returns. Release
hands cursor resolution back to the hover hit test.

The earlier implementation published one cursor at drag start, while a raw
pointer observer separately updated the layout. The captured drag event now
uses the constrained solver result for both the layout and cursor, and submits
both in the same transaction. Physical placement determines the direction in
RTL. The original cursor may look identical on Windows because Chromium and
gfx_ui use the same directional system resource for each axis. The capture
compares the resolved cursor kind. [Chromium Windows cursor mapping](https://chromium.googlesource.com/chromium/src/+/a7cb7f564592f8d0c03a98ad0acf15109c062e76/ui/base/win/win_cursor_factory.cc#43)

Run `node reference/capture-resizable-cursor.mjs`, build the native `resizable`
example in Release with `dx12`, and set `SHADCN_RESIZABLE_CURSOR=1`. The sixteen
profiles use both palette modes and styles, horizontal and vertical groups,
RTL, and implicit edges. The real-window exercise verifies each resolved cursor
against the independent Chromium report. All 160 cursor states matched. The
same build passed the existing 248 layout and interaction states. Run
`python tools/compare_resizable_cursor.py --exe target/release/examples/resizable.exe`
after the cursor and layout captures to bind both sets of evidence.
[Cursor and regression measurements](screenshots/resizable-cursor-comparison.json)

## Keyboard defaults and parent scrolling

The focused separator owns the four arrows, Home and End while its group
is enabled. An arrow on the other axis or at a size limit still belongs to
the separator. Page Up, Page Down, Space and Shift+Space are available to
the containing viewport. A disabled group leaves all scroll keys available
and remains in the Tab order.

The former raw key callback consumed every scroll key and resized the panels
before later handlers could cancel it. The separator now uses the renderer's
keyboard default phase for resizing, collapse and F6 traversal. Calling
`prevent_keyboard_activation()` from an authored key handler skips that
default. The separate scroll route consumes only the enabled separator's
navigation keys.

Before the fix, cancelling End still changed the primary panel from 35% to
60% in the horizontal Nova fixture. Cancelling F6 still moved focus to the
second separator. The native comparison now checks both, cancellation of
Enter, the complete layout callback history, and which keys reach a parent
scroll handler. The browser comparison observes uncancelled keydown events
at the document. These checks measure key delivery independently of the
parent's scroll distance or animation.

A separate Windows check placed the horizontal splitter in a 160 px high
Scroll Area with 700 px of content. Chromium used the same viewport and
content heights around the pinned separator. With the splitter focused, Down, Page
Down, Page Up, Space and Shift+Space produced vertical offsets of 0, 140,
0, 140 and 0 px. With resizing disabled the offsets were 40, 180, 40, 180
and 40 px. Both implementations matched at every step and retained focus throughout.

## Windows desktop acceptance

The current Release renderer passed 32 DX12 windows across Nova and Vega in
both light and dark mode. The 296 layout states and 160 cursor states match
the pinned Chromium comparison. Across 2,016 rectangles, the maximum geometry
difference is 0.0094 logical px. All color samples from the 16 screenshot pairs
match exactly. The same binary verifies captured drags, direction changes at
constraints, keyboard resizing, collapse, double-click reset and native
splitter value updates.

After both sets of captures, run
`python tools/compare_resizable_cursor.py --exe <compiled executable> --freeze`
to refresh the Windows record and its focus screenshots. The comparison
samples pane and separator paint. It does not require identical text rasterization.

[Current Windows and Chromium evidence](screenshots/resizable-windows/evidence.json)

Physical touch, overlapping groups that resize simultaneously, native
double-click timing preferences, and non-Windows capture retain separate
verification needs. Set `coarse_pointer` explicitly to select the coarse hit
target on a host that supplies coarse pointer input.
