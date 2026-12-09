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
provider. Horizontal margin-inline-start resolves from the thumb's CSS direction, independently
of the viewport and either nonvisual direction value.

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

## Authored scrollbar and thumb CSS direction

An exported rail defaults to its viewport's CSS direction. A caller may override it
with the native `layout_direction` property, including a live binding. The rail's own
direction resolves the physical position of its inline insets. Its thumb follows that
direction by default and can override it through `thumb_mut().layout_direction(...)`.
The thumb's actual layout direction selects the physical edge that supplies the
inline-start margin. The source doubles that margin for its horizontal sizing,
translation, track click, and drag calculations.

The native skin previously used the viewport's direction for the rail inset and
the thumb's margin lookup. An authored RTL rail in an LTR viewport then left the
10 px corner reservation on the wrong side. With 5 px left and 16 px right thumb
margins, Chromium uses the 16 px edge for an RTL thumb and measures it at about
134.86 px. An LTR thumb on the same RTL rail uses 5 px and measures about 149.41 px.
The failed-first native regression placed the rail at relative x=1. Chromium places
the rail at x=11.

The skin now reads the track and thumb directions from their measured native
layout nodes. The track's direction updates its inset bindings and the default
thumb style. Taffy positions the flex child within the resulting track.
Scroll direction, edge flags and the input provider keep the existing independent
contracts.

The Windows DX12 matrix records 16 new windows and 112 states across Nova and Vega
in light and dark mode. Both viewport directions are exercised with inherited and
explicit thumb directions. Rail changes keep the signed viewport offset, and actual
track clicks and thumb drags use the current physical margins. All states match
Chromium within the 0.025 CSS px geometry tolerance. The largest box difference
is 0.00731 CSS px. Signed offsets and the sampled center pixel of each thumb match
exactly. The 32 original direction windows also match in all 352 states.
[Authored rail captures and measured states](screenshots/scroll-area-rail-css/evidence.json)

![Native RTL rail on an LTR viewport](screenshots/scroll-area-rail-css/native-nova-light-rtl-rail.png)
![Chromium RTL rail on an LTR viewport](screenshots/scroll-area-rail-css/browser-nova-light-rtl-rail.png)

```powershell
node reference/capture-scroll-area-rail-css.mjs
cargo build --release --locked --features dx12 --example scroll_area_direction
$env:SHADCN_CAPTURE = "1"
foreach ($style in "nova", "vega") {
    foreach ($mode in "light", "dark") {
        foreach ($direction in "ltr", "rtl") {
            foreach ($thumb in "inherited", "authored") {
                $env:SHADCN_STYLE = $style
                $env:SHADCN_MODE = $mode
                $env:SHADCN_DIRECTION_CASE = "$direction-$direction-$direction"
                $env:SHADCN_RAIL_CSS_CASE = $thumb
                & ./target/release/examples/scroll_area_direction.exe
            }
        }
    }
}
python tools/compare_scroll_areas.py artifacts/scroll-area-rail-css-browser.json
```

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

The CSS-RTL light pair below predates the native viewport text-style binding. It illustrates
how the body box could already agree while its text started on the wrong side. The dark CSS-LTR
pair shows the original matching case. See [Scroll Area paragraph direction](scroll-area-text-direction.md)
for the current text captures and [Scroll Area](scroll-area.md) for the full acceptance checklist.

![Native CSS RTL, viewport LTR, rail RTL](screenshots/scroll-area-direction-native-nova-light.png)
![Official CSS RTL, viewport LTR, rail RTL](screenshots/scroll-area-direction-browser-nova-light.png)
![Native CSS LTR, viewport RTL, rail LTR](screenshots/scroll-area-direction-native-nova-dark.png)
![Official CSS LTR, viewport RTL, rail LTR](screenshots/scroll-area-direction-browser-nova-dark.png)
