# Native direction context

The pinned shadcn `direction.tsx` re-exports Base UI 1.6.0's `DirectionProvider` and
`useDirection`. The provider defaults to `ltr`, supplies a React context, and creates no DOM
node or `dir` attribute. The hook returns the closest context or `ltr` when no provider exists.
An inner provider with an omitted direction resets to LTR; it does not inherit RTL.

## Native interface and invariants

`DirectionProvider<W>` aliases the supplied native composition root. It does not add another
layout/paint/hit/semantic root or change its style. Configure it with an optional
`StateCell<Direction>`; omitting that source selects LTR. Reconfiguration releases the old source.
`use_direction(ctx, owner)` returns an owned `DirectionReading`. Native component authors retain
that handle, call `prepare(ctx)` before layout, and bind its `source()` to their behavior.

The registry is window/tree-local and weak. It resolves the nearest logical ancestor, including
the root itself, independently of portal painting layers. Multiple provider aliases can share
one physical root: the inner provider is built first and remains the nearest scope. Multiple
readings on one owner have independent leases. Reparenting changes their nearest provider;
sibling scopes do not leak. Removing the owner, dropping the reading, or tearing down the window
retires subscriptions even if application code retains a source/handle. Other windows are rejected.

Topology/membership changes invalidate ancestry resolution. Stable frames and ordinary pixel
resizes reuse that resolution. Direction publications go straight through the retained source
subscriptions; they do not walk the tree, remount children, or alter Taffy geometry.

A failed-first regression exposed observer retirement during a cached publication batch. One
reading's observer could drop another reading, after which the old batch resubscribed the retired
handle. A membership change now stops that batch and leaves the next invalidated preparation to
resolve the new topology. This fixes subscription ownership at the source, without deferring
ordinary direction changes or suppressing application observers.

A second failed-first regression catches programmatic context updates that changed the stored
value but did not schedule native preparation when no paint property was directly bound. Each
changed live reading now requests its owning native redraw; equal publications remain idle. This
fixes hook invalidation rather than relying on a mouse/keyboard event to refresh the UI.

## Existing native consumers

RadioGroup and ToggleGroup now inherit this context when their state has no explicit `direction`
source. Explicit sources remain an independent native override. The old boolean direction field
has been removed; there is no compatibility shim or second direction controller.

Base direction affects keyboard behavior, not CSS layout direction. ToggleGroup's separately
owned `layout_direction` supplies the native equivalent of an authored CSS `dir` declaration.
A failed-first public regression catches provider-only RTL incorrectly reversing the visual row.
The fix separates the behavior source from the visual declaration. Existing explicit-RTL examples
set both declarations, matching their actual browser fixtures.

## Authored native layout direction

`layout_direction::LayoutDirectionProvider<W>` represents an explicit inline layout
direction. It aliases the actual root and supports fixed and live values. Translated
parts resolve the closest declaration, including a declaration on the same root.
`use_layout_direction` exposes that scoped value as an optional reading. As with the
keyboard hook, native component authors retain the reading and prepare it before layout.
When no declaration is present, the reading publishes `None`.

This is independent of the Base UI direction registry. Card uses the layout source for
Taffy grid and row direction and for the default start alignment of its text.
The [Card direction scene](card.md#inline-layout-direction) covers a nested scope, runtime
changes, reparenting and source retirement.

## Evidence and reproduction

- `tests/direction.rs`: eight semantic/lifecycle regressions cover default/nested/sibling/portal
  inheritance, source replacement, reparenting, same-root aliases, dropped/removed/window-retired
  owners, foreign-window rejection, no-remount/visual separation, reentrant retirement,
  actual owned-subtree teardown without a transient default publication, and programmatic
  redraw/equal-value idleness.
- `examples/directions.rs` runs real keyboard input against both consumer families, before and
  after live direction changes. The default nested provider and a sibling remain independent.
- `reference/directions.tsx` imports the actual pinned installed components. Its provider-only
  context has no authored CSS direction; the caller-authored portal row has matching extents.
- Four actual windows per implementation cover Nova/Vega and Light/Dark. Both initial RTL and
  switched LTR images are retained. The source/native scenarios assert the same 16 keyboard
  transitions, and `tools/compare_directions.py` checks all 120 identified boxes. Maximum
  measured geometry delta is 0.00292969 logical pixels, without layout/font offsets.

```powershell
cargo test --release --features dx12 --test direction
node reference/capture-directions.mjs
$env:SHADCN_CAPTURE = '1'
# Run each combination: SHADCN_STYLE=nova/vega and SHADCN_MODE=light/dark.
cargo run --release --features dx12 --example directions
python tools/compare_directions.py
```

The entry remains `in_progress`: its current native interface aliases one caller-supplied
composition root; it is not a general multi-root React fragment interface. The existing Accordion
still needs its source-specific Root `dir`, horizontal focus and descendant layout integration. Other pending component families must consume the same context seam as their
native implementations are added. This checkpoint does not verify those pending families, the full registry, or the App migration.


Direction's logical-context implementation now lives in the internal typed scoped module, also
used by native TooltipProvider. Each value type has a separate window registry, so group and
direction scopes cannot shadow one another. Existing direction readings retain the same alias,
logical-ancestry, revision-caching and retirement behavior; source updates do not rebuild content.
Shared regressions exercise type isolation, independent windows, replacement and owner teardown.
