# Sheet

All eight pinned runtime exports have native implementations. The four directional
layouts passed the Windows desktop acceptance matrix.

## Native interface and ownership

`Sheet<P>` is a root alias over the existing native Base Dialog controller, matching the official
Sheet import of `@base-ui/react/dialog`. There is no legacy component dependency or second focus,
proposal, modal-scroll-lock, dismiss or mount controller. `SheetState`, `SheetContext`, Trigger,
Close and Description reuse those exact native primitive contracts. Trigger and Close accept
unstyled native buttons or the same one-root native render adapter as Dialog.
The root identifies itself as a Sheet before a trigger can bind. The
[action attributes](dialog.md#action-attributes) keep the Sheet slot names across
side changes, including the built-in close icon. The panel publishes `sheet-content`
and its live `data-side` value. Reconfiguring with a different source detaches the
old edge observer. Use `SheetDescription` for the `sheet-description` slot even
when composing outside a Sheet. See [structural attributes](dialog.md#structural-attributes).
The family name is independent of the active edge. Setting the presentation to
Right just to name the trigger made the first configuration appear to reuse an
existing Sheet and skipped its motion tracks. Only configuration installs the edge.
This also preserves the first mobile Sheet mount inside Sidebar.

Configure Root with theme, state, `SheetProps`, cancelable events and a typed body factory.
Side defaults to Right; `side_source` supports live Top/Right/Bottom/Left replacement without
rebuilding content. Changing/replacing that source retires old observers. Reconfiguration updates
chrome and the next mount factory while preserving the current body. Closing actually removes
its subtree; reopening creates fresh uncontrolled form state. Managed/controlled proposals,
errors, cancellation, weak same-window contexts and native focus policies follow Dialog.
Title validates its context before changing existing text or registrations.

`SheetContent<Body>` also supports independently authored content and explicit viewport/progress
sources for embedded hosts. Header and Footer are independent generic native containers, not
prepopulated templates. Title uses a native h2 association; Description registers its association
through the shared context. No heading, field or footer action is invented by the library.

## Geometry and motion invariants

The popup recipe is separate from the centered Dialog recipe. Left/Right use 75% viewport width,
full height and an inner edge border; at the actual 640px window breakpoint the maximum width is
384px in both styles. Top/Bottom use the full width, natural authored content height and their
inner edge border. Sheet has no Dialog padding, corner radius or centered scale. Header has
16px padding and a 2px Nova / 6px Vega gap; Footer has 16px padding, 8px gap and margin-top:auto.
Title is 16/24px in Nova and 14/20px in Vega, with weight 500. Close offsets are 12px / 16px.
The existing retained body host receives the available height, so auto Footer placement follows
actual remaining space rather than a fixed offset or a placeholder spacer.

Three retained gfx_motion bindings share the window's frame clock. Panel opacity and
40px edge translation each run for 200ms. Backdrop opacity runs for 150ms. All three use
the installed Tailwind cubic-bezier(.4,0,.2,1). The generic CSS transition adapter retargets
each from its displayed value and applies its own reversal shortening factor.

The previous Sheet path restarted full keyframes on each target change. At 50ms into opening,
closing reset panel and backdrop progress from (0.236587, 0.457252) to (1, 1). The revised
bindings keep those displayed values. With the same input, Chromium shortens the panel exit to
47.317ms and the backdrop exit to 68.588ms. Completion of both panel properties controls
subtree removal. A retained exit lets the backdrop finish, and physical removal cancels the
remaining motion. Instant motion advances the existing lifecycle to its endpoint.

Changing the side updates the layout anchor immediately. On entry the translation still moves
toward zero, so the retained vector keeps its original direction. On exit the new edge changes
the translation target and that binding starts from the displayed vector. Both opacity bindings
continue on their existing playheads. The old scalar projection multiplied the displayed
opacity by the latest edge, rotating the translation immediately. The rooted Sheet now projects
the vector independently. Standalone SheetContent still uses its caller-owned progress to
place the panel along its selected edge.

## Actual acceptance evidence

`examples/sheets.rs` and its scenario run real native windows, not browser content. The pinned
browser scene installs the official source through the existing immutable style transform.
The browser reversal fixture pauses and seeks the actual opacity and translation transitions
at exact times. It verifies both styles and all four directions, including repeated retargeting
and panel-driven removal while the backdrop is paused. Native Release tests seek the retained
Motion bindings at the same times and compare paint values and shortened durations. They also
verify the panel completion with an in-progress backdrop and the instant-motion endpoint.
The additional browser matrix checks 32 side changes across both recipes, four edge pairs,
two window widths and both directions of motion. The native regression compares the retained
panel's actual headless geometry after changing the layout anchor. It also verifies that the
exit waits for translation when opacity finishes first.

Nova/Vega x Light/Dark x four edges x wide/narrow gives **32 native windows**. Actual input
checks initial focus, a four-control Tab cycle, text editing, Escape/Close restoration, physical
unmount, fresh input identity/default value, and proposal order. Automation waits on the real
open-completion callback before clicking a moving target; it does not wait for a blinking
editor caret to become globally idle. Browser Tab observations wait for the primitive's focus
guard to complete its native browser focus handoff.

Run:

```text
cargo test --release --features dx12 -- --test-threads=1
cargo build --release --features dx12 --example sheets
node reference/generate.mjs
node reference/capture-sheets.mjs
python tools/compare_sheets.py docs/screenshots
```

Set SHADCN_CAPTURE=1, SHADCN_STYLE=nova/vega, SHADCN_MODE=light/dark, SHADCN_SIDE=top/right/bottom/left,
and optionally SHADCN_NARROW=1 for each native capture. Default is 960x720; narrow is 480x720.
The standalone semantic tests also cover 639/640px, live sides/themes, source replacement,
controlled/canceled proposals, cross-window rejection, lifetime and paint-only motion.

The saved native/browser evidence compares **352 actual boxes with maximum difference 0px**,
64 backdrop/popup samples and 224 shadow-profile samples within 2 RGB units, and 128 actual text/close-icon ink checks. These
checks do not assert identical text antialiasing. The browser reference explicitly applies its
custom properties to the portal's actual document ancestor; main-only theme declarations would
leave portaled popup colors unset and produce invalid comparison evidence.

![Native Sheet](screenshots/native-sheets-nova-light-right.png)

![Pinned official Sheet](screenshots/browser-sheets-nova-light-right.png)

Release verification passes all **282 tests**, formatting and strict all-target release Clippy.
The shared-host refactor was additionally exercised through eight existing real Dialog windows;
all 72 Dialog boxes still match their pinned browser reference within 0.019 logical pixels.

## Complete popup shadow recipe

The popup supplies both CSS layers in front-to-back order: (0 10px 15px -3px) and
(0 4px 6px -4px), each black/10. CSS blur radii map to Gaussian sigma 7.5px and 3px.
Core paints them back-to-front with independent geometry/color and an outer knockout. The
single-layer limitation is fixed at the primitive, without a second layout or hit-test surface.
Palette/side changes publish a retained list; viewport and animation progress are not dependencies
of that list, so a fade/resize does not allocate a new shadow Vec each frame. Dialog retains its
single foreground/10 hard ring through the same primitive.

The added actual-image regression first failed 7 RGB units below the Top popup with the old
single-layer native capture. Its seven distances now pass for every edge, style, mode and width:
224 shadow-profile samples in total, with unchanged popup/part geometry. Core separately tests
colored layer order, transparent interiors and disjoint opacity extents, including actual GPU
captures at 1x/1.25x/2x DPI. A failed-first Core regression also fixes clear_shadow not requesting a
frame; clearing/replacing/removing a source now retires all scalar/list observers correctly.

Trigger popup kind, expanded state and the mounted popup relationship share the native
Dialog controller. The [trigger accessibility comparison](dialog.md#trigger-accessibility)
records the Chromium and DX12 checks for this component.

## Windows desktop acceptance

The current locked DX12 build completed 32 real windows at widths of 480 and
960 logical pixels. All 352 measured part rectangles and 64 surface samples
match Chromium exactly. The largest difference across 224 shadow samples is
one RGB unit. All 128 text and close-icon ink checks pass. Each native scene
also verifies the initial input focus, Tab cycle, editing, Escape and Cancel
dismissal, return focus and freshly mounted input on reopening.

The refreshed Chromium reference passed eight panel/backdrop reversal profiles
and 32 live side changes. The native Release suite checks the corresponding
retained geometry, motion completion and side-source replacement through the
shared Dialog controller. All six Sheet tests passed in the 1,821-test
locked Release suite. Formatting and strict all-target Release Clippy passed.

[Current evidence](screenshots/sheet-windows/evidence.json) ·
[Native narrow Sheet](screenshots/sheet-windows/native-sheets-vega-dark-right-narrow.png) ·
[Chromium narrow Sheet](screenshots/sheet-windows/browser-sheets-vega-dark-right-narrow.png)

## Further parity coverage

More nested and nonmodal focus interactions, additional trigger relationships,
pre-root handles, arbitrary render roots and rich inline composition remain open.
The shared Dialog coverage limits also apply. Variable-font optical sizing,
other operating systems and full text raster comparisons retain separate
verification needs.
