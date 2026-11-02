# Tooltip

Tooltip is an in-progress native translation of the immutable shadcn Base source and Base UI
1.6.0. This checkpoint implements **TooltipContent only**. Tooltip, TooltipTrigger and
TooltipProvider interactions are not implemented yet; browser-only transactions are reference
requirements, not evidence of native behavior. No legacy component or browser runtime is used.

## Native content and composition

TooltipContent owns a real native portal, an arbitrary retained body and a decorative 10px arrow.
It defaults to top/center with a 4px offset. Content uses the source foreground/background colors,
12px/16px inherited text, 12px horizontal and 6px vertical padding, 6px child gap, 320px maximum
width and 0.8 times the base radius. Its generic native focus target is not a Tab stop. The pinned
source does not assign role=tooltip or default expanded/has-popup/described-by metadata; the
native part must not invent those attributes or steal focus. The arrow is semantically excluded.

An authored native body represents the source child fragment. The default row/center/6px-gap
rules therefore also apply to that body, with explicit authored styles still able to override
them. An actual two-span browser fixture caught the previous missing 6px child gap before the fix.
Theme, anchor, viewport, position and direction changes retain the same body and its local state.
Invalid positions and foreign or retired owners are rejected before replacing working bindings.

## Shared anchored geometry

PopoverContent and TooltipContent share one retained AnchoredLayout. It owns measurement,
validated geometry, projected bounds and paint transforms; component-specific skin and arrow
paint remain in their native surfaces. It does not rebuild the body or shape text on pointer
movement. Logical DirectionProvider and inherited CSS layout direction are distinct source
inputs. Physical and logical side selection must not silently conflate them.

The pure translation of Floating UI 1.8 accepts actual arrow dimensions and integer positioner
client dimensions separately from its fractional measured box. Browser Math.round behavior fits
only the translated position to the current physical-pixel scale, including negative half ties;
content dimensions remain fractional. Core's read-only BuildContext/SceneCtx scale getter provides
the monitor scale, independently of a component's local affine transform. The original 3,888
zero-arrow cases and 10,368 independent visible-arrow cases match the pinned official middleware.

The source arrow is positioned against Positioner, not Popup's bordered client box. Native arrow
projection subtracts its measured child origin before applying the source position/rotation.
A failed-first real-world-bounds regression caught a 2px error with an authored 2px Popup border;
matching only middleware offsets or transform origins would not have detected that error. This
corrects the coordinate conversion rather than adding a border-specific offset or changing Taffy.

## Evidence

- tests/tooltip_content.rs exercises all 16 source layout scenes, live flipping, independent
  logical/layout directions, retained bodies, invalid rebinding, owner retirement and composition.
- src/tooltip/content/tests.rs compares actual world arrow bounds for six independent browser
  cases, with and without authored borders. The shared geometry tests cover both source oracles.
- Sixteen actual native windows and 16 pinned browser captures cover Nova/Vega, light/dark,
  logical LTR/RTL and CSS-flow LTR/RTL. 864 exposed boxes differ by at most 0.007812 logical px.
  All 288 decorative arrows remain absent from native semantics; five opaque center samples per
  arrow match source paint within 2 RGB units. This is not a claim of pixel-identical silhouettes.
- Seven actual Popover interaction sequences and 64 boxes still match after sharing geometry;
  maximum translation difference is 0.004883px. Its foreign/retired-owner regression fixes the
  earlier unguarded rebinding at the common owner seam.

Run cargo test --release --features dx12 -- --test-threads=1, build/run the tooltip_contents
example with SHADCN_CAPTURE=1 for all SHADCN_STYLE=nova/vega, SHADCN_MODE=light/dark,
SHADCN_RTL=0/1 and SHADCN_FLOW=ltr/rtl combinations, then tools/compare_tooltip_content.py.
This checkpoint passed all 355 Release checks, formatting and strict all-target Release Clippy.
The independent source fixtures come from node reference/capture-tooltips.mjs and
node reference/anchored-arrow-cases.mjs, using installed immutable official code.

## Required next work

Implement Root/Trigger/Provider from the actual source, including hover rest/close delays,
provider instant-open groups, focus/blur ordering, repeated same-value change proposals,
Escape/click suppression, disabled tooltip behavior distinct from a disabled trigger action,
controlled state, payload/handles, retained mounting and teardown. The captured four browser
transaction sequences are oracles for that work, not passing native acceptance. Broader content,
clipping, touch, cursor tracking, full motion/reduced-motion/DPR and raster comparisons also remain.
The full 64-component/387-export port, App migration and legacy retirement are still required.
