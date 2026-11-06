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
  The pointer observer is active only during a live drag. The one-pixel
  separator and its pointer hit area are independent.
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

Physical touch, overlapping groups that resize simultaneously, directional
cursor variants at constraints, native double-click timing preferences, and
non-Windows capture remain open parity items. Set `coarse_pointer` explicitly
to select the coarse hit target on a host that supplies coarse pointer input.
