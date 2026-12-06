# Native component motion integration

The shadcn port owns component semantics and pinned CSS motion parameters. It does not
read or use the retired gfx_components implementation. The independent Motion work owns
`gfx_motion`, Core animation execution and frame integration. No Core source files are
being modified in the Motion worktree by the Slider acceptance work. Shared input changes are
published separately and consumed through an ordinary Git revision.

The dependency direction can remain `gfx_ui -> gfx_motion`; the independent motion crate
must not depend on UI or OS types. A `Motion<W>` adapter belongs in the UI layer. Do not
introduce a `#[motion]` attribute. Native nodes retain identity and window-local ownership.
The exact published Core revision is declared in `Cargo.toml`; no local path override is
required. Core depends on a separately pinned, independent `gfx_motion` repository.

Required integration semantics:

- One window frame clock, shared across components and paint; no per-component timers.
- Numeric, color, ring and shadow interpolation. Preserve Core/Tileink color composition
  and text sampling; do not introduce additional smoothing or offscreen text resampling.
- Exact pinned duration/easing parameters, including 150ms `cubic-bezier(.4,0,.2,1)` for
  Slider color/shadow transitions. Interrupted transitions start from the displayed value.
- Instant mode and global reduced-motion policy; cancellation on reconfiguration, unmount
  and window retirement. Copied stale callbacks must not wake or mutate retired owners.
- Paint-only transitions must not dirty layout, reconstruct nodes or reload source data.
- Completion must participate in native automation's idle barrier so reference captures
  wait for actual presented completion rather than arbitrary delays.

Slider currently uses existing `DynChildren.foreground_children` for planned paint/hit
stacking. That API preserves layout, semantic and Tab order and requires no Core change.
Its source of truth is actual official source captures, including nested-input focus
behavior; do not add a keyboard ring absent from the pinned wrapper's actual rendering.

The port uses `G:/Code/northstar-trading-app/target` for Cargo acceptance. Concurrent
Motion builds should use a separate target directory to avoid shared Cargo artifact locks.


## Motion driver migration

All animation execution now uses `gfx_ui::motion` and its `binding` API, backed by the
independent `gfx_motion` crate. This replaces the retired Core animation module in shared
transitions, decorative cycles and Dialog/Accordion retained exits. `Theme.motion` uses
`MotionPolicy`; owner-scoped `NumberMotion` controls reuse one binding and submit commands
to the native window frame phase. No component clock or alternate easing solver remains.

Authored CSS curves are explicit `Ease::CubicBezier` values. Tailwind's standard curve is
(.4,0,.2,1); CSS ease is (.25,.1,.25,1); Accordion uses (0,0,.58,1). The shared transition
adapter retains CSS reversal shortening, displayed-value retargeting and premultiplied
OKLab interpolation. Sheet applies that adapter to opacity, translation and backdrop bindings.
A side change during exit retargets the translation vector while both opacity tracks continue,
and popup completion follows the later of the two panel properties. Repeating cycles stop with visibility/reduced-motion policy, reconfigure without allocating another
binding, and retire with the real owner. Dialog/Accordion completion remains isolated to
the accepted transition and participates in the same presented-completion/idle barrier.

Reactive animated targets commit at the native Motion update boundary. An intermediate
style write that returns to the installed target before that boundary leaves its playhead
and reversal history intact. This fixes Toggle re-enabling in the same batch restarting a
150 ms focus shadow with a 114.5 ms duration. Instant policies still publish synchronously
and retire the replaced native track even if animated policy resumes before sampling.

Toggle and ToggleGroupItem project CSS paint changes through independent property targets.
The ring and outline layers share one box-shadow transition, whose spread and alpha are sampled
together. A Space activation can retarget fill while the focus shadow keeps its original
playhead. Border-box knockout shadows paint directly on the retained surface and participate
in the same opacity group as the fill, border and text. Focus motion publishes paint changes
without updating Taffy geometry. See [the Chromium comparison](parity.md#toggle-focus-shadow-motion).

Live Nova ToggleGroup configuration also assigns Motion tracks to each affected item layout
property. Heights and minimum widths share the same size target, while physical paddings,
border edges, corners and inherited font size can retarget independently. Motion samples
update the Taffy inputs, so sibling placement follows the boxes through the transition.
The group gap and SVG dimensions use the new recipe immediately. Vega applies geometry
immediately and continues to animate its authored paint properties. The first layout takes the committed member
geometry directly, before live transitions become eligible. New members read the group's current variant,
selection and availability before binding paint, so the initial border and selected fill
start with their resolved values. Positive lengths in a one-pixel
CSS border's transition produce a one-logical-pixel used border width, verified at Chromium
device scale factors 1, 1.25, 2 and 3.

This fixes the driver dependency at its source; old animation interfaces and polynomial
aliases are not retained. Regression/semantic tests exercise real native binding output,
CSS reversal duration, completion scheduling, owner removal, repeated cycles, instant
mode, browser color oracles and popup/Accordion lifecycle semantics. Source-installed
components use the same bundled implementation and exact published renderer revision.

## Published pointer buttons integration

The new Slider source oracle distinguishes mouse releases from pointer releases: a mouse
pointer starts on the first held button and ends only when the last held button is released.
A Left release while Right remains held is not PointerUp. This applies even when another
button was pressed or released outside the component. Source control pointer capture also
keeps CSS thumb hover suppressed until capture ends; physical press visuals and numeric
focus/capture remain separate.

Core input commit `a8e183d94cd0e4035e19c6819f4b1f367a6924a6` is published on
`codex/pointer-buttons` in the ordinary renderer repository. It starts from published
`d4f4d4348326eab77979ac11657c86c8a600a8d7`; the separate Motion worktree's animation/base/lib
changes remain untouched. The port pins the published input commit without path overrides.
The shared contract is:

- `WindowPointer.buttons` exposes the observed held mouse buttons as a borrowed read-only
  slice, including Other buttons; moves do not allocate or clone a held-button collection.
- `BuildContext::pointer_button_observer(owner, callback)` returns a disabled-by-default,
  owner-scoped `PointerButtonObserver`. Its enabled callbacks observe transitions anywhere in
  the window after ordinary target dispatch, even when no interactive target was hit.
- `PointerButtonChange` distinguishes Pressed { button, first }, Released { button, last }
  and Cancelled { button: Option<MouseButton> }. A cancelled interaction never commits as a
  real final release. Duplicate down/up events do not invent state transitions.
- `PointerButtonEvent` includes the current WindowPointer and transition. Buttons describe
  the post-transition snapshot. Normal mouse down/up handlers retain their existing meaning;
  the old PointerObserver remains strictly move-only.
- Observers retain the existing owner/window lifetime, copied-dispatch revision protection,
  callback resource cleanup and error propagation. Live hidden/disabled owners must still be
  able to retire an existing interaction on release/cancel; dead owners never receive work.
- Window focus loss, automation reset and modal/capture cancellation clear observed state
  coherently. Window teardown retires callbacks instead of calling destroyed owners.

Physical-only cleanup forms a dispatch barrier before painting/capture, without consuming the
focus/activation transaction budget. Actual native-window tests cover inside Left + blank-space
Right, final release, cancellation and failed hit geometry clearing the prior target. Semantic
regressions cover duplicate/Other events, snapshots, callback errors/panics, copied dispatches,
owner/window lifetime and disabled-owner cleanup. The published input commit passes 1,414 Core
Release tests including doctests (one existing ignore), formatting and strict all-target Release
Clippy. This is a shared input seam for Slider and Motion while_tap. Slider's adapter and its paint/interaction acceptance are maintained by the component port;
Motion preserves this input seam.

The input follow-up `2fe48ec3709d995431abbbb61cbadfea28329c0e` coalesces hover refresh
after uncaptured move/wheel handlers change hit geometry. Primary draggable capture retains its
existing hover policy until release. Only actual input requests reconciliation; no synthetic move,
drag or value event is emitted. Its failed-first native moving-thumb regression, wheel case and
capture-preservation case pass, alongside all 1,416 Core Release tests including doctests (one
existing ignore), formatting and strict all-target Release Clippy.


## Unbounded subtree opacity

Published Core `afb0c35829ab23f19416a9b568af40c612235b04` and Tileink
`7660d7a6c900b8bcd1668e92f274acda7fea63ff` keep descendant paint when an opacity
owner has a smaller layout box. Ordinary Rect/Callout alpha uses an unmasked
`OpacityGroup`; intentional clipping and backdrop sampling remain independent.
This fixes the disabled Slider Control clipping its larger thumbs and rings.
Core changes are isolated on `codex/subtree-opacity`, preserving the separate
Motion worktree's ownership. This follows the shared input commits without
changing observer or motion APIs.

Opacity revisions track alpha, not descendant layout. Descendant scene revisions
and transforms supply their own damage; group output/cache domains must retain
all actual paint through consecutive alpha updates. Animation integration must
preserve this contract and must not replace it with per-leaf alpha or layout-box
masking.

## Confirmed explicit easing migration contract — 2026-11-04

The independent Motion work confirms support for explicit f64 parameters through
`gfx_ui::motion::Ease::CubicBezier(0.4, 0.0, 0.2, 1.0)` and
`Ease::Custom(fn(f64) -> f64)`. The shadcn CSS adapter must pass its pinned CSS
curves explicitly; generic Motion EaseInOut is not a replacement for the authored
Tailwind curve. No legacy easing functions or old polynomial aliases are a
correctness/compatibility reference. These interfaces are published and used by the native transition adapter.


## Pointer-only inheritance and CSS interpolation contract — 2026-11-04

Published Core `e0c7dd027c223ba82e3da9f78ef7bb9e8b978f0c` adds independent
PointerEvents inheritance/Auto overrides and physical portal hit boundaries. It
changes no animation interfaces. The input work remains isolated from the separate
Motion worktree and uses an ordinary published Git pin, without path overrides.

Core also exposes a BrushTrack::with_interpolator hook taking
`fn(&Brush, &Brush, f64) -> Result<Brush, BrushInterpolationError>`. Explicit CSS
premultiplied OKLab interpolation must remain selected by the CSS adapter rather
than being replaced by Motion's default color algorithm. Local progress/easing
stays f64 and retargeting retains the selected mixer. The transition adapter selects premultiplied OKLab explicitly and executes on Motion.

The formal Core pin also includes cursor/availability/pointer-policy invalidation
through CommonFlag::POINTER_DIRTY (common dirty bit 4). This is metadata-only
scene reconciliation; it does not change primitive paint-dirty bits or Motion
interfaces. Native hit implementations use BoxHitTestResult::add_for_input so
explicitly Auto disabled cursor surfaces retain geometry without re-enabling
input. These shared changes are in e0c7dd02 after the 83d5b702 pointer foundation.


## Generated layout slots

Marker consumes the published `codex/generated-layout-slots` Core commit above. Native generated
before/after boxes use `LayoutSlot::{Before,Content,After}` within each ordinary CSS numeric order;
authored children, semantic order, Tab order and paint traversal remain unchanged. Both fields are
published as one sparse layout placement and clearing either preserves the other. Ordinary nodes
retain the default fast path. This is a renderer projection into official Taffy, not a Taffy fork,
coordinate compensation, hostless wrapper or Motion API change. Marker line slots are cleared
when that variant stops generating boxes.

## Migration validation

The published renderer pin includes Motion execution and all cooperating Core commits through
`756415e7`, including Attachment's dashed borders. All869 release tests pass (434 library tests,
component integrations and CLI tests), with3 pre-existing official-Taffy ignores. The CLI test
installs every available component into an independent workspace and compiles/runs that consumer
with warnings denied. Pinned source-oracle files are hash checked before the component suites;
prepared reference/node_modules and reference/generated files are development inputs, never
installed Rust implementation or runtime dependencies.

Paused seeks use the shared frame to publish once, retain failed output for retry and become
idle after acceptance. Native bindings preserve pause state; terminal seek completion occurs
when resumed. Accordion and loading tests use these public controls rather than editing retired
private clock fields. The application/navigation integration separately verifies initial endpoint
coherence, live font changes and window/owner teardown.

## Coordinated application integration

The Trade App integration retains the verified component baseline `1026719` and its renderer
`99dbb6`, then adds renderer `6e73e4dc50d49ef84785684fc75546dedae0e0bf`. That renderer preserves the
new text-style, line-height and semantic APIs. Its optional
`RenderCtx::with_pixel_snap_reference_between(resting, current, render)` lets a complete view fit
stationary UI geometry before continuous presentation. The matching bases come from
`SceneCtx::presentation_transform` during scene layout; descendant layout origins remain fixed.
The API does not introduce another animation sampler or change a component's existing policy.

The integration also retains the App's Select trigger surface/chevron accessors, Dialog layout
overrides and movable Dialog positions. These are additive application styling capabilities.
Command, Drawer, Sheet and anchored popup recipes retain their existing geometry and lifecycle;
Dialog-only width/padding overrides do not change Command's zero-padding recipe.

On publishing a component or renderer update, notify the cooperating Trade App chat with exact
revisions, material behavior changes and release/native validation. The App sends its accepted
revision pair and integration results back. Coordinate through the active chat named
`修复 Windows Rust 工具链错误`; preserve in-progress work by integrating in an isolated checkout.
Future upgrades must keep the application capabilities and the verified renderer dependency
aligned instead of leaving independent pins behind.

The merged integration passes 1,167 release tests with five existing ignores, including the
independent copied-source consumer, plus formatting and strict workspace/all-target Clippy.
The App verifies its native light/dark resting pixels and interruptible page transitions separately.

## Stable pixel fitting across popup presentation

Popup opacity, translation and zoom never own descendant pixel-fitting permission.
The primitive's default scope permission remains stable during entry, interruption,
reversal, completion and exit. An application may bind a popup's scope explicitly;
reconfiguring the component must preserve that binding, including opt-out. This does
not force snapping on exact-data children, alter logical layout or replace authored
CSS transforms with rounded movement.

The root cause was progress-derived scope gates in shared anchored content, Dialog
presentation, Select and Navigation Menu. They disabled fitting until exactly 1.0
and detached a caller's policy when configured again. Removing those gates fixes
policy ownership rather than compensating with font offsets or another animation
sampler. The renderer's existing fitting/presentation path remains responsible for
raster placement; authored timing and source geometry are unchanged.

The six public-component regressions in tests/popup_pixel_policy.rs cover Popover,
Hover Card, Tooltip, Dialog, retained Select and Navigation Menu. Controlled-progress
cases include fractional samples, reversal, endpoint-adjacent overshoot and completion;
unchanged text retains node identity and shaped glyph storage. All cases verify that
a caller's live opt-out/opt-in binding survives reconfiguration. These tests prove
policy and retained shaping semantics, not complete browser raster or optical-axis
equivalence; the independent native visual and source geometry gates remain required.

### Native regression checkpoint — 2026-11-09

The final component graph passes 1,405 Release tests in 135 suites with the five original
ignores, including the copied-source consumer compile/run. Formatting, strict workspace/
all-target Release Clippy and documentation checks pass, as do 64 evidence-tool and eight
official reference-integrity tests. The existing Alert Dialog geometry regression now also
requires stable fitting permission across its progress samples; it no longer codifies the
retired progress gate.

A fresh unchanged-source Chromium capture and the actual DX12 navigation_menu executable
cover 16 instant scenes plus four normal animated scenes: 20 native windows, 472 interaction
states and 7,052 compared boxes. The maximum measured settled geometry difference is
0.02441px under the existing 0.07px check. Highlight samples and disabled-text contrast pass
the existing pixel checks. Focus, events, expansion, selection, direction, collision, popup
handoffs and exit behavior agree. The original early hover sample retains its established
geometry exclusion while in flight; no limit or oracle was changed for this checkpoint.

[The frozen source/executable-bound evidence](screenshots/popup-pixel-policy/evidence.json)
archives raw native/browser states, receipts, screenshots and source hashes under a new
directory. Earlier evidence stays unchanged. Use the existing Navigation Menu capture and
comparison commands in navigation-menu.md; SHADCN_ANIMATE=1 selects its normal Motion path.

This is a Navigation Menu interaction/settled-geometry regression plus six-family policy
coverage. It is not a full animation-frame, SVG, optical-axis, antialiasing or all-component
visual acceptance result. Formal registry acceptance remains five of 64 components; the
original 387-export scope and App HOLD are unchanged. No App source or version lock changed.
