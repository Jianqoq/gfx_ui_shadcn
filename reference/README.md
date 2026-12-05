# Official browser acceptance reference

This development-only harness uses the hash-verified official source snapshot and its exact
create-style-map / transform-style-map implementation to generate installed Nova/Vega components.
It is not part of the Rust library, a runtime dependency or an alternate component implementation.
Base UI 1.6.0, React 19.2.3 and Lucide 0.474.0 match the pinned official package manifest. The lock
file pins the local build tools. The Inter font is the same licensed font loaded by native scenes.

Run npm ci, then npm run capture. Capture generates installed TSX and reference CSS, starts and
stops its own local server, and uses an installed Chromium browser for visual/interaction acceptance.
For manual review, run npm run prepare-reference followed by npm run dev instead. Generated modules,
CSS and build outputs are ignored and excluded from the Cargo package.

Fixture layout, local import aliases, TypeScript loading, style selection and IconPlaceholder are
local adapters. Runtime source and style expansion remain official. In particular, do not simulate
cn-* recipes with unlayered CSS: it overrides utility classes that join ButtonGroup borders and
corners or implement consumer className. The real browser regression failed on the middle button's
four 10px corners before this root-cause correction; it now checks square inner corners, border
removal, group-specific small-button radii, nested gap, input flex and focus z-order. Existing visual
references were regenerated after the correction and require native fidelity review again.

Official build sources originate at the same pinned commit:
packages/shadcn/src/styles/create-style-map.ts and transform-style-map.ts. Their exact files are
stored under upstream/build and hash-verified by tools/audit.py. The only generated script adapters
remove a type-only module alias and resolve local ESM imports. Captures and metrics are acceptance
evidence, not implementation status.

Run npm run check-exports to verify the complete pinned public runtime surface. The TypeScript
syntax-tree check records direct exports, aliases, external re-exports and exported recipes, excludes
type-only/private declarations, and rejects unresolved star exports. Source hashes are verified before
checking or updating the inventory. This fixes the earlier regex inventory that omitted component
roots, Direction and Toaster while including private hooks. The completion audit also runs this check;
all 64 component entries and 387 public runtime exports remain in scope.

The official shared imports are required as well as component recipes. tw-animate-css is pinned
at 1.4.0. The immutable shadcn 4.23.0 tailwind.css snapshot under upstream/build comes from the
integrity-checked npm tarball recorded in the manifest; no CLI dependency is loaded or shipped.
Dialog's animation-name/duration and ToggleGroup's actual orientation/caps/borders are executable
regressions for omissions of these imports. Missing global variants previously produced incorrect
zero-width separator and horizontal-only visual conclusions; those conclusions are retired.


`node capture-directions.mjs` exercises the pinned DirectionProvider/useDirection in four
Nova/Vega Light/Dark windows, including nested defaults, an actual React portal, sibling scopes,
provider-only CSS independence and live RadioGroup/ToggleGroup keyboard behavior. Run the matching
native `directions` example for each SHADCN_STYLE/SHADCN_MODE combination, then
`python tools/compare_directions.py`. This scenario tests the actual context provider; it does
not infer direction behavior from an HTML `dir` attribute.


Tooltip source evidence uses node capture-tooltips.mjs for 16 layout scenes, four input
transactions, actual bordered-arrow world boxes and two-child fragment geometry. DirectionProvider
and CSS flow are separate fixture inputs. node anchored-arrow-cases.mjs invokes the pinned
Floating UI middleware for 10,368 arrow cases, independently of native implementation math. The
browser transactions currently specify future native Root/Trigger/Provider work; only native
TooltipContent has been implemented. See docs/tooltip.md for honest acceptance scope.


`node reference/capture-toggle-bidi.mjs` records the pinned Toggle's bidirectional label layout
in four Nova/Vega Light/Dark scenes. Run the native `toggle_bidi` example with the same
`SHADCN_VEGA` and `SHADCN_DARK` switches to compare live DX12 geometry and capture window images.
The native integration test also compares visual cluster order and left/right edges.

Run `node reference/capture-rendered-button-availability.mjs` for the 14 disabled-rendering
scenes and the `rendered_button_availability` native runner for the matching Tab, pointer,
programmatic focus, hover, activation and FieldSet assertions.

Run `node reference/capture-toggle-motion.mjs` to collect the pinned Toggle focus shadow
and standalone size reconfiguration frames. The Release unit tests compare the retained
native Motion tracks with those browser samples.

Run `node reference/capture-toggle-group-layout.mjs` to capture live ToggleGroup spacing and
size changes across Nova/Vega, light/dark and both orientations. Native geometry and reversal
are exercised by the `toggle_group_layout` integration test and its DX12 example.
