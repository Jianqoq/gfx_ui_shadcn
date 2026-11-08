# Progress native property transitions

Progress remains in_progress. This checkpoint adds the pinned Indicator transition-all behavior
for the native properties supported by the new surface adapter, keeping the original raw values,
parts, data attributes and consumer styling. Root, Label, Value and Track gain no invented transition.

## Root cause and implementation

Binding only the generated fill to an animated progress value would lose the source contract when
a consumer overrides its width or another property. The Indicator instead enables the native
surface's automatic declaration transitions once during construction. It observes the actual
primitive values after consumer overrides, without rebinding them or replacing their nodes.

The stable per-root/per-part theme facade now forwards MotionPolicy as well as tokens/style.
Live instant mode cancels presentation and uses the latest authored value. Reenabling animation
starts at that displayed endpoint. A consumer can explicitly disable or replace the primitive's
transition descriptor; reconfiguring Progress does not reinstall defaults over that choice.

Execution uses only the existing gfx_ui::motion / gfx_motion window clock. Width/layout changes
update the real layout; solid color, radius, opacity and backdrop updates remain paint-only.
Native border widths share their presented values between layout and actual rendering. An actual
window regression caught the previous mismatch: at 0ms the layout held 2px but paint used 6px.

Progress surfaces also enable native subtree opacity, as their source divs do. A native-window
comparison caught the missing group: the sampled color was correct, but its alpha was ignored.
This is initialized once and preserves a consumer's later grouping override. Theme colors select
premultiplied OKLab, while ordinary caller RGB declarations retain premultiplied sRGB; the frozen
browser distinguishes those two interpolation contracts.

## Independent evidence

Two initial Release regressions failed on the unmodified component: a controlled fill jumped
120px to 240px, and a consumer-owned width jumped 60px to 180px before the next Motion frame.
Both pass with the native adapter. The browser oracle uses the untouched pinned wrapper and Base
UI, pauses actual CSS transitions and records 0, 37.5, 75, 112.5 and 150ms in Nova/Vega and light/dark.

The native scene seeks the real owner-scoped Motion bindings at those times. It introduces no
sleep, alternate clock or production test hook. It covers source fill and consumer width, solid
color, border width, corner radius and opacity in both legacy RGB and modern color syntax,
retaining root identities and immediate raw aria values throughout. Geometry, actual border/fill pixels and source hashes are checked separately.

## Remaining full-port gates

This is not a claim that arbitrary CSS transition-all or Progress as a whole is complete.
The native schema covers 37 existing properties; shadows, rings, transforms and inherited text
styles still need equivalent source transitions. Mixed nonzero pixel/percentage transitions remain
discrete at the unmodified official TaffyTree calc boundary; no stale-layout compensation is kept.
Full Intl, overlapping paint/hit order, platform AT and DPR/raster acceptance also remain open.

App main/manifests and its three locks stay unchanged under the latest App HOLD. The full registry
remains 64 components / five verified.

## Final candidate validation

The exact Git renderer is e4463f6d394f98db6dd366fdf0285e6641169287
(codex/native-style-transitions); Tileink stays 3691b054d103f4e7f2e57ea114cb92a2a50f7733.
No local path patch remains. This component workspace passes 1,235 Release tests in 118
library/integration suites with five original ignores, its compiled/running copied-source consumer,
formatting, strict workspace/all-target Release Clippy, documentation tests (zero cases) and 23
evidence-tool tests.

Eight actual final-Git DX12 windows pass. The five-time animation matrix matches 180 boxes within
0.010621px and 540 solid/edge samples exactly. The existing border matrix also matches 120 boxes
and 120 color samples exactly after its normal animations settle. Its endpoint-only semantic test
explicitly selects Instant, while the separate animation tests retain the real default policy.
New captures use their own names and preserve the earlier published evidence.
Source, executable, browser and capture hashes are in screenshots/progress-transition-native.json.
