# Scroll Area direction semantics

The pinned source has separate coordinate and behavior rules. Scroll Area keeps them separate;
nonvisual DirectionProvider does not set CSS-like content flow, and a CSS direction property does
not create a DirectionProvider. This fixes a root cause rather than compensating for layout output.

## Coordinates and ownership

`ScrollAreaProps.direction` and `direction_source` describe the viewport's CSS coordinate system.
They select logical rail/corner placement and content translation. Public controller offsets remain
positive distance from inline start. Internal horizontal pointer coordinates use the equivalent
signed CSS scrollLeft: positive for LTR and negative for RTL. Snapshot.direction remains the CSS
value, and snapshot.overflow_distances describes those positive inline distances.

The viewport separately owns a `use_direction` reading. Its current logical DirectionProvider,
including the default LTR provider value, controls source overflow-start/end state and horizontal
thumb-transform clamping. `context().overflow_state()` and emitted data attributes use this rule.
A mismatched CSS/provider pair can therefore report start=false/end=true in the middle of the
physical scroll range. That is observed source behavior and is not normalized away.

Each ScrollBar has its own owner-scoped direction reading. A nested provider around an exported
bar changes track-click/wheel behavior independently of the viewport's provider. The root's thumb
drag adds physical displacement to signed scrollLeft and does not invert displacement using either
provider. Horizontal margin-inline-start is still resolved from CSS flow, matching source computed
style rather than a nonvisual direction value.

Track ratios remain unclamped until the viewport applies its actual CSS bounds. The source track
handler conditionally chooses the RTL target sign from current scrollLeft; a context-mismatched
track can produce a valid negative target. Early positive clamping had silently discarded this
movement. Rail wheels likewise use their own provider's bounds and preserve source preventDefault
policy even when the viewport clamps the assigned target.

A live CSS direction change preserves the previous signed coordinate and clamps it to the new
range. Flipping LTR/RTL from a nonzero horizontal position therefore resets horizontal position to
zero while retaining vertical position. CSS input is committed at the normal fallible configuration
or preparation barrier. Subscription callbacks do not swallow activity/controller errors. Changing
only a nonvisual provider does not move the content or recreate its identity.

Direction readings are constructed with their actual viewport/bar owner and prepared against the
current logical hierarchy. Reparenting releases the old provider input. Reconfiguring styling does
not replace these construction-time scopes, and node retirement cancels them. Stable preparation
uses the shared scope registry's revision cache; no per-frame full-tree scan, reshaping, child
remount or alternate layout engine is added.

## Evidence

The failed-first public regressions in `tests/scroll_area_direction.rs` exercise default context
versus CSS RTL, live provider changes without content motion, reparenting/configuration replacement,
and the CSS-direction coordinate clamp. The track regression in `src/scroll_area/bar/tests.rs`
uses the independent official browser capture: the source moves 121px where early native clamping
had left zero. The CSS-flip regression separately observed (60,25) instead of the source's (0,25).

`reference/capture-scroll-area-direction.mjs` runs the actual installed pinned components with
independent CSS, viewport-provider and scrollbar-provider direction. Nova/Vega light/dark and the
eight direction combinations produce 32 scenes / 352 states. Actions include programmatic scroll,
provider flip/reset, track click, wheel, captured thumb drag, empty-position CSS flip and scrolled
CSS flip. A real scroll event explicitly refreshes the official measurement cache in this isolated
direction matrix; the older default/style/composition oracles remain unchanged and still expose
that separate source measurement-timing gate.

The recorder disables live refresh before opening the scene. Regenerating an identical module in
a watched Vite server can reload the page and reset a valid negative scroll offset to zero. The
recorder also rejects an unexpected main-frame navigation before replacing the reference fixture.

`examples/scroll_area_direction.rs` and its capture module repeat the actions in actual native
windows. The comparator checks raw/inline offsets, overflow flags, track/thumb boxes and content
boxes with the existing browser quantization tolerance. Its renderer-independent state comparison
does not establish arbitrary inherited typography, raster, focus, transition or complete Scroll
Area fidelity. Those gates remain in [the main checkpoint](scroll-area.md).

```shell
node --test reference/scroll-area-direction-recorder.test.mjs
node reference/capture-scroll-area-direction.mjs
cargo build --release --locked --features dx12 --example scroll_area_direction
# SHADCN_CAPTURE=1; SHADCN_STYLE=nova|vega; SHADCN_MODE=light|dark;
# SHADCN_DIRECTION_CASE=rtl-ltr-rtl (CSS, viewport context, bar context)
# Each of the three values can independently be ltr or rtl.
# Run all eight direction combinations for each style/mode.
python tools/compare_scroll_areas.py tests/fixtures/scroll-area-direction-browser.json
```

## Recorded checkpoint

The final direction matrix has **0 differences across 32 scenes / 352 states**. The full release
suite passed 681 tests with the existing three ignores; formatting and strict all-target/workspace
Clippy passed. Repeating the previous native matrices retained their exact difference lists:
default 52, styled 60, composition 60 and activity 0. No old oracle, comparator tolerance or
acceptance exception was changed.

Manual raster review is separate. In the CSS-RTL light capture below, the native typed Text body
is left-aligned while the official body inherits RTL inline alignment. Its outer body box still
matches. This concrete inherited-content typography difference remains unresolved and must not be
hidden by the passing coordinate/state matrix. The dark CSS-LTR pair isolates the matching behavior
case. Scroll Area remains in_progress, not source-installable or fully verified.

![Native CSS RTL, viewport LTR, rail RTL](screenshots/scroll-area-direction-native-nova-light.png)
![Official CSS RTL, viewport LTR, rail RTL](screenshots/scroll-area-direction-browser-nova-light.png)
![Native CSS LTR, viewport RTL, rail LTR](screenshots/scroll-area-direction-native-nova-dark.png)
![Official CSS LTR, viewport RTL, rail LTR](screenshots/scroll-area-direction-browser-nova-dark.png)
