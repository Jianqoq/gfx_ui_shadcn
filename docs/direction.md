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

The registry is window/tree-local and its memberships are weak. It resolves the nearest logical ancestor, including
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

Accordion's Root dir and owned descendant layout integration use this context; see
[Accordion direction](accordion.md#direction-and-native-retirement). Pinned Base UI 1.6.0
uses ordinary Tab order even with horizontal orientation.


Direction's logical-context implementation now lives in the internal typed scoped module, also
used by native TooltipProvider. Each value type has a separate window registry, so group and
direction scopes cannot shadow one another. Existing direction readings retain the same alias,
logical-ancestry, revision-caching and retirement behavior; source updates do not rebuild content.
Shared regressions exercise type isolation, independent windows, replacement and owner teardown.



## Multiple roots without a layout container

DirectionScope is the native assembly equivalent of a Provider around a React fragment.
It shares one source across several explicitly selected composition roots. It adds no native
layout, paint, hit or semantic node and never changes the caller's child order or style.

    let scope = DirectionScope::new(ctx, lifetime_owner)?;
    scope.configure(ctx, Some(&direction))?;
    scope.add_root(ctx, first)?;
    scope.add_root(ctx, second)?;
    // Retain scope with the widget; prepare before layout.
    scope.prepare(ctx)?;

Roots in one scope must be disjoint. Repeatedly adding the same root is idempotent.
Reparenting that makes roots overlap fails preparation before rebinding consumers.
A root's logical descendants, including portals, inherit that scope. The lifetime owner
does not supply context unless it is separately selected; it need not be an ancestor.

Use scope.nested(ctx, owner) to declare explicit nesting for shared physical roots.
The nested scope defaults to LTR independently. Unrelated scopes cannot claim the same root.
An ordinary DirectionProvider on a selected root is inside the fragment and remains nearer.
Nested scopes own their own lifetime/source and retain only parent ordering metadata;
removing a parent owner cannot keep its input alive or retire an independently owned child scope.

Removing a root immediately prepares the nearest remaining context. Dropping the Rust scope
invalidates its memberships and restores surrounding contexts on the next preparation.
Removing its native owner retires the input and all root memberships immediately, even if
application code retains the scope. Native window teardown also retires retained handles.

The shared registry now installs one cleanup lease per native owner/value type and indexes
only current provider/reading/scope memberships. Previously each temporary handle installed
another native callback: a failed-first 200-cycle test grew registry weak references from
3 to 603. This is a lifecycle root-cause fix, not a capped cache or deferred garbage collector.
The handle and forest churn tests assert stable strong/weak ownership plus released memberships.

Stable preparation compares the tree/revision key. Root validation runs only after structural
or membership changes. A direction publication flows through one owned source subscription
and the retained consumer bindings; it does not walk the tree or request layout.

The eight public tests in tests/direction_roots.rs cover parallel roots, default resets,
same-root nesting, aliases, live source replacement, removal, cross-window rejection, retained
window teardown, independent nested owners and invalid reparenting. Shared tests cover repeated
provider/reading creation and repeated forest membership changes without cleanup accumulation.

The existing real-window scene also supports SHADCN_DIRECTION_FRAGMENT=1. Its pinned browser
counterpart uses an actual Provider fragment inside the caller's section; the native scene
selects the five child roots without including that section. Both use the same independent
keyboard assertions, nested defaults, sibling/portal probes and layout comparator.
Run node reference/capture-directions.mjs --fragment and tools/compare_directions.py --fragment.



A further failed-first regression covers reading-only owner retirement. Removing one consumer
used to resolve the entire registry immediately, repeating unrelated ancestry work for every
removed row. Cleanup now reports whether a provider/scope was actually retired. Consumer-only
retirement invalidates the next preparation but cannot change any surviving reading's provider;
provider/scope retirement still restores affected context immediately. Empty owner cleanup
schedules no context work. This fixes teardown scheduling at its shared source rather than
introducing a timer or delaying provider removal.

The measured CLDR generator scripts are now byte-pinned in Git just like their other oracle
inputs. The existing source-integrity test failed against the old attributes and passes with
the corrected attributes. No reference values or assertions were regenerated or weakened.



## Verified multi-root checkpoint

The final immutable Git dependency graph passes 1,342 Release tests across 128 suites,
including the independent source-installed consumer; five original ignores are unchanged.
All 728 library tests pass, including the three cleanup regressions. Eight public forest tests
and the eight existing Direction tests pass. Documentation tests (zero cases), formatting,
strict all-target workspace Release Clippy, 53 evidence-tool tests and eight reference-integrity
tests pass. The pinned official surface remains 64 components and 387 runtime exports.

Eight fresh OS windows cover the original single-root and new fragment scenes in all four
Nova/Vega and Light/Dark profiles. Each scene retains 120 matching source/native boxes within
0.002930px and all 16 keyboard/selection outcomes. The report binds 1,954 frozen verification
inputs, the actual executable, captures and validation log hashes:
[Direction roots evidence](screenshots/direction-roots-native.json).

No SDK/dependency change or App version-lock update is required by this feature. The candidate
continues pinning renderer ae3bc25dac9462182c1ce4f672f3e9c0a9a7f55f; adoption remains HOLD.
At that checkpoint, the inventory had five fully verified entries. Typography and the
component-specific integration gates were still open.

## Navigation Menu consumer

Navigation Menu reads the nearest direction independently at each list, vertical trigger
and popup panel. The visible Content subtree is mounted inside the shared Positioner,
so it subscribes to its authored item's live direction. This inherited default is
lower priority than explicit aliases and DirectionScope roots at the panel, with
ordinary nearest-scope behavior for descendants. The provider and its subscription
retire with the panel. See [the keyboard checks](navigation-menu.md#nested-direction-providers).

## Verified public Direction exports

Both pinned shadcn exports are verified. The provider supplies only context, and the reading
resolves the nearest value or LTR. Live replacement preserves the existing root and children.
The programmatic update, reentrant retirement and reparenting regressions exercise the same
registry used by the real windows. An independent Cargo consumer installs only the Direction
component, compiles the copied sources with warnings denied, and exercises same-root nesting,
the default reset and live source changes without mounting dependent controls.

Fresh Chromium and native DX12 runs cover single-root and fragment scopes in all four
Nova/Vega Light/Dark combinations. The two scenes match 240 boxes with a maximum
difference of 0.00292969 logical pixels and 32 keyboard transitions and selection outcomes.
Manual comparison checked the context values, unchanged control placement and live portal
label in the rendered windows. The grayscale/native and browser text rendering differences
stay tracked under the components that own those glyphs. The provider adds no paint of its own.

Dependency versions and App acceptance stay on their existing revisions.
