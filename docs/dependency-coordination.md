# Native UI dependency coordination

The component library and Trade App share one verified renderer revision. Publishing a component
revision and accepting it in the App are distinct checkpoints. Neither side follows an unverified
branch tip or changes the other chat's working tree.

The authorized cooperating App chat is `01a1a692-4725-7143-a7e2-e7e08f68dab8` on host `local`.
On publication, send exact revisions, material API/behavior changes, Release validation and
remaining limitations. The App reports its accepted pair and integration results back. Preserve
this agreement during handoff; messaging another destination needs the user's authorization.

## crates.io distribution

The 0.1.0 Cargo package uses `gfx_ui` 0.1.0 from crates.io. The Git checkout and
source installer use the exact SDK commit listed in Cargo.toml. It has the
same source tree as the SDK release, which uses Tileink 0.2.0 and its COSMIC
Text snapshot. An application that imports the SDK directly must use the same
source as the component library to share Rust types.

## Renderer and capture dependencies

Keep the SDK and Tileink pins aligned with the same usvg, Cosmic Text and Windows
types. Taffy 0.17 clips unreachable overflow. A reversed scrollport can have a
negative left edge even when its right edge fits. ScrollArea uses the reachable
range on each axis for both rail sizing and focus reveal.

The seven existing layout comparisons marked as ignored still fail when run
explicitly with Taffy 0.17.0. Bubble, Message and Item differ in the available
width for fit-content descendants. Button Group with Input Group and the two
Input Group sizing cases still differ in intrinsic track width or height.
Keep the browser measurements as the expected results. To retest these
differences on Windows, run `cargo test --release --features dx12 --test bubble_wrapping --test message --test items --test button_group_input_group --test input_group_sizing -- --ignored`.

The npm reference workspace tracks current tools. Measurements from the previous
installation retain their original inputs under [captured-npm](../tests/fixtures/captured-npm/README.md).
Updating paths in capture metadata does not change the previously measured values.

## SDK source migration

The component library and source installer select the same gfx_ui and macros
revision from https://github.com/Jianqoq/gfx-ui.git. See Cargo.toml for the exact
pin. The previous renderer URL pointed to an archived repository. URL-only
replacement failed on both Windows backends because the initial SDK snapshot
lacked native text, event, layout, accessibility and motion support.
The SDK now supplies those features. Tileink is pinned at
3961018c780eea9715eb18e1474a0895a5560b5c. Applications with a direct gfx_ui
dependency should use the exact same Git URL and revision to share Rust types.
A successful component build does not establish acceptance in an application.

## Desktop rendering — 2026-12-12

The component crate and macros use renderer `b9ecee4559ffdddb96f5346fa588c541b784e267`
and Tileink `93529ce449650ab7dbabadc959e105e1c4f16f93`. The renderer exposes
the new Canvas batches and reports per-stage CPU times only in explicitly profiled
windows. The components continue to use the same APIs. Window owners choose their own
retained rendering policy. No component enables whole-surface translation for mixed UI.

## Main branch synchronization — 2026-12-12

The component code remains at `4bd6231a816650d89075ce773c9423ba2106bdcb`.
This revision pins renderer `bbe0c639d0c8adc184d6f767575ad02b750b37cd`, including its macros,
and Tileink `525f8c16a4efe89c113e47022042cb4dc2e485a5` from the two repositories' main branches.
This keeps the App's direct renderer and the component library on a single Git source.
Relative to renderer `a97cdef47e3af00b98ba6874ff6b0699f02f2b9a`, only the
Tileink revision and a clipboard regression test changed. The glass geometry shader
now includes its own distance function dependency. All 1,712 native SVG outputs
matched the earlier build on the same Windows machine.

The controlled-focus scenario changed the Navigation Menu reference page after the
original indicator capture. Recapturing with Chrome 158 refreshed the source hash and
browser version. All 72 indicator measurements remained identical. The archived
Chrome 156 evidence keeps its original input hashes.

The App has lifted the earlier hold. Its final acceptance record is maintained in
`docs/development/ui-dependencies.md` in the Trade App repository. The entries below
describe earlier candidates and adoption decisions at the time.

## Windows desktop registry release

Shadcn `a249195d09866142d9159a5bd0a772af92bd2a06` pins renderer
`b2f768e1be0a7c7b6575c65596efbffcfbb9d3e3`. The registry review covers all 64 pinned components
on Windows desktop. Its final Scroll Area check passed all 1,428 state comparisons across 160
DX12 windows. See [the acceptance record](scroll-area.md#windows-desktop-acceptance).

The Trade App launcher's, UI's and host's committed lockfiles still select shadcn
`faa3efbac863c20487e077f56564f44ddd8f03c5` and renderer
`e6d803390a64f7b0b2df900260e5d3541c2bb948`. None of the three resolves `gfx_components`.
The App pair includes the Win32 custom-title-bar minimize fix on a separate renderer lineage.
App adoption of a new pair remains on HOLD.

Renderer `6d8f2f8e23f6fe1668070beb4ef4c3cb7a65d38e` brings the Win32 client rectangle
correction onto the desktop registry lineage. The Windows regression fails against the previous
renderer with a native size conversion error and passes through two minimize and restore cycles
with the correction. Release renderer tests passed 2,292 cases with three existing ignores.
Rust formatting and strict Release Clippy passed. App validation of this pairing is pending.

Renderer `8f60bce6c96ef033a9e00900331490e73ef15891` retains that window fix and corrects mixed-font
RTL cluster order before laying out affected paragraphs. Card's strict desktop
comparison matches Chromium's visual order in all eight text boxes across four
Windows DX12 windows. The component crate keeps the official Cosmic Text dependency.
[Card comparison](screenshots/card-rtl-word-order/evidence.json)

Renderer `3d3a136bff6649d26cf82a04de257f9d2b0d81b0` adds unclaimed Space and Shift+Space to
the existing native keyboard scroll route. A nested Scroll Area can hand a page request to
its outer viewport at a boundary. Focused controls retain activation and its repeat policy.
[Scroll Area keyboard regression](scroll-area-keyboard.md)

Renderer `18b3b5cba484645afe40c6a1a361545be20ea183` adds
`Widget::paint_visibility` on `codex/paint-visibility`. It retains layout geometry
when a box stops painting, and resolves descendant overrides in each physical
layout tree. Select uses the committed visibility for keyboard navigation and
the retained label geometry for alignment. The Windows regression verifies
paint, structure and Tab focus. The renderer Release run passed 2,433 tests,
with three existing ignores and one clipboard test blocked by Windows clipboard
ownership. The latter reproduces on the earlier renderer binary. Formatting
and all-target Release Clippy passed.
[Select visibility regression](select.md#navigation-geometry-and-presentation)

Renderer `108d43d5a8b44e9d6c65b6517195464127ccfd86` adds
`BuildContext::pointer_release_observer` on `codex/pointer-release-before-click`.
It delivers physical button releases and cancellations after raw input handlers and before
the first scene click or activation. Select uses it to report `cancel-open` before an enclosing
Dialog handles the outside click. The renderer Release runs passed 2,435 tests with three existing
ignores and one test blocked by the previously documented Windows clipboard ownership issue.
Formatting and all-target Release Clippy passed. App validation of this pairing is pending.
[Nested Select input regression](select.md#nested-popup-input)

Renderer `69c0b955d1f3107b567c6dbaaec48cc3a512986d` adds
`PointerButtonEvent::request_release_click` on `codex/pointer-release-click`.
An option reached by a qualifying Select drag release receives its own primary click,
so its authored activation can cancel selection. Windows DX12 renderer Release tests
passed 2,437 cases with three existing ignores. Formatting and all-target Release Clippy
passed. App adoption of this pairing is pending.
[Select pointer ownership](select.md#pointer-ownership-and-selection)

## Authored Select Popup pairing

Shadcn pins renderer `058ed9f20e54aa96bff79ca27015695f600b6629` on
`codex/shared-root-declared-clip`. A native component can share its clipped
surface with an authored widget and paint both child groups in their existing
order. Each retained clip has a distinct identity and uses the same surface
geometry. This keeps authored Popup content and the Select List in one
physical scroller without recording the same layer twice.
Renderer validation passed 2,462 workspace Release tests, with three existing
ignores. The Windows DX12 scenario passed 17 pixel checks, including the
shared-root portal and the preserved overlap order. Formatting and strict
all-target Release Clippy passed.
[Select Popup composition](select.md#authored-popup-roots)

## Earlier App-accepted baseline — 2026-11-08

The authorized App chat reported main App 8916cf27e15d1c8c15fd8538b50a1b52c2c51f68 with
shadcn 66205215a3e8aac3c22eef2a21e4ffd3382066be and renderer
4dd503b26dbd26d32d9f0bafdcd336a3818e9e7b, Tileink 1fb6f760 and Motion ed9807a0.
It confirmed direct ColorPicker reuse, controlled submit repair, renderer-owned inspector and
legacy component removal. Its reported final UI/Host/backend/native/launcher validation belongs
to that exact App combination, not to the larger Progress candidate below.

[The combined Progress candidate](progress-integration.md) separately preserves both renderer
feature histories via fc3fdf625e10fd7d3ade1a6291c1474454ecbba6. It is verified here but remains
on HOLD for App adoption. No App manifest, lockfile or working-tree change is made here.

## Historical App baseline

- shadcn `234d52f71f341ba4835bdf801596b2619414afd5`, merged from the stable `1026719`
  baseline and the App extensions on `f26663bc`.
- renderer `6e73e4dc50d49ef84785684fc75546dedae0e0bf`, extending the typography and independent
  readable-value APIs on `99dbb6b` with opt-in resting-origin pixel-fit references.

The App confirmed its three lockfiles resolve one exact pair. It reported 501 UI Release tests,
37 host tests and 20 native window checks, formatting and strict all-target UI/host Release Clippy.
The merge preserves Select trigger surface/chevron access, DialogLayout and retained movable
Dialog position; Command's zero-padding/default-width behavior has its own regression.

The renderer was also independently validated here: 1,759 Release tests in 37 suites (three
existing ignores), four passing documentation tests (one existing ignore), formatting and strict
all-target Release Clippy. No Taffy or Cosmic Text fork is introduced. Pixel-fit references are
opt-in; the default component planner remains unchanged.

Earlier reports pinned to `1026719` / `99dbb6b` remain historical evidence for that exact pair.
Do not relabel their source hashes as fresh evidence after a dependency change.

## Upgrade protocol

1. Agree on immutable component/renderer revisions and required APIs.
2. Integrate in isolated checkouts and preserve concurrent work.
3. Validate the final combination, including copied-source consumers when dependencies change.
4. Publish exact revisions and notify the authorized counterpart.
5. The App owns launcher, UI and host manifest/lockfile updates together, without local path overrides.
6. Record its accepted pair here and in the App's `docs/development/ui-dependencies.md`.

Use independent build targets while both chats validate. Component work never edits App UI or
uses the retired component implementation as a reference.

## App component ownership

Ordinary components use the Git crate directly. Source copying is for fully custom components
chosen by the user, not an automatic migration step. Keep the source-install CLI available for
that explicit use case.

The App reported two remaining legacy capability dependencies: masked/password input and the full
RGBA picker used by Appearance. For the current password migration it confirmed default masking,
editable replacement, disabled/placeholder/change events, protected accessibility, no concealed
Copy/Cut and clearing values/preedit on reset. It does not require reveal UI or new Windows
clipboard-history/cloud policy. The accepted pair predates password support; notify the App when
equivalent native capabilities are published and verified before it replaces that exception.

## Password capability checkpoint — 2026-11-07

This checkpoint pins renderer `2a967fb29f9d77332440c558a249c344d12a86f8`, extending
`6e73e4dc` with opt-in obscured Text layout and protected semantics. InputState::password and the
live obscured state use that same native editor. Explicit TextFieldState struct literals need the
new field or ..Default::default(); AutomationNode now exposes optional protected metadata.
The renderer passed 1,765 Release tests plus four documentation tests (three existing test ignores
and one existing documentation ignore), formatting and strict all-target Release Clippy.

The component combination passed 1,186 workspace Release tests with five existing ignores,
including the source-install consumer, formatting, strict all-target Release Clippy and 23 Python
evidence-tool tests. The actual 48-window password matrix covers 412 source states and 120 native
IME/reset extensions. The optical-none condition matches all 229 pointer samples; the unchanged
default optical-auto condition retains four pointer and four long-value clipping differences.
See [Password Input](password-input.md) and its immutable source/executable-bound report.

The accepted App baseline above is unchanged until the App reports its new exact pair and
integration results. A separate renderer shadow correction is being investigated from 6e73e4dc;
its final combination must preserve the password SDK changes. Dependency changes require new
validation, never replacement hashes on an older capture.

## Popup shadow integration checkpoint — 2026-11-07

This integration starts from the published password Input baseline `f4f4012` and pins renderer
`bd68c421982c2ac558d03c039c7492e176870f4c`, extending `2a967fb` with Tileink
`1fb6f7602bc99d5a19dfec421b19e56c532a059b`. It preserves protected Text/Input semantics and
the App's resting/current pixel references, Select parts and remembered movable Dialogs.
No component implementation or default Motion recipe changes in this checkpoint.

Tileink transports filter/backdrop sampling and mask geometry through scene placement, including
the first retained scale, and rebases compact offscreen draw/path matrices as
`T(-surface_origin) * presentation`. Geometry/brush/glyph payloads stay local; inverses and scan
allocation follow the rebased matrix. This fixes missing or displaced half-open Popover shadows
without enlarging padding, disabling clipping or changing Motion. Physical filter parameters
retain their existing contract; a new procedural-filter coordinate-frame ABI is outside this fix.

These dependency commits were published and accepted by the App at the `4a2b87f0` component
checkpoint, and retained by the Select styling integration below. Historical password screenshots
keep their original source hashes and limitations.

The exact SDK Git combination passes 3,164 release tests (six existing ignores); Tileink passes
1,044 all-target release tests (228 existing opt-in ignores) and all 1,712 SVG outputs are
byte-identical to the original baseline. The component workspace, including its copied-source
consumer, passes release verification with five existing ignores. Formatting and strict all-target
release Clippy pass. The isolated checkout restores ignored official reference inputs only after
verifying their frozen SHA-256 values; no test is skipped or changed to accept missing evidence.
App integration and publication remain separate from component validation.

## Accepted Select styling integration — 2026-11-07

The App published main `8b0db14329aca9208b34cc76b2ccf3d1e80e0414` with this exact Git pair:

- shadcn `3fb49211b0fff92ff877202e6c7cf1e6d2fae873` (instance-local SelectTriggerStyle).
- renderer `bd68c421982c2ac558d03c039c7492e176870f4c`.
- Tileink `1fb6f7602bc99d5a19dfec421b19e56c532a059b`.

The authorized App chat confirmed 527 UI, 37 Host and 181 shared Release tests, formatting,
strict Release Clippy, and 19 actual native window regressions. Its final staged-source export
also built the connected launcher with all targets using only these Git revisions; all three
workspace locks agree and no local development patch is used. Its release launcher was rebuilt.
The optional Select style changes colors only; native selection, focus, invalid/read-only/disabled
behavior, metrics and Motion retain their original controller. Subsequent Empty/SVG work is an
independent candidate and does not silently replace this accepted pair.


## Empty SVG candidate — 2026-11-07

The independent Empty branch pins renderer f9120a831a81e666bc3344d04dff314aba9db1ca and retains
Tileink 1fb6f7602bc99d5a19dfec421b19e56c532a059b. It extends the accepted renderer with opt-in
SvgDescendantDefaults for all SVG descendants. Explicit dimensions, shrink and pointer policies
remain caller-owned; the shared StyleExt declaration marker also covers generated root aliases.
The earlier 7c0bc9e8 candidate is superseded by the failed-first root-alias correction.

The component adds Empty's automatic nested SVG dimensions/currentColor/shrink/pointer rules,
and validates same-window candidate ownership before retiring accepted Empty bindings. It passes
1,191 workspace library/integration Release tests with five existing ignores, formatting, strict
workspace/all-target Release Clippy and two actual native windows (four style/mode panels).
The SDK passes 1,769 library/integration Release tests, four documentation tests, formatting and
strict all-target Release Clippy. Native images, executable/source hashes and remaining fidelity
gates are recorded in docs/empty.md and its immutable capture report.

Publication of this candidate does not change the accepted App pair above. The authorized App
chat owns integration, three lockfiles and main advancement, including any concurrent ButtonStyle
extension. RGBA picker publication remains a separate branch and is not silently folded in here.


## Accepted composed trigger and Empty integration — 2026-11-07

The authorized App chat confirmed main App 49ed6d2bd7bf10b1a566338444954acab86ef9e3 with
shadcn main 3a7aec034a8fb5eb9f51e78d6f091512d19fa2e3, renderer main
f9120a831a81e666bc3344d04dff314aba9db1ca and Tileink
1fb6f7602bc99d5a19dfec421b19e56c532a059b. UI, launcher and Host lockfiles share that exact Git
graph, with no local path overrides. The App passed 534 UI and 42 Host Release tests, formatting,
strict all-target Release Clippy, 25 actual native windows and its rebuilt Release launcher.
The combined component library passed 1,195 Release tests with five original ignores and strict
all-target Release Clippy. The independent composed-trigger native evidence stays bound to its
cb4d9e67 source; the App revalidated the actual combined Git revision.

The combination retains Select styling and adds public configure_with_style on composed
Dialog/Popover triggers/actions, together with the accepted popup, scrolling and SVG fixes.
Future upgrades preserve these APIs and behavior. The next private Empty link-rule branch starts
from this accepted main, without changing this App checkpoint or folding in the separate RGBA
branch. Main advancement and all three App locks remain the cooperating App chat's responsibility.


## Empty direct-link candidate — 2026-11-07

This independent branch extends accepted shadcn main 3a7aec03 with EmptyDescription's constructor-
owned automatic direct-child link recipe, plus applicable-outer-rule fallback in the existing
private prose registry. It preserves every accepted configure_with_style, Select, popup and
scrolling interface and keeps renderer f9120a83/Tileink1fb6f760 unchanged. No RGBA change is folded in.

Validation: 1,199 workspace library/integration Release tests (five original ignores), formatting,
strict workspace/all-target Release Clippy, and two real light/dark native windows. The four new
semantic cases cover inherited/live color, nested exclusion, outer fallback, caller priority,
reconfiguration, reparenting and dynamic commitment. Native checks also exercise actual pointer,
Enter and Space routing and stable geometry; eight fresh phase images remain executable/source-
bound. Main and all App locks stay owned by the cooperating App chat until it reports acceptance.

The App explicitly deferred adopting the published d534d53fa899b2bf151415a34df3fe9f03e45255
link checkpoint because it has no Empty/EmptyDescription consumers. Its accepted combination
remains App 49ed6d2b / shadcn 3a7aec03 / renderer f9120a83 / Tileink 1fb6f760; do not bump the three App
locks solely for that independent library-only improvement. Send final verified revisions or
material App impact rather than routine progress when no concurrent conflict exists.


## Empty border candidate — 2026-11-07

This independent follow-up starts from the published d534d53f link candidate and retains the
accepted renderer f9120a83 and Tileink 1fb6f760. It supplies Empty's source dashed style and the
official global theme border-color default without adding widths or backgrounds. Native caller
style, color and width overrides stay live; no public API or SDK change is required. Source/
executable-bound native evidence and the remaining fidelity gates are recorded in empty.md.
This follow-up does not change main, App locks or the separately published RGBA picker branch.
The App's earlier no-Empty-consumer deferral still applies unless its integration scope changes.
Validation passes 1,201 workspace library/integration Release tests in 109 suites (five original
ignores), formatting, strict workspace/all-target Release Clippy and four actual native windows
with twelve phase images. No upstream snapshot or expected reference result was changed.


## Empty intrinsic-SVG candidate — 2026-11-07

This independent follow-up starts from published component 861fc626 and pins published renderer
a9399db6f174a6ebc84c3b40505954a2b912b5ee, retaining Tileink 1fb6f760. It changes only native SVG
measurement and document-commit wakeups; no public configuration API or dependency fork is added.
Text retains its existing measurement path behind a private Text/SVG context. Default media no
longer collapses without authored SVG dimensions; Icon fallback, explicit pairs and retained owner
identities keep their existing behavior. The prior composed-trigger, Select and popup APIs remain.

The SDK passes 1,775 library/integration Release tests (three original ignores), four documentation
tests (one original ignore), fmt and strict all-target Release Clippy. Four actual native windows
and four official browser profiles verify 16 states, 128 exact boxes and 64 exact solid-ink pairs.
The independent source/executable proof preserves earlier SVG, link and border reports unchanged.
App/main and all three App locks remain the App chat's responsibility; no RGBA branch is folded in.
The initial 11dd5559 Git-only checkpoint passed 1,202 workspace library/integration Release tests
in 110 suites (five original ignores), including the real source-install consumer, formatting and
strict workspace/all-target Release Clippy. All 196 frozen reference input hashes remain unchanged.

The final renderer a9399db6 supersedes intermediate 11dd5559 with the failed-first finite-ratio
boundary fix. It passes 1,775 SDK Release tests, four documentation tests and strict checks. The
component was rebuilt against this exact Git commit; all 16 states were freshly recaptured in
native and browser windows with unchanged zero box/solid-ink deltas. All 1,202 component Release
tests, the real source consumer, formatting and strict all-target Clippy passed again. This is
the final pair for integration review; the intermediate SDK revision need not be adopted.

## Balanced Empty candidate — 2026-11-08

This independent candidate extends the c292cfed/a9399db6 Empty intrinsic checkpoint. It pins
renderer f43de35a0b95555d417f4260ce30fac17f20f450 and Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733. Both are published on independent branches.
The component branch is codex/empty-text-balance; publication sends its exact commit to the
authorized App chat. App main and all three App dependency locks remain owned by that chat.

The SDK adds TextStyle.wrap_style / TextWrapStyle, Text::wrap_style,
Text::with_prepared_layout and BuildContext::provide_base_text_style. Fully explicit TextStyle
struct literals need the added optional field or ..Default::default(). The existing Theme
provider uses the base layer automatically, preserving component defaults on the same owner.
Source get_buffer remains logical/greedy cached data; the callback API reads actual visual rows.
The SDK also fixes offscreen visual navigation and immediate source/marker cache retirement.

The exact Git combination passes 1,204 component Release tests in 111 suites, copied-source
installation, formatting and strict all-target Release Clippy. Four native windows and four
official browser profiles were freshly rebuilt/captured: 36 boxes have zero delta, and 48 row
extents differ by at most one pixel across 12 states. Source/executable/capture hashes are in
screenshots/empty-balance-native.json. This is a limited Empty fidelity checkpoint, with the
full inventory still 64 components / five verified; no completion gate is waived.

The latest App report is main 777aa5f615de3e12e60dba81138aba416073c118 and Worker
75ba766ea01a992ec75efd571a3ed57a1b762800, retaining the accepted
3a7aec03/f9120a83/1fb6f760 dependency baseline. It reports 551 UI, 53 Host and 662 Engine/Library
Release tests plus 32 native regressions. Those are its unchanged-baseline results, not validation
of this candidate. Await its accepted/deferred disposition; do not rewrite its manifests or locks.

## App disposition for balanced Empty — 2026-11-08

The authorized App chat acknowledged fac55d1a08dc0e838ee573bfa400093d3835d5ff /
f43de35a0b95555d417f4260ce30fac17f20f450 / 3691b054d103f4e7f2e57ea114cb92a2a50f7733
and explicitly holds the upgrade while validating the newly approved New backtest and Manual
playback UI against its real Engine. Its accepted 3a7aec03/f9120a83/1fb6f760 baseline remains.
A later isolated integration may validate the candidate; no repetition of the accepted baseline
or intermediate notification is needed. App manifests and all three locks are unchanged here.
The independent Progress follow-up continues on that published candidate, without changing SDK
or Tileink pins and without folding the separate RGBA picker into it.

## Progress source-reading candidate — 2026-11-08

This follow-up extends published component fac55d1a, keeping the same renderer
f43de35a0b95555d417f4260ce30fac17f20f450 and Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733. Its independent branch is
codex/progress-source-readings. ProgressReading now retains authored values and computes fill
separately; out-of-range inputs no longer become clamped display/automation values or falsely
complete. Native readable value text is present and unnamed roots are accepted. No SDK API,
App manifest or App lock changes are made in this follow-up.

The final component workspace passes 1,207 Release tests in 112 suites, actual source installation,
formatting and strict all-target Clippy. Four actual native/browser profiles compare 168 boxes
(maximum 0.009369px) and 280 exact color samples. Complete composition, Intl, state attributes,
direction and transition gates remain in_progress. The earlier App hold still applies; the exact
published commit is sent only as a verified candidate for a later isolated dependency upgrade.

## Progress parts and dynamic-range candidate — 2026-11-08

The App acknowledged source-reading component 93f5742a2720f438155d42a46f860aa47d27160f and the
fac55d1a/f43de35a/3691b054 candidate chain, and continues to HOLD adoption for a later isolated
integration. Its latest reported App main is 41d2cabb2def9b560aec389bf8b58d770bd2ec95 and Worker
main is cb913be2e68b227706706d4dba426420c666e674. It retains accepted dependencies
3a7aec034a8fb5eb9f51e78d6f091512d19fa2e3 / f9120a831a81e666bc3344d04dff314aba9db1ca /
1fb6f7602bc99d5a19dfec421b19e56c532a059b. Its reported 558 UI, 54 Host and 652 Worker plus
11 library Release tests and 33 native cases belong to that baseline, not this candidate.

The isolated codex/progress-native-parts branch now consumes published renderer
9710f5b877729e6f8e3669a017e000ee4e1b5a05, branch codex/native-dynamic-child-range. The renderer
fix preserves trailing static children during dynamic mutation; it changes no public API or painter
order and keeps official Taffy/Cosmic dependencies. Renderer and macro crates pass 1,817 Release
tests in 39 suites (three pre-existing ignores), four documentation tests (one original ignore),
formatting and strict all-target Release Clippy.

Progress has a material native API change: configure receives BuildContext; Label and Value are
caller-authored parts, replacing ProgressProps label/show_value conveniences. Readable formatting
and custom Value content use ProgressDisplay and explicit formatter hooks. See progress-parts.md
and examples/progress_parts.rs. Tileink remains 3691b054d103f4e7f2e57ea114cb92a2a50f7733.
App manifests/main and all three locks remain untouched here; only this component's lock is updated.
Send the exact verified component/renderer pair once its final verification and publication finish.

This final Progress-parts workspace passes 1,223 Release library/integration tests in 115 suites,
with five original ignores, including the compiled/running copied-source consumer. Formatting,
documentation tests and strict workspace/all-target Release Clippy pass. Nine actual native windows
produce 608 new part boxes and 640 exact ink samples, plus the original 168-box/280-sample reading
recheck and Controls interactions. Value callbacks also wait for a real mounted root and support
safe synchronous source updates. The exact published revision and proof hashes accompany the one
authorized App notification; the earlier HOLD is preserved.

## App acknowledgement and raw-domain follow-up — 2026-11-08

The App recorded Progress-parts component e7cf8fd28ca675284882060aede13e8d923bd895 /
renderer 9710f5b877729e6f8e3669a017e000ee4e1b5a05 /
Tileink 3691b054d103f4e7f2e57ea114cb92a2a50f7733 and explicitly continues HOLD. Its
documentation-only App/main commit 9290af8754fb2579fc931415949a6c16796be296 preserves the
accepted dependency combination, manifests, locks and verified executable; it did not rerun
the baseline for a documentation update.

The isolated codex/progress-domain-fidelity follow-up keeps the exact same dependency pins.
ProgressReading::new becomes infallible and exposes authored min/max. Reversed/nonfinite
source endpoints are rendered, while only the optional unrepresentable platform range is cleared.
Default aria fallback now uses the pinned helper's ECMAScript number spelling; explicit empty
aria overrides remain intact. This is an API migration from new(...).unwrap() to new(...),
not an SDK upgrade. App/main/manifests and its three locks remain owned by the App chat.

The raw-domain candidate passes 1,228 Release tests in 116 suites (five original ignores), the
compiled/running source consumer, formatting, documentation tests and strict all-target Release
Clippy. Eight actual native windows retain 192 domain boxes / 320 exact samples plus the prior
168 reading boxes / 280 exact samples. No dependency revision is changed. The exact component
commit is sent once published; the App HOLD and its own integration authority remain in place.

## App raw-domain acknowledgement and consumer styles — 2026-11-08

The App recorded component a9fe4c8950c06c3d05534caf855e4d2258aac69e with renderer
9710f5b877729e6f8e3669a017e000ee4e1b5a05 and Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733, and continues HOLD. Its documentation-only
App/main commit 6de52224edae0278a08aeafc259b0fbfd9dc877d leaves accepted dependencies,
manifests, all three locks and the verified executable unchanged. No repeated baseline run was needed.

The isolated codex/progress-source-styling follow-up retains those exact dependency pins. It
supplies the omitted universal border color on all five Progress surfaces, preserving zero default
widths and consumer overrides. Public APIs and App manifests/locks are unchanged. The final
verified component revision is sent once published, as a candidate for later isolated integration.

This candidate passes 1,230 Release tests in 117 suites (five original ignores), the compiled/running
source-copy consumer, formatting, strict all-target Release Clippy, documentation tests and 23
evidence-tool tests. Four actual native windows match 120 boxes and 120 border samples exactly.
These are border-contract results; Progress and the full registry retain their incomplete status.

## App consumer-style acknowledgement and native transitions — 2026-11-08

The App recorded component 1ef46f783a55977ddaadf9dd56d2dd70c5d0bef2 with renderer
9710f5b877729e6f8e3669a017e000ee4e1b5a05 and Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733, and continues HOLD. Its documentation-only
App/main commit 2df6a2d4c33367fa6de560017484cecede34b99c leaves the accepted pair,
manifests, three locks and verified executable unchanged.

The isolated codex/progress-native-transitions candidate consumes published renderer
e4463f6d394f98db6dd366fdf0285e6641169287 on codex/native-style-transitions.
This additive native API observes live declarations through Rect::style_transition and executes
on the existing shared Motion runtime. StyleColorSpace preserves ordinary caller RGB versus modern
theme interpolation. It does not replace authored bindings, allocate wrapper nodes or change
Taffy, Cosmic Text, normal brush interpolation or text compositing.

Progress installs its source Indicator transition once, forwards live MotionPolicy and enables
the source surfaces' subtree opacity. Consumers can disable or replace the transition without
reconfiguration restoring defaults. App manifests/main and its locks remain owned by the App chat.
The native dependency passes 1,830 Release tests, four doc tests, formatting and strict
affected-crate/all-target Release Clippy. Mixed nonzero pixel/percentage interpolation and remaining
CSS properties stay open, alongside the full Progress gates. See progress-transition.md.


The final candidate passes 1,235 Release tests in 118 library/integration suites (five original
ignores), the compiled/running copied-source consumer, formatting, strict workspace/all-target
Release Clippy, documentation tests and 23 evidence-tool tests. Eight actual final-Git native
windows produce 180 animation boxes / 540 exact samples plus 120 border boxes / 120 exact samples.
The exact component revision is sent once published, preserving the App HOLD.

## App native-transition acknowledgement and Progress locale — 2026-11-08

The App recorded component 53219f474fd00f79671f9f7a74898a50182ef31e with renderer
e4463f6d394f98db6dd366fdf0285e6641169287, Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733 and Motion
ed9807a0d35ecf6eb7270b73649fed67b7fce72f. Its documentation-only App/main commit
bf30091b992b158d4de095e2e53b8931c3ba683c continues HOLD and leaves accepted dependencies,
manifests, all three locks and the verified executable unchanged.

The isolated codex/progress-intl-fidelity candidate keeps those exact dependency pins. Root
accepts NumberLocale. ProgressReading::formatted now requires &NumberLocale and returns Result;
callers migrate from an implicit English string to an explicit locale and error handling. This
implements only the source-default percent branch; explicit Intl options remain open. No App
manifest, lock or main change is made here. The final verified component revision and results
are sent once published, preserving the App's integration authority and HOLD.

The final locale candidate passes 1,244 Release tests in 119 library/integration suites (five
original ignores), its compiled/running source-copy consumer, formatting, strict workspace/all-target
Release Clippy, zero doc-test cases and 23 evidence-tool tests. Four actual final-source windows
match 384 boxes, 256 text fields and 384 solid samples. All 47,863 independent CLDR expectations
pass; browser data-version differences remain separately recorded. The component remains
in_progress and the App HOLD is unchanged.

## App locale acknowledgement and standard options — 2026-11-08

The App recorded component 57a487043b25175711a6be3d01c19ccd2b70ff7f in documentation-only
commit 810eea97602d0db350f07128237a0fe11d4a97fe and continues HOLD. Its separate Appearance
fix 3d3af22479bdb68dcf2b43afbc4d8e8649fc734b does not adopt the candidate. The accepted App
pair, manifests and three locks remain unchanged and owned by the App chat.

The isolated codex/progress-number-options follow-up keeps the same renderer e4463f6d394f98db6dd366fdf0285e6641169287,
Tileink 3691b054d103f4e7f2e57ea114cb92a2a50f7733 and Motion ed9807a0d35ecf6eb7270b73649fed67b7fce72f.
It adds typed standard numeric options to ProgressProps::format and fixes invalid CSS width
assignment retention. It does not yet implement full Intl options or close the recorded browser
numeric/data, platform AT and raster gates. Final verified revision/results are sent once published.

The final standard-options candidate passes 1,254 Release tests /121 suites (five original
ignores), its compiled/running source-copy consumer, fmt, strict workspace/all-target Release
Clippy, zero doc-test cases and 23 evidence-tool tests. Four final-source windows match 384 boxes,
256 text fields and 384 solid samples. All 87,030 independent standard/CLDR expectations pass;
899 browser differences remain explicit, alongside full option/style/paint/AT/raster gates.
Progress remains in_progress and App integration remains HOLD.

## App options acknowledgement and currency candidate — 2026-11-08

The App acknowledged published component 6ca9eb347649f6e324a5e3482adf5d7fb1d5c8d2 and continues
HOLD while separately preparing clickable design previews. Its accepted pins, main, manifests
and three locks remain unchanged. The user reaffirmed permission to send verified private
component versions/results to the App integration chat; no unverified work is sent as a candidate.

The isolated codex/currency-format-fidelity branch keeps renderer
e4463f6d394f98db6dd366fdf0285e6641169287, Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733 and Motion
ed9807a0d35ecf6eb7270b73649fed67b7fce72f. It adds typed standard currency display/sign options,
full resolved currency identities and numbering-system-safe separators. Units, alternate notation,
locale matcher and recorded browser/data/paint/AT/raster gates remain open. The exact verified
revision/results are sent once published; this does not authorize changing App dependencies.

The final currency candidate passes 1,266 Release tests /122 suites (five original ignores),
its compiled/running source-copy consumer, fmt, strict all-target Release Clippy, zero doc-test
cases and 29 evidence-tool tests. All 91,908 independent currency expectations pass; 8,362
browser differences remain recorded and open alongside the older standard matrix's 899.
Four final-source windows match 384 boxes, 256 text fields and 384 solid samples exactly.
No App main, manifest or lock is changed here. The App separately owns retirement of the
legacy ColorPicker/Devtools/old App paths and has confirmed preserving this work. Its accepted
pins and HOLD remain authoritative; the new library has no gfx_components dependency and this
candidate does not add a standalone ColorPicker or Inspector provider.

## Concurrent TextField repair

The separately reported controlled TextField submit reentrancy defect is owned by the App integration repair branch and is not fixed in this currency candidate.
This branch does not change Editor::submit or its renderer pin. The integration owner will
provide the exact verified repair revision; Progress adoption remains HOLD.


## Unit formatting candidate — 2026-11-08

The isolated codex/progress-unit-format branch starts at currency d026237d827364a09553eded64ff9b7f461e175d.
It keeps renderer e4463f6d394f98db6dd366fdf0285e6641169287, Tileink
3691b054d103f4e7f2e57ea114cb92a2a50f7733 and Motion ed9807a0d35ecf6eb7270b73649fed67b7fce72f.
It adds NumberStyle::Unit and NumberUnitDisplay with complete sanctioned identifiers, full CLDR
unit data and a shared exact plural-operand adapter. The exact-version official icu_plurals
raw-operands API is enabled; no dependency fork or SDK modification is introduced.

The workspace passes 1,277 Release tests /123 suites (five original ignores), the real
compiled/running source-install consumer, formatting and strict all-target Release Clippy.
All 84,900 independent unit and 91,908 currency expectations pass; 34 evidence-tool tests pass.
Four native theme windows match 384 boxes, 256 text fields and 384 exact solid samples.
The 3,224 unit browser differences and the earlier standard/currency differences remain open.
Progress stays in_progress; the full registry stays at five verified entries.

App pins remain HOLD. The App accepted the separate ColorPicker 1bfe673 extension and owns the
matching submit-reentrancy / built-in Devtools integration. Its acknowledgement says the App's
duplicate Picker has been removed. This unit candidate does not change that accepted integration
branch, the App manifests, or any App lockfile. Await the App's next verified matching revision
pair before integrating its independent fixes into this candidate line.

## Built-in inspector and RGBA integration

The integration baseline retains main 3a7aec0 and imports the published RGBA extension 1bfe6736.
Renderer 4dd503b26dbd26d32d9f0bafdcd336a3818e9e7b removes gfx_components and supplies the complete
inspector internally. The library continues to depend only on gfx_ui. Controlled text submit now
releases its source borrow before callbacks. ColorPicker remains a custom extension outside the
64 official registry entries. Progress/Currency/Unit candidates remain on HOLD and are not part
of this revision. App integration validates the direct Git pair and all three native lockfiles.

Validation for this pair: 1,219 workspace Release tests across 110 suites, five existing ignores;
formatting and strict all-target workspace Release Clippy pass. The ColorPicker tests pass again
(22 tests) after the current-toolchain array-chunk cleanup; four evidence-tool unit tests pass.
Isolated-worktree browser source dependencies were restored by their pinned SHA256 values;
no oracle assertions or recorded captures were changed. Native App light/dark picker commit/cancel
and the renderer-owned inspector window are validated by the consumer. Full registry completion
and unrelated Progress/Currency/Unit work remain outside this integration.

## Combined Progress/ColorPicker/inspector candidate — 2026-11-08

The independent codex/progress-integration branch merges 16fb9cd with 66205215 and pins the
combined fc3fdf62 renderer, Tileink 3691b054 and Motion ed9807a0. Full tests and sixteen actual
native windows pass; detailed measurements and immutable source identities are recorded in
[the combined candidate report](progress-integration.md). Existing App adoption remains HOLD.

## Root-alias order and Sonner integration candidate — 2026-11-08

This candidate combines the Progress/locale baseline eb004193 with published Sonner e4d99ec9.
It pins renderer ad2421602bdffedea2c48f9020eeb24ad60aebda and Tileink
2ac9c89fe567dac12d4af5af441e117eb5fa7a1e. Generated transparent root aliases share one native
sibling paint/reverse-hit order. Persistent overlay comparison includes previous output damage;
local redraw and unchanged zero-damage fast paths are verified. No component-specific Track
priority, forced full redraw, extra animation sampler, Taffy fork or Cosmic Text fork is added.

The final Git graph passes 1,327 component/CLI Release tests, the source-installed consumer,
53 tool tests and thirty native windows. It preserves Sonner custom-width/stack transforms and
modal-branch input/semantics. Full results and remaining gates are in
[Progress overlap](progress-overlap.md). Five of the 64 components remain fully verified.

The App's reported baseline is main 16b221fe269a3bbf7dff46ad2c023e4f4c6820ff with component
e4d99ec9, renderer 34156669 and Tileink 1fb6f760. Its UI/host Release counts are 598/66 with
38 native DX12 checks. This candidate does not update that graph; adoption remains HOLD until
the App accepts and verifies an immutable matching pair.

## Native context ownership follow-up — 2026-11-08

The candidate after 7397bff pins renderer ae3bc25dac9462182c1ce4f672f3e9c0a9a7f55f.
BuildContext::validate_widget_owner validates the actual widget's native window before node
liveness/candidate checks. Shared typed contexts (Direction/Tooltip), structural data and
controller lifetime registration use it before creating resources. Four failed-first regressions
cover real ID reuse across distinct native build contexts. No extra layout or presentation node
is introduced. This is a registration root-cause fix, with no font, Motion or Tileink change.

The final Git graph passes 1,331 component/CLI Release tests, the compiled/running source-installed
consumer, 53 tool tests and eight fresh native Direction/Card windows. The SDK passes 2,187
Release tests plus four documentation tests. Detailed evidence and the still-open optical-size
requirement are in [Native context ownership](context-ownership.md). App dependency adoption
remains HOLD; no App manifest or lockfile is edited.

## Multi-root Direction and cleanup follow-up — 2026-11-08

The candidate after bcb0e66 keeps renderer ae3bc25dac9462182c1ce4f672f3e9c0a9a7f55f,
Tileink 2ac9c89f and Motion ed9807a0. Official Taffy/Cosmic Text remain unchanged.
DirectionScope supplies shared nonvisual context to disjoint roots and explicit same-root nested
scopes. The existing single-root DirectionProvider and use_direction interface remain valid.
Repeated handle/root changes reuse one owner/value cleanup registration. Consumer-only native
retirement defers unrelated ancestry work; provider/scope retirement restores context immediately.
Failed-first regressions cover both cleanup defects. Measured CLDR generator inputs are
byte-pinned in Git; the unchanged integrity assertion passes.

The final graph passes 1,342 component/CLI Release tests in 128 suites, five original ignores,
documentation, formatting and strict all-target workspace Release Clippy. The source-installed
independent project compiles and runs. Fifty-three Python evidence tests and eight Node integrity
tests pass. Eight actual native windows cover original/fragment Direction in Nova/Vega Light/Dark:
240 matching boxes (max 0.002930px) and 32 keyboard/selection outcomes.
[Direction](direction.md) retains the input/executable hashes and reproduction details.

App adoption remains HOLD; no App manifest or lockfile is edited. Five of the 64 entries remain
fully verified. Pending consumer integration and optical-size fidelity are still open.

## Accordion direction and native lifetime candidate — 2026-11-08

This candidate follows 0881c55 and keeps the same renderer
ae3bc25dac9462182c1ce4f672f3e9c0a9a7f55f, Tileink 2ac9c89f and Motion ed9807a0.
AccordionState.dir adds a live optional resolved layout override without replacing Base context.
Owned source wrappers and neutral body hosts inherit layout flow; custom Trigger children receive
the source text recipe. A retained Root now retires callbacks on whole-window destruction and
ignores repeated retirement. Reentrant direction publication cannot reinstall old sources.

The frozen graph passes 1,355 Release tests/129 suites, the source-installed consumer's compile/run,
documentation, formatting and strict all-target workspace Release Clippy. Four fresh native
windows cover 28 states, 420 matching source/native boxes (max 0.018555px) and 252 keyboard checks.
Fifty-three Python and eight Node integrity tests pass. No SDK, font engine, Taffy or Motion change
is made. The old horizontal-focus pending note is corrected: pinned Base UI 1.6 has no Accordion
roving navigation, including horizontal orientation.

The optical-size and paragraph-base bidi gaps remain open and are recorded with the captures;
see [Accordion](accordion.md#verified-direction-checkpoint). Five of 64 entries remain formally
verified. App adoption remains HOLD; no App manifest or version lock is edited. The latest App
report was main 28a52e4ae2b3690b723594ada88e9261dbb1ec0a, still on component e4d99ec9,
renderer 34156669, Tileink 1fb6f760 and Motion ed9807a0, with 39 native UI acceptance checks.
That report is not acceptance of this candidate.

## Rich Accordion and shared selection-policy candidate — 2026-11-08

The candidate after ea95837 pins renderer 3b493d5998fbc3a2c0d4c9af351d656d92010845.
That SDK adds read-only TextSelectionPolicyReading over the existing native selection registry;
stable topology/policy revisions skip ancestry resolution and actual owner/window liveness is
validated before cached reads. Its frozen Git revision passed 2,191 workspace Release tests/41
suites and four documentation tests, formatting and strict all-target workspace Release Clippy.

The component uses that interface for passive rich captions and automatic Panel descendant
recipes. Shared native retirement releases retained Item callbacks on whole-window teardown.
Official Taffy/Cosmic Text, Tileink 2ac9c89f and Motion ed9807a0 remain unchanged.

The latest App report is main e20c1c0160a71c8600b8feb0065de5ab6cd7abac, 619 Release tests
and 41 native acceptance checks, still on component e4d99ec9 / renderer 34156669 / Tileink
1fb6f760 / Motion ed9807a0. That report is not candidate acceptance. App adoption remains HOLD;
no App manifest or lockfile is edited. Five of the 64 official entries remain fully verified.

The matching component graph passed 1,361 Release tests/129 suites, documentation, formatting
and strict all-target workspace Release Clippy, plus the independently compiled/running
source-installed consumer. Four native windows match 24 official states and 304 boxes
(maximum 0.02148438px), 16 interaction outcomes and 32 isolated underline bands.
The 1,970 frozen inputs, executable and 56 captures are bound in
[rich-content evidence](screenshots/accordion-prose-native.json). All 53 Python and eight Node
integrity tests pass. Complete polymorphic/font gates remain open; App adoption stays HOLD.

## Accordion source-inner customization candidate — 2026-11-09

The candidate after f952b15 keeps renderer 2b151f2709f13e82cbd96423963fb8ba4f0fc9f9,
Tileink 2ac9c89f and Motion ed9807a0, with official Taffy/Cosmic Text unchanged.
AccordionContent::configure_with_inner passes the actual source inner Rect and typed child
to the same lazy mount factory. Ordinary configure and outer StyleExt retain their semantics.
There is no extra layout node, alternate animation track or per-frame factory work.

The latest App report is main 51e90a36d4832ad83c732c8fed6d3329e50a3c03 with 627 Release
tests and 41 native baseline scenes plus the Backtests follow-up. It acknowledges f952b15 /
3b493d59 but preserves HOLD and e4d99ec9 / 34156669 / 1fb6f760 / ed9807a0. This candidate
does not edit App manifests or locks. The full 64-component/387-export target remains active.

The candidate also pins the shared keyboard-modality root fix. FocusOrigin::KeyboardInput is
a non-exhaustive enum addition distinct from Tab traversal. Ordinary unmodified pressed keys
reveal existing focus; modifiers/releases do not, and reentrant focus/availability callbacks
cannot deliver the originating key to a different owner. SDK validation passed 2,195 Release
tests/41 suites and four doc tests, formatting and strict all-target workspace Release Clippy.

The newest App report is main 309d1354e53a5ba33a3bc13f1a15ccac59ff0f1d, 633 Release tests
and 42 native UI scenarios, still preserving the accepted dependency graph and HOLD.

The final candidate graph passes 1,368 Release tests/129 suites (five existing ignores), the
independent source-installed consumer's compile/run, documentation, formatting and strict workspace
all-target Release Clippy. Fifty-three Python evidence tests and eight Node integrity tests pass.
Eight real native windows match 52 official states, 628 boxes (maximum 0.02343750px), 32 interaction
outcomes, 120 inner-background samples and 32 isolated underline bands/5,172 RGB samples. Two more
native windows verify focus-redirection and disabled-owner reentry safety.

The actual source-positioned Trigger now maps to the existing Header peer paint/reverse-hit layer;
this prevents a later ordinary Panel from masking its focus shadow. No layout engine patch,
focus-only boost, extra wrapper or animation clock is introduced. The matching renderer is exactly
2b151f2709f13e82cbd96423963fb8ba4f0fc9f9. All frozen inputs, binaries, captures and receipts are bound
in [the final checkpoint](screenshots/accordion-inner-native.json). Complete polymorphic/font/bidi
and full-registry gates remain open; five of 64 entries are formally verified. App adoption remains
HOLD until a matching pair is explicitly accepted and validated in the App chat.

## Tooltip cursor-reference candidate — 2026-11-09

This checkpoint follows component 1f4297e5b813e42b706c8270d5f26f7447120a47 and keeps the matching
renderer 2b151f2709f13e82cbd96423963fb8ba4f0fc9f9, Tileink 2ac9c89f and Motion ed9807a0.
Official Taffy/Cosmic Text remain unchanged. No new dependency, clock or layout wrapper is added.

TooltipProps accepts TooltipCursorAxis::None/X/Y/Both and a live track_cursor_axis_source.
Retained client-point projection leaves the real trigger geometry available to shared hover logic.
Keyboard-opened tooltips keep their DOM reference; disabling tracking while open keeps the source
reference lock until physical unmount. Both excludes actual portal pointer hits. Default unstyled
DialogButton captions now center in fixed widths; explicit caller alignment remains authoritative.
Failed public Content reconfiguration no longer cancels its still-working cursor projection.

The final graph passes 1,377 Release tests/129 suites (five original ignores), the independent
source-installed consumer compile/run, documentation, formatting and strict workspace all-target
Release Clippy. Fifty-three Python evidence tests and eight Node integrity tests pass. Sixteen real
native windows match 112 official states/224 boxes within 0.01171875px, with actual retained-owner
checks. [The checkpoint](screenshots/tooltip-cursor-native.json) binds all inputs, final executable,
receipts and 49 capture files. Cursor geometry/input fidelity does not prove complete touch,
clipping, handle/render, DPR/motion or generic UA-focus/text raster parity. Formal status stays 5/64.

The latest App report is main c5433f37ad77b3ff43215b1d5206da021c76f6fb, 636 Release checks and
42 native UI scenarios, still on accepted component e4d99ec9 / renderer 34156669 / Tileink 1fb6f760 /
Motion ed9807a0. App adoption remains HOLD; no App manifests or locks are changed by this candidate.
The complete 64-component/387-runtime-export port, accepted integration and legacy retirement remain
required and unproven.

## Default native action focus candidate

This candidate builds from b2b67c95e37aae35c9ef741e14cd3c8453e5c13b and pins renderer
d5d5e34f987a277be3454ed89c5f38a661f615ba. Tileink remains 2ac9c89fe567dac12d4af5af441e117eb5fa7a1e
and Motion remains ed9807a0d35ecf6eb7270b73649fed67b7fce72f. Taffy and Cosmic Text remain official.

The SDK adds RectOutlineLayer and Rect::outlines/get_outlines/clear_outlines: independent
front-to-back foreground strokes with signed centerline offsets and current/explicit/minimum
radii. Ordinary rings and shadows remain separately owned. Same-owner pointer focus now retains
keyboard modality without synthesizing another Focused event; explicit requests and real
transfers preserve their separate contracts. Default DialogButton actions bind the source cue
to live visible-focus/token state; caller property overrides remain authoritative.

Final verification passes 1,379 component Release tests/129 suites (five original ignores),
independent source install/consumer compile-run, docs, fmt and strict workspace all-target Release
Clippy; 54 evidence and eight reference-integrity tests pass. Twenty actual native windows cover
36 new focus states and the prior 112 cursor states. SDK verification separately passes 2,202
Release tests/42 suites (three original ignores), docs, fmt and strict Clippy.
[The bound evidence](screenshots/native-action-focus-native.json) records the complete frozen
graph, executables, terminal receipts and captures.

The source/default Windows 1x focus subset is proven; custom-border/arbitrary-DPR and full
Tooltip/font/raster acceptance remain open. Formal status stays 5/64. Preserve the App's accepted
graph and HOLD until its owner explicitly accepts a verified candidate; this change edits no App
manifest or version lock.


## Physical Portal source ancestry candidate

This candidate builds from component 8b9d13e1181701142c66c74bdf4ceb1c7ed3c543
with unchanged renderer d5d5e34f987a277be3454ed89c5f38a661f615ba. Tileink remains
2ac9c89fe567dac12d4af5af441e117eb5fa7a1e and Motion remains
ed9807a0d35ecf6eb7270b73649fed67b7fce72f. Taffy/Cosmic Text remain official;
no SDK source, App manifest or App lock is changed by this checkpoint.

All seven actual Portal surface implementations now share physical source/native
boundaries. Card spacing, small-title and descendant-slot selectors, named Header
container queries and CSS inline direction stop at that boundary. Logical React-style
contexts remain logical. Failed-first regressions also fix omitted native FieldSet
resets in Combobox, the shared menu surface and NavigationMenu. No public API is
removed and no per-frame layout/tree rebuilding is introduced.

Final validation passes 1,394 Release tests/132 suites (five original ignores),
the actual copied-source consumer compile/run, docs, fmt and strict workspace
all-target Release Clippy. Fifty-eight evidence and eight reference-integrity tests
pass. Twenty actual native windows cover 12 new Card states/156 boxes plus the prior
160 FieldSet states/64 trusted actions/2,240 readings. The Card box maximum is
0.0029296875px; all 60 solid paint probes match exactly. The frozen
[proof](screenshots/card-portal-native.json) binds final executables, input snapshots,
terminal receipts and archived captures.

Formal completion remains 5/64. Complete CSS/text/body inheritance across Portals,
other families' structural selectors, custom target containers and the separate
font optical/raster/DPR gates remain open. Complete port acceptance and legacy
retirement are still required.

The App's latest accepted publication is main 0c621b0ae1eaf5607e289c1d260efb4decd64a67,
with 639 UI Release checks and 70 Host checks reported by its owner. Its accepted
component e4d99ec9edfa8d8ab6725fc33726f83fef08f984, renderer
341566696f8be1f6d8e354cc4f073154df2b6bc6, Tileink
1fb6f7602bc99d5a19dfec421b19e56c532a059b and Motion ed9807a0 remain unchanged.
Continue HOLD until the App owner explicitly accepts a verified revision pair.


## Selection paint candidate — HOLD

This checkpoint pins published renderer da158a60d80695304e455798358696e4f5f317d0
and retains Tileink 64a4aedbbe54dd7ea65be2029a49d9ad81fc55db / Motion ed9807a0.
TextSelectionBox is an additive paint-only API; Input chooses Font and Textarea
keeps Line. Logical/copy/range geometry remains unchanged. A selected editor
hides its insertion caret. The SDK caches visible-range paint metrics without
reflow and fills overlapping translucent highlight boxes once.

The immutable source/native matrix has 32/40 exact solid-background matches;
all eight remaining mixed-size/internal-input-centering cases are retained.
See selection-paint.md and its evidence bundle for exact validation scope.
The actual Git/source-copy consumers pass all Release checks. The App's owner
last reported main 3820de2ec6974d4c579c1876c789e85b43995ed6 while continuing HOLD
on its accepted e4d99ec9 / 34156669 / 1fb6f760 pair. No App source, manifest or
dependency lock was changed by this chat. Continue HOLD; do not auto-adopt or
merge this candidate.

## Slider formats and logical thumb indices candidate — HOLD

This candidate starts from component 10d48f64aaa258e5c6a99140a60c8d309f1483e6
and keeps renderer da158a60d80695304e455798358696e4f5f317d0, Tileink
64a4aedbbe54dd7ea65be2029a49d9ad81fc55db and Motion ed9807a0.
It adds reactive SliderState.format with typed number options, preserves the pinned source's
post-render options-reference ordering, and shares logical thumb indexing across view, keyboard,
input, direct press and form paths. Invalid replacements remain atomic; failed frames cannot
commit an options effect. No App code or dependency lock changes.

The final component workspace passes 1,422 Release checks / 138 suites (five existing ignores),
including actual source-copy consumer compile/run; docs, fmt and strict all-target Clippy pass.
The official 55-case/four-profile matrix covers 1,004 valid states and 24 expected rejections.
The final binary completes 196 native windows / 980 states; source geometry stays within
0.015251px. Seventy-seven checker and eight reference tests plus all 387 exports pass.
See slider.md and screenshots/slider-format/validation.json for the bound scope and limitations.
Formal full-port completion remains 5/64.

The App owner reported main 838a38d85b018da4829d83a6e1dc35b4d984e1c5 with 665 UI /
76 Host Release checks and separate historical/native flows validated. Its accepted shadcn
e4d99ec9edfa8d8ab6725fc33726f83fef08f984, renderer
341566696f8be1f6d8e354cc4f073154df2b6bc6, Tileink 1fb6f760 and Motion ed9807a0
remain unchanged. Continue HOLD; do not auto-adopt or merge this candidate.

## Slider alignment candidate — HOLD

This candidate starts from component 1fcf50f2425873a69ebebf3f80794b77f368d744 and keeps renderer
da158a60d80695304e455798358696e4f5f317d0, Tileink 64a4aedbbe54dd7ea65be2029a49d9ad81fc55db and
Motion ed9807a0. SliderState/Snapshot gain thumb_alignment with public SliderThumbAlignment
Center / Edge / EdgeClientOnly. Default Edge is unchanged; native EdgeClientOnly shares settled
client behavior with Edge because native windows do not hydrate server markup. Mode switches
preserve node/form/value identity and use the source's observer/press-radius lifetimes.
No renderer API, App source, manifest or dependency lock is changed.

Final validation passes 1,425 Release tests / 139 suites (five original ignores), actual source-copy
consumer compile/run, docs, fmt and strict workspace/all-target Clippy; 86 evidence-tool tests,
eight reference tests and all 387 exports pass. Sixty-four actual windows repeat 516 official
states; value/events/forms/focus/disabled comparisons have no mismatches. Twelve solid paint
probes match. Four vertical indicator Y deltas of 0.0281219482421875px are independently proved
from the official positive bottom/height CSS percentages and Chromium's 1/64px truncation.
They stay explicitly recorded; no general tolerance relaxation or Taffy/component compensation
is used. See slider-alignment.md and screenshots/slider-alignment/validation.json.

The App owner reported main 5b35d97f4abd97d643700c1873fc1be6e09417ae, with 677 UI / 84 Host
Release checks and its historical/native flows validated. It continues accepting component
e4d99ec9edfa8d8ab6725fc33726f83fef08f984, renderer 341566696f8be1f6d8e354cc4f073154df2b6bc6,
Tileink 1fb6f760 and Motion ed9807a0. Preserve that accepted graph and HOLD; do not auto-adopt
or merge this candidate. Formal full-port completion remains 5/64.


## Public Slider Root metadata candidate — 2026-11-09

Candidate codex/slider-accessibility-c404439 extends c404439bb2bbe86f5d28b52e14cf1d8c18d1408d.
Renderer stays da158a60d80695304e455798358696e4f5f317d0; Tileink stays
64a4aedbbe54dd7ea65be2029a49d9ad81fc55db; Motion stays ed9807a0d35ecf6eb7270b73649fed67b7fce72f.
SliderProps gains independent labelled_by/described_by sources and is Clone, not
Copy. Root aria-label/described_by stay on the group; only labelled_by reaches
private inputs. ColorPicker uses its named channel group as the actual range label.
1429 Release tests / 140 suites / five original ignores, strict all-target Clippy,
93 Python / eight reference tests and 32 real windows / 256 states pass in their
recorded scope. Actual own-process Windows UIA still reports the weaker fallback
name and missing help: two common SDK bridge defects are isolated separately.
This is structural metadata evidence, not completed native platform acceptance.
Continue HOLD: App accepted-pair and its separate zero-value Slider fix do not change.
The complete registry remains five verified / 59 in progress. See slider-accessibility.md.


## Native Slider platform candidate — HOLD

This candidate starts from component ecd910a8a7be64721204f04440d68b2ff84d7a03 and
pins renderer f67126cb962a6b6c1bbf25d0dd7756c2034452ac. Tileink64a4aedb and Motioned9807a0
remain unchanged. The renderer corrects direct-label priority and derives Windows FullDescription
from current declared targets without changing raw semantic metadata or layout.
SDK verification passes 2,240 Release tests / 40 suites / three original ignores,
docs, fmt and strict all-target Clippy, with nine focused related-text regressions.

Component verification passes 1,429 Release tests / 140 suites / five original ignores,
including actual source-install consumer compile/run, docs, fmt and strict workspace/all-target
Clippy. One hundred and one Python and eight reference checks pass. Thirty-two real windows repeat all
256 raw-metadata states within 0.012512px.
Thirty-two independent Windows UIA windows compare 200 name/description properties:
180 exactly match the official browser; 20 repeated-IDREF text properties
remain explicit differences of the native ordered-unique relationship contract.
This is bounded initial platform evidence, not full accessibility or component parity.
See slider-platform.md and screenshots/slider-platform/validation.json.

The App owner explicitly accepted component112aa8528375a538da2543ff38bab61a3e7fe605
with renderer341566696f8be1f6d8e354cc4f073154df2b6bc6 / Tileink1fb6f760 / Motioned9807a0
after actual zero-value Shares/USD/% switching and 690 UI Release checks / 47 opt-in ignores.
Its main publication and final combined checks are still owner-reported separately.
Preserve that accepted graph and HOLD on this separate ARIA/alignment/SDK candidate.
Formal registry completion remains five verified / 59 in progress.


## Integrated Slider initial-hidden recovery — HOLD

This candidate reconciles the accepted isolated 112aa852 correction with component da5ed768
and its renderer f67126cb / Tileink64a4aedb / Motioned9807a0 graph. Only cached invalid
edge measurements retry after positive extents; existing finite caches, Center behavior,
mode/observer lifetimes, values, callbacks and retained input identities stay intact.
The full candidate fails the zero-value hidden-to-visible test before the correction.

The final workspace passes 1,433 Release tests / 141 suites / five original ignores,
actual source-install consumer compile/run, docs, fmt and strict workspace/all-target
Clippy. Targeted checks pass 47 Slider internal tests plus all seven visibility/alignment
integration tests, including 24 Edge/EdgeClientOnly hidden or zero-width semantic scenes.
107 Python and eight reference checks pass. Actual windows repeat 12 visibility scenes /
60 states, 64 alignment scenes / 516 states and 32 metadata scenes / 256 states.
Another 32 real Windows UIA scenes compare 200 name/FullDescription properties:
180 match exactly; twenty repeated-IDREF string differences stay explicit. Four existing
Chromium fixed-point alignment differences are classified without a general tolerance change.
All 1,544 adjacent freshly captured PNGs exactly match their existing archived bytes;
72 new visibility/reference PNGs complete the new evidence bundle.
See slider-visibility-integration.md and screenshots/slider-visibility/validation.json.

App owner reports main 676cc3a73d0e970eaefa8cd3df9911341ad06a25 with accepted component112aa852 /
renderer34156669 / Tileink1fb6f760 / Motioned9807a0. UI 698 pass/48 opt-in ignores, Host98/3,
Core+Engine125/0, Engine client12/1 and workspace/packaging23/1 pass; seven targeted DX12
scenarios and real historical/strategy Engine flows passed. These are owner-reported results,
not this component candidate's integration acceptance. Preserve the accepted App graph and HOLD.
The complete registry stays five verified / 59 in progress.

### Source installer checkout ownership

The generated installer bundle stores only paths relative to the component repository.
Rust resolves embedded bytes with the current CLI manifest directory, and Cargo watches
manifest-relative inputs and the source directories for changes to the file list.
A shared build directory previously retained absolute file paths from an earlier Git worktree.
The installer could then copy valid but outdated component source while compiling a newer
CLI. A Release regression checks each embedded file against the current checkout, and the
consumer compile-run includes API introduced by the candidate it installs.

## Accepted Win32 minimize and restore integration — 2026-12-04

The App confirmed revision `820d1777e89dc4663b39bb52d56d566b40542bee` with shadcn
`faa3efbac863c20487e077f56564f44ddd8f03c5` and renderer
`e6d803390a64f7b0b2df900260e5d3541c2bb948` in all three lockfiles.
The title bar insets stay within the client area. The client area is empty on
minimize, and restoration publishes the recovered size and requests a repaint.
Two connected App window cycles reported 3440×1392 → 0×0 → 3440×1392.
The App reported 1,987 renderer, 683 shadcn, 987 App UI and 309 Host Release
tests passing, along with four separately enabled UI regressions.

The independent Combobox candidate uses renderer
`52b4acf5345d3948abd447507e097f969175c5ae` for its Release verification.
The dependency combinations require separate validation before App adoption.


## Card inline widgets candidate — HOLD

This independent shadcn candidate pins renderer
`75c263ac65260e8d85176e7f153e99389d2425a7`. The renderer publishes native
inline-object extents and projected placements. Shadcn consumes them through
`InlineText::configure_with_widgets`, retaining the actual Badge and Button
instances during text reflow. The [Card validation](card.md#inline-content-and-literal-text)
records keyboard and pointer behavior, resize identity, and the residual box differences.
The App's accepted Win32 minimize and restore pair remains its integration baseline.

The candidate passed 1,541 Release tests in 160 suites with seven existing
ignores, including a separate application built from CLI-installed component source.
The reference integrity suite passed eight tests, and the actual DX12 and
Chromium comparison matched the documented geometry over 30 retained states.


## Card inline object baselines candidate — HOLD

The Card branch updates the renderer to
`4d795f268cae8fb0824cd9b1553782dbe7c7336e`, retaining the same official
Cosmic Text, Taffy, Tileink and Motion revisions. Its paragraph strut
also applies when an object occupies its own row. The renderer passed
2,311 Release tests in 49 suites with four existing ignores, formatting
and strict workspace/all-target Release Clippy. This includes the intrinsic
measurement path and a failed-first 17px versus 18px baseline regression.

The updated Card comparison matches all vertical bounds in 30 actual DX12
and Chromium states, including the originally failing narrow Vega Badge.
Its strict vertical gate fails on the previous pair and passes on this one.
See [Card inline content](card.md#inline-content-and-literal-text) for the
remaining fractional advance differences. The installed reference still
passes all eight integrity tests. The App's Win32 minimize and restore pair
remains its accepted configuration.

The component workspace passed 1,541 Release tests in 160 suites with seven
existing ignores, including compilation and execution in a separate application
using CLI-installed sources. Formatting and strict all-target Release Clippy passed.


## Prepared Inter optical fonts candidate — HOLD

The native theme uses renderer `d22b7a3553bcb0ad885f5566a1186dbe4932ff27`.
The bundled Inter collection registers six optical instances at window startup,
using 16, 18, 20, 24, 28 and 32 logical px. Larger sizes use the 32px instance.
Unlisted in-range sizes retain the original Inter face. The aliases stay out
of implicit fallback, and layout and paint share the selected face. The
official Cosmic Text, Taffy, Tileink and Motion revisions are unchanged.

Renderer validation passed 2,313 Release tests across 49 suites, with four
existing ignores, formatting and strict all-target Release Clippy. The
component workspace passed 1,541 Release tests across 160 suites, with seven
existing ignores, including the copied-source consumer. Formatting and
strict all-target Release Clippy passed. The pinned source integrity suite
passed eight checks and the Python tools passed 108 tests.

Actual DX12 and unchanged Chromium profiles passed 30 Card states, 96 dynamic
typography rows and the default Card structure, Empty, Label and Portal layout
comparisons. See [optical sizing and limits](cosmic-text-optical-sizing.md).
The App's accepted Win32 pairing remains shadcn
`faa3efbac863c20487e077f56564f44ddd8f03c5` with renderer
`e6d803390a64f7b0b2df900260e5d3541c2bb948`. No App adoption is requested.

## Windows document font fallback candidate — HOLD

Renderer `8fdf474f033777e86b7da780f61e3c3e7a721d9f` adds preferred
script-family ordering to text preparation using the existing Cosmic Text
shaper. It picks an installed face for missing clusters and restores
authored style spans before editing. Stable text reuses its selected
faces. The pinned Cosmic Text and Taffy sources are unchanged.

The shadcn Windows theme enables the reference's Arabic and Han family
choices by document language. The accepted App pair remains shadcn
`faa3efbac863c20487e077f56564f44ddd8f03c5` with renderer
`e6d803390a64f7b0b2df900260e5d3541c2bb948`.

Renderer Release verification passed 2,315 tests in 49 suites, with four
existing ignores. The component workspace passed 1,542 Release tests in
160 suites, with seven existing ignores, including exact CLI bundle
verification and a separate executable using installed sources. Formatting,
documentation tests and strict all-target Release Clippy passed in both
repositories. The component also passed 113 evidence-tool tests and
eight source integrity checks.

With the immutable pair, 65 native windows cover both language-matched
Chromium groups and a regional Japanese control. Each comparison has
64 rows with matching font families, no missing glyphs, at most 0.023px
advance difference and one physical pixel of ink-width difference.
All 30 Card inline interaction states and 24 Portal states pass again.
See [Card font comparison](card-font-fallback.md) for the matrix and
coverage limits.

## Toggle custom-content activation candidate

Renderer 22bb1ce77067f898ca41d9eec928aa7aa8ed9c81 adds opt-in primary-click routing for controls
with authored non-focusable descendants. The raw child keeps press ownership and can stop click
propagation. An unstopped matching gesture focuses and activates the same control through its
existing pointer activation path. Toggle and ToggleGroupItem opt in for custom content.

The renderer passed 2,293 Release tests with four existing ignores, formatting and strict
all-target Release Clippy. The component workspace passed 1,556 Release and documentation tests
with seven existing ignores, including the installed-source consumer. Formatting and strict
all-target Release Clippy passed. Four DX12 windows match 28 behavioral states in Chromium 158 across Nova and Vega in both modes, and four
additional DX12 windows passed the established Toggle and ToggleGroup regressions.
The evidence tools and pinned source checks passed 113 Python and eight Node tests.
See [Toggle parity and the cross-descendant release difference](parity.md#native-toggle).

## Toggle shared click target candidate

Renderer c1cc2cf5557804ae58a900c8213feb0fbad6e4da uses the pressed and released hit leaves to
start an opted-in click at their lowest common ancestor within one control. Press ownership
still determines MouseUp delivery. Separate input owners, invalidated press leaves and pointer
scope boundaries cancel the composed click.

Four DX12 windows matched 48 Chromium interaction states. The native and Chromium fixtures
use a 400 by 260 logical viewport to fit the complete callback log, with both controls'
position and size checked within one logical pixel per state. Four established Toggle and
ToggleGroup window scenarios passed again.

Renderer Release passed 2,294 tests with four existing ignores. The component workspace passed
1,556 Release and documentation tests with seven existing ignores, including independent source
installation. Formatting and strict all-target Release Clippy passed in both repositories.
The 113 Python evidence tests and eight pinned source checks passed. See [Toggle parity](parity.md#native-toggle).

## ToggleGroup automatic item values candidate

With renderer c1cc2cf5557804ae58a900c8213feb0fbad6e4da, the ToggleGroup queue resolves
absent and empty member values once per reservation. `ToggleGroupItemValue::Automatic`
expresses an omitted value for push, insert, and replacement. Existing string arguments
supply the authored value when nonempty. Reordering and reconfiguration preserve retained
item values, and an automatic replacement receives its own identity.

The component workspace passed 1,557 Release and documentation tests with seven existing
ignores, including the installed-source consumer. Formatting, strict all-target Release
Clippy, 113 Python evidence tests and eight pinned source checks passed. Four DX12 windows
matched 52 Chromium states. Four established Toggle and ToggleGroup window regressions
passed again. See [ToggleGroup value parity](parity.md#native-togglegroup).

## Toggle inline direction candidate

With renderer c1cc2cf5557804ae58a900c8213feb0fbad6e4da, Toggle resolves its nearest
visual layout declaration. ToggleGroup applies the same direction to its row and retained
items. The group's authored state supplies a fallback outside a declaration. The Base
DirectionProvider governs keyboard movement independently, and the outline padding and
joined edges use the source's physical sides.

Four DX12 windows matched 28 Chromium states across Nova and Vega in both modes. Native
control, label, and icon geometry each stayed within one logical pixel of the recorded boxes.
The final run reproduced the paired screenshots byte for byte. Four existing Toggle and
ToggleGroup window regressions passed again.

The component workspace passed 1,560 Release and documentation tests with seven existing
ignores, including independent source installation. Formatting, strict all-target Release
Clippy, the three direction regressions, and the final native proof passed. The 113 Python
evidence tests and eight pinned source checks passed. See [Toggle direction](parity.md#native-toggle).

## Toggle authored content inheritance candidate

With renderer c1cc2cf5557804ae58a900c8213feb0fbad6e4da, Toggle and ToggleGroupItem
provide the recipe's live text style and SVG defaults to authored descendants.
Explicit typography, color, SVG sizing and pointer policy take precedence. Nested
inline-start and inline-end data markers update physical padding without recreating
content. The renderer pin comes from the previously verified common-descendant click
candidate.

Four DX12 windows matched 28 settled Chromium states and reproduced the paired
screenshots byte for byte. Twelve existing Toggle and ToggleGroup DX12 regressions
passed again. The component workspace passed 1,562 Release and documentation tests
with seven existing ignores, including independent source installation. Formatting,
strict all-target Release Clippy, 113 Python evidence tests, and eight pinned source
checks passed. See [Toggle parity](parity.md#native-toggle) for the comparisons and
remaining timing and composition coverage.

## ToggleGroup availability and focus candidate

Renderer 94c06740ebca9d6265921bfce89d00564d752dbd on `codex/blur-unavailable-focus-before-recording`
validates committed focus at the recording barrier. Explicit interaction requests settle before
the normal blur runs for an unavailable owner. Native paint and accessibility then publish the
same focus state without waiting for another key event. The renderer passed 2,320 Release and
documentation tests with four existing ignores, formatting, and strict all-target Release Clippy.

ToggleGroup initializes its positional highlight after descendants commit as a batch. Later
availability, reorder, and membership changes preserve that position. Native availability controls
whether the highlighted member can accept sequential focus, independently of selection and the raw
Tab policy. Arrow navigation skips unavailable members and ignores modified keys.

Twelve DX12 comparison windows matched 148 Chromium states. Another twelve DX12 windows
passed established Toggle and ToggleGroup regressions. See [ToggleGroup parity](parity.md#native-togglegroup)
for the empty, all-disabled, live disable, and retained-position captures.

This renderer candidate and the App-accepted minimized-client revision
e6d803390a64f7b0b2df900260e5d3541c2bb948 come from separate lineages. App integration
must also validate its previously accepted minimize and restore behavior.

The component workspace passed 1,562 Release and documentation tests with seven existing
ignores, including the independent source-install consumer. Formatting, strict all-target
Release Clippy, 113 Python evidence tests and eight pinned-source checks passed. Chromium
reproduced all 148 recorded states and both published browser captures.

## Sequential Tab origin candidate

Renderer f2a74736550afcdbba7564f352b2b2d2c8217c6f on `codex/retain-sequential-focus-origin` retains the attached
owner's Tab starting position when availability ends actual focus. Raw keys, IME, Space
activation, and accessibility use committed focus ownership. A pruned ancestor stands for
the location of its subtree. Native traversal projects the position through the active portal
and scope order. Refocusing, explicit clear, and removal retire the position. Chromium's
position after moving or removing the former owner remains a separate fidelity case.

The renderer passed 2,324 Release and documentation tests with four existing ignores,
formatting, and strict all-target Release Clippy. Twelve shadcn DX12 comparison windows
matched 172 Chromium states, including 24 additional states around forward Tab, reverse
Tab, and re-enabling before traversal. The 148 earlier browser states reproduced exactly.
Twelve further DX12 windows passed established Toggle and ToggleGroup regressions.
See [ToggleGroup parity](parity.md#native-togglegroup) for the matched captures.

The previously accepted App minimize/restore renderer revision
e6d803390a64f7b0b2df900260e5d3541c2bb948 comes from a separate lineage. Record this as a
standalone candidate for App-side integration and minimize/restore verification.

The component workspace passed 1,562 Release and documentation tests with seven existing
ignores. Formatting, strict all-target Release Clippy, the independent source-install consumer,
113 Python evidence tests, and eight pinned-source checks passed.

## Tab position across structural edits candidate

Renderer 077ff49ba2f9db6e8069e9b10747f2f8ec84918c on `codex/retain-tab-gap-on-structural-edits`
converts a detached focus origin into its former parent and sibling offset. Committed layout
operations rebase that position, including a retained widget moving out of its old slot.
Rejected mutation batches preserve the origin. A formerly focused portal anchor still orders
its scope while it occupies a node. The renderer passed 2,328 Release and documentation tests
with four existing ignores, formatting, and strict all-target Release Clippy.

Sixteen DX12 comparison windows matched 228 Chromium states. The 56 new states cover direct
removal and moving the former owner, with forward and reverse Tab. The previous 172 browser
states reproduced exactly, and twelve additional DX12 windows passed Toggle and ToggleGroup
regressions. The [parity evidence](parity.md#native-togglegroup) includes screenshots of each
new focus transition.

The component workspace passed 1,562 Release and documentation tests with seven existing
ignores. Formatting, strict all-target Release Clippy, the independent source-install
consumer, 113 Python evidence tests, and eight pinned-source checks passed.

The App-accepted minimized-client revision e6d803390a64f7b0b2df900260e5d3541c2bb948 belongs
to a separate renderer lineage. The App integration still requires the accepted combination
and its native minimize/restore checks.

## ToggleGroup in Toolbar candidate

This component candidate retains renderer 077ff49ba2f9db6e8069e9b10747f2f8ec84918c.
The native Toolbar root, group and button let ToggleGroup share the Toolbar's Tab
entry and directional order while retaining its own selection. The composition projects
only committed authored members and restores local Tab policy when a member leaves.
Focusable disabled Toolbar buttons retain text contrast and block activation. Native
disabled toggles stay unavailable to navigation.

Twelve DX12 windows matched 156 Chromium states, including horizontal and vertical
navigation, RTL, and disabling a group or the whole Toolbar. The previous sixteen
ToggleGroup comparison windows and twelve Toggle/ToggleGroup regression windows passed.
The [parity report](parity.md#togglegroup-inside-toolbar) links the matching captures.

The component workspace passed 1,564 Release and documentation tests with seven
existing ignores. The source-install consumer, formatting, strict all-target Release Clippy,
113 Python evidence tests and eight pinned-source checks passed.

The App still owns adoption of a paired component and renderer revision. This candidate
uses the earlier standalone renderer lineage and requires preserving the App's accepted
native minimize/restore behavior when integrating its locks.

## Toggle focus-shadow motion candidate

This component candidate retains renderer 077ff49ba2f9db6e8069e9b10747f2f8ec84918c.
Toggle paints the expanding focus shadow as a border-box layer in its retained opacity
scope. Fill, border, text color, opacity, and the complete shadow list retarget
independently through native Motion. Space can update the value while preserving an
in-flight focus shadow. The implementation removes the decorative focus-border node
and leaves Taffy geometry independent of motion.

The browser oracle captured 108 states. Standalone tests check geometry, alpha and
reversal duration at exact native Motion playheads. Twelve DX12 motion windows cover
standalone and joined variants and compare the actual halo before and after Space.
The previous 40 Toggle, ToggleGroup and Toolbar Windows scenarios passed too.
See [the parity evidence](parity.md#toggle-focus-shadow-motion).

The component workspace passed 1,566 Release and documentation tests with
seven existing ignores, including independent project source installation.
Formatting, strict all-target Release Clippy, 113 Python evidence tests and eight
pinned-source checks passed.

This renderer revision still belongs to the independent component candidate lineup.
App adoption must preserve and verify the accepted native minimize/restore behavior.

## Field responsive child width candidate

This component candidate uses renderer bb29af36ed51a4b1054f81fc0a68c747f2e7ea04.
The renderer layers normal descendant widths under explicit widget widths
and fixed size rules. The component resolves immediate source children and
the nearest FieldGroup content-box threshold before layout. Current defaults
restore when children are reparented. Checkbox contributes the border and
mounted indicator to its intrinsic width.

The renderer passed 2,356 Release and documentation tests, with four existing
ignores, formatting, and strict all-target Release Clippy. Twenty actual
Chromium and DX12 Field layouts match across Nova and Vega in light and dark
mode. See the [Field evidence](screenshots/field-child-width/summary.json).

The component workspace passed 1,626 Release and documentation tests with
seven existing ignores. A separate source-install consumer preserves authored
widths. The Windows comparison also passed 52 label-association states, 152
label-focus states, 300 standalone Checkbox validation states and the authored
Checkbox paint profiles. The composed native Field windows passed in both
themes. The pinned browser reference checks and evidence-tool tests passed.

The App-accepted minimize and restore pairing is recorded independently.
App integration follows the paired revision and acceptance process above.

## FieldError retained row candidate

The component continues to use renderer bb29af36ed51a4b1054f81fc0a68c747f2e7ea04.
FieldError retains native list rows by their index in the deduplicated
sequence. It updates text and accessible names on those rows, retires missing
keys and removes generated rows when the feedback leaves the list branch.
Replacing the input state preserves rows with surviving keys.

The component workspace passed 1,627 Release and documentation tests with
seven existing ignores, formatting, and strict all-target Release Clippy.
Chromium and Windows DX12 agree across 52 feedback states and 68 list-row
states in four themes. The independent Field source-install consumer also
passed. Native validation regressions cover 252 grouped and 300 standalone
Checkbox states, plus clearing and restoring Field feedback relationships.
See the [comparison receipt](screenshots/field-error-rows/summary.json).

## Field part typography candidate

The component continues to use renderer bb29af36ed51a4b1054f81fc0a68c747f2e7ea04.
Field text style defaults live on the actual part owners and reach both
authored hierarchy and runtime children. FieldTitle applies disabled alpha
over the whole subtree and gives the optional content host a layout box
only when children are mounted. Caller type and color overrides continue
to follow the native cascade.

Chromium and DX12 match 112 text readings and ink samples across 16 states,
including invalid color, disabled opacity, caller overrides and live theme
changes. Existing FieldError row and composed Field scenarios passed, as
did the independent Field source-install consumer.
See the [comparison receipt](screenshots/field-part-typography/summary.json).

The final workspace passed 1,630 Release and documentation tests with
seven existing ignores. Formatting, strict all-target Release Clippy,
the browser reference checks and evidence-tool tests also passed.

## Standalone Toggle state ownership candidate

This revision pins renderer bb29af36ed51a4b1054f81fc0a68c747f2e7ea04.
Toggle::configure_controlled lets the application publish the authoritative
pressed value. Existing local state ownership and group-owned state still use
the same availability and activation transaction.

The real native keyboard scenario and 40 Chromium/UI Automation phases cover
both Nova and Vega in both modes. Authored semantic Text supplies an unnamed
custom Toggle's accessible name. Bare visual Text still has no automatic
name projection on this renderer revision, so the strict audit keeps Toggle
in progress. The [matching and remaining cases](https://github.com/Jianqoq/gfx_ui_shadcn/blob/eed781ff57e39e16d29facb818418ce6f7f76843/docs/screenshots/toggle-standalone/summary.json)
are tied to the same Release executable.

## Standalone Toggle acceptance pairing

The standalone Toggle acceptance revision pins renderer
ccf6d7cf77906ae93c7f7729602f3914f6bef2cd. The renderer supplies name fallback
from visible plain Text only when a control opts into that policy. Toggle opts in
when configuring authored content. Explicit names and label references retain
precedence, and semantic flags continue to exclude hidden or protected content.

The renderer passed 2,328 Release tests with three existing ignores, four
documentation tests with one existing ignore, formatting and strict Release
Clippy. On the exact Git pairing, the new
[standalone comparison](screenshots/toggle-standalone/summary.json)
matches 40 Chromium states and 200 Windows UI Automation nodes across Nova
and Vega in both modes. Native mouse, Space and Enter tests pass in all four
profiles. This pairing is independent of App adoption.

## Button acceptance pairing

The Button candidate continues to pin renderer ccf6d7cf77906ae93c7f7729602f3914f6bef2cd.
ButtonContent and ButtonRender now use the existing renderer fallback for visible
authored captions. Explicit names continue to take precedence. A convenience
Button with only an icon still requires an accessible name. The native and
Chromium rendered-root scenarios include retained identity, pointer and key input,
form defaults, cancellation, disabled state and native accessible names.

The Button typography report separates measured layer geometry, authored colors
and text coverage transfer. Its stock, grayscale and raw matrix includes 192
labels and documents the remaining platform gray weight difference.
[Button measurements](screenshots/button-font-raster/summary.json)

## Sampled Inter and ButtonGroup pairing

The component candidate pins renderer `66fc74e26dad0fd5e560690654e0893073dab32c`.
The renderer gains opt-in size sampling for prepared optical families. Its exact
matching policy remains the default for existing asset providers. The bundled
Inter collection shares the original glyph tables and covers the whole optical
range. The official Cosmic Text and Taffy dependencies are retained.

This pairing addresses the default browser sizing gap in an authored group
caption, the inherited ink of resting Outline and Ghost Buttons, and the native
Label render root. See [optical sizing](cosmic-text-optical-sizing.md) and
[ButtonGroup acceptance](parity.md#native-buttongroup-and-connected-parts).
Renderer validation passed 2,329 Release tests in 41 suites with three existing
ignores and four documentation tests with one existing ignore, plus formatting
and strict Release Clippy.

## Implicit Label and native name pairing

The component pins renderer 0a5f2cceb98deff3890c69b3ea7f627d7edb1e71.
An implicit Label follows the first labelable native control in its current
authored subtree. Reordering, insertion and removal keep the current control
and focus relationship in sync. Separate portal roots stay outside implicit
discovery.

When the associated control is physically inside the Label, the renderer reads
the caption without folding that control's current value into its own Name.
Explicit label references keep their precedence and their ordinary text
traversal. The Windows matrix matches Chromium for eight names and four
separate nonempty editable values, and the two native interaction matrices
match 44 states across Nova and Vega in both modes. See the
[Windows UI Automation comparison](screenshots/label-windows-uia.json).
Label still has visual parity work. This pairing is independent of App adoption.

## Label inline layout pairing

The component pins renderer f7b4e85287857ccd89a6c7e89903060e24431bb2
on codex/dynamic-child-visibility. The renderer lets the owner hide runtime
children while retaining static children in the same layout row. It also lets
a semantic owner preserve a declared caption and omit its painted copy from
passive descendant-text inference.

Label applies those primitives to its convenience caption and native caller
content. The shared flex row supplies the correct percentage basis and obeys
live layout direction. Existing control and caption identities, pointer
behavior and names survive content updates. The actual four-theme comparison
records a maximum wrapped-input geometry difference under 0.007 logical px.
This pairing is independent of App adoption.

## Single-row Label pairing

The component pins renderer `046dee5dd5823f0abe43e8feb516e913f9908365`
on `codex/content-name-inline-text`, based on the accepted renderer
`f7b4e85287857ccd89a6c7e89903060e24431bb2`. A content-derived semantic
prefix and opted-in same-row passive text now share a naming scope.
An explicit name retains precedence. Renderer Release passed 2,331 tests
and four doctests alongside formatting and strict DX12 all-target Clippy.

The paired Label root is the flex row and mounts runtime and static content.
This restores intrinsic Input OTP editor width and the 8px caption gap.
Use `label.root.handle()` for runtime children and `label.root.surface_mut()`
for the surface. [Native comparison](screenshots/label-specialized-controls.json)

## Generated label content pairing

The component candidate pins renderer `1ebd5eb690270f781ed00526a7053547e6b2490f`
on `codex/generated-label-content`. Generated accessibility references retain
the authored names of contained controls. Native fallback excludes the named
control's subtree as before. The registry records this shared fix separately
from the AccessKit Windows read-only property gap.

Renderer validation passed 2,367 Release tests across 44 suites, three existing
ignores, four documentation tests, formatting and strict all-target DX12 Clippy.
See [Switch Windows accessibility](switch.md#windows-accessibility).
