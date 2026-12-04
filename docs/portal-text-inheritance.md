# Physical Portal inheritance

This checkpoint fixes text and layout/scene ancestry for the eight actual public Portal paths.
It does not complete the 64-component port. Formal component acceptance remains 5/64, and App
integration remains on HOLD.

## Root causes and fixes

A source Portal mounted at document.body inherits body CSS, not its logical Card's local
font size, weight, family, color, alignment, layout or transform. Native ownership/events remain
logical. Using the same ancestry for every concern leaked local text and suppressed floating
content when the logical Card used CSS display:none.

Renderer aedac842557a42dc9eb4245c6d5d10427917cc8e introduces explicit window/body text layers
and TextStyleInheritance::Window. Text, computed-style readings and SVG currentColor share the
same cached source list. Theme::provide_window_text_style installs the document foundation;
Theme::provide_text_style(ctx, local_owner) remains a local subtree declaration. App-authored
body metrics belong to BuildContext::provide_window_text_style. Popup recipes invent no offsets
or compensating font sizes.

Renderer 836ea1b8902fa287c9ae3d177aff0c1ced43aff5 fixes missing exact-weight static font selection
through official Fontdb family/style/stretch/nearest-weight selection before Cosmic shaping.
Requested declarations remain unchanged; physical glyphs use the chosen real static face.
Consolas/600 previously shaped Segoe UI and measured 148.5107421875px instead of the browser's
181.4375px. Native glyph-ID regressions and real windows now measure 181.435546875px. Variable
weights and unknown-family fallback remain intact. Rich spans, edited buffers, masks and standalone
measurement share the same semantics. There are no font-name exceptions or fabricated faces.
Renderer 7e36085dfc62fcf667b18b73818172efd4bd39e8 exposes Text::get_font_weight for the declaration
independently from the selected physical face weight.

Renderer 25e68ad682b4ef27c80a18bb68b476b1d8ceb8c6 adds opt-in viewport layout roots over the
existing official-Taffy adapter. The authoritative Taffy topology stays logical; a sparse physical
child projection excludes independent surfaces from their parent's flow/hidden walk. Roots use
the same viewport/measurement closure and cached official algorithms. Topology/placement changes
invalidate projection; stable frames reuse it and their measurements. Registration retires with
native nodes/candidates. No wrapper nodes, separate parent graph or Taffy fork are introduced.

Renderer fda7a5442f2fbfb08e791babd208826bca011a2b adds the corresponding native scene domain:
ancestor origin, affine/collapse, clips and Motion projection stop at the root, before its own
presentation. A native-root traversal marker preserves own Motion through aliases. Native
primitives, generated composites and dynamic hosts agree. The initial regression placed a
requested (11, 7) surface at (46, 52); the fix also escapes rotated and singular ancestors.
Manual scene adapters use SceneCtx::layout_child_ctx. Generic render-only Portals remain attached
by default.

SharedBoundary now opts all eight source surface paths into both native boundaries. Dialog's
old inverse-owner placement state and retry callback are removed. Anchored/Select/Navigation
placement reads the surface's actual physical origin. Native visible(false), popup open/closed,
logical events and lifetime remain intact; own CSS hiding still hides its surface. Native
accessibility grouping remains the native ownership model: arbitrary physical-DOM accessibility
ancestry is not claimed.

## Verification

- Latest SDK: 2,213 Release library/integration tests across 40 suites, three existing ignores;
  20 macro tests; four documentation tests, one existing ignore. Format and strict all-target
  workspace Release Clippy pass.
- Complete component workspace: 1,399 Release tests in 134 suites, five existing ignores,
  including 22 CLI tests and a source-installed consumer that compiles and runs. Format,
  strict workspace/all-target Release Clippy and component documentation checks pass.
- All eight public constructor paths establish a real physical surface while retaining logical
  parents. The original Card CSS-hidden-owner integration regression now passes.
- Public Dialog regression covers parent translation/rotation/scale(0), CSS hiding, native
  visibility, hit testing and viewport resize. SDK cases additionally cover nested roots,
  aliases/own Motion, dynamic mount/removal, candidates, reparenting and 50 stable frames with
  no remeasurement.
- Independent pinned-source browser fixture: four Nova/Vega light/dark profiles, six phases.
  Actual DX12 automation: four windows, all 24 states, including CSS-hidden logical Cards.
  Computed text family, requested weight, size, leading, color and alignment agree in every state.
  Footer/text geometry matches the unchanged 0.02px threshold except the optical-sizing case below.
- Driver controls are outside this comparison scope; their screenshots do not assert whole-scene
  pixel identity. Older screenshots/reports retain their original names and bytes.

## Optical sizing

The earlier checkpoint differed in body and hidden phases. At Inter 18px/500,
Chromium measured 123.328125px and native measured 125.4287109375px. The optical-none
browser control measured 125.4375px, tracing the width difference to the optical axis
that the pinned Cosmic Text uses at its default coordinate.

With the [prepared Inter face](cosmic-text-optical-sizing.md), the same 18px text
measures 123.3369140625px. The verified physical face uses the 18px derivative name;
the remaining logical family is Inter. All 24 live states pass the original 0.02px
threshold against the unchanged browser oracle. The maximum box difference is
0.008789px, including when the logical owner is hidden. Default 14px and the
local Consolas override continue to pass.

## Reproduction and evidence

Build the real DX12 example in Release, then run:

    python tools/verify_portal_text.py --exe <absolute path to portal_text_inheritance.exe>
    python -m unittest discover -s tools -p test_portal_text.py -v

The verifier includes hidden states in strict comparison, checks binary/oracle hashes before and
after capture, and fails on any geometry outside the original threshold. Its seven
regressions cover missing hidden captures, hidden floating text, logical font leakage, hidden
geometry drift, and an incorrect prepared font face. It writes new native-portal-text-roots captures and portal-text-roots-comparison.json
under artifacts, preserving older evidence. A scoped frozen snapshot and input hashes live in
docs/screenshots/portal-text-roots-evidence.json; this is diagnostic evidence, not component acceptance.

Native binary SHA256: cc0e7ae587217ab98c8cdab8b2880a66f28ab3b2425819bcc2f9852dace5fac4.
Unchanged browser oracle SHA256: d7a9dd4821b07b666730078ce77074719692e7d40e6f32749690d9ef9b6baa69.
App source and dependency locks remain untouched; no new accepted App pair is published.
