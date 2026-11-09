# Card selectors and physical Portal ancestry

## Root cause

The native tree retains logical component ownership across a Portal. Card's spacing,
small-title ancestor selectors and descendant-slot selectors incorrectly treated that
tree as the physical source tree. A Footer mounted into the default document-body
Portal inherited 16px from the logical Nova Card; the official standalone Footer has
no inherited card-spacing declaration and therefore has zero horizontal padding.
Portal Action/Description/Footer slots also incorrectly changed the original Header
grid and Card bottom padding. An outer small Card selected titles in the separate
Portal subtree.

The same distinction applies to the named CardHeader CSS container and authored
CSS inline direction. Base DirectionProvider is a React-style context and deliberately
continues across a Portal.

## Invariants

- Actual default Dialog, anchored Popover/HoverCard, Select, Tooltip, Combobox, menu
  (including ContextMenu/Menubar reuse) and NavigationMenu surfaces install
  one shared physical boundary. The logical placeholder contributes no source child;
  its surface starts a separate physical ancestor chain.
- Source ancestor traversal includes a real surface root and stops there. Parent queries
  and direct first/last element queries use the same projection. A Portal placeholder
  cannot block a leading Card image.
- Logical render-null presence still suppresses its entire owned subtree, including
  Portals. Native FieldSet disability is reset at the physical surface, as before;
  an inner FieldSet can establish a new scope.
- Generic SDK render-only portals do not acquire this behavior. NativeSelect's OS-style
  option popup is not a reparented HTML Portal and keeps its existing native ancestry.
- Logical typed readings retain the original context protocol. CSS readings opt into
  source ancestry; CardHeader queries exclude their own owner.
- Projection leases validate window ownership before mutation, retire on owner removal
  and handle drop, and invalidate cached facts without changing layout topology.
  Stable frames reuse structural/context results. Palette and placement changes do not
  rebuild Card children or introduce per-frame ancestor allocations.

This replaces the FieldSet-only Portal adapter with a shared source/native boundary.
It does not fork Taffy, patch component positions or change SDK logical event ownership.

## Reproduction and evidence

The browser fixture uses the pinned installed seven Card parts unchanged and React's
real createPortal into document.body. Four Nova/Vega and light/dark profiles exercise
default, small and explicit 32px spacing states. The native integration test and actual
window share the same retained fixture; the window's controls drive real activation.

The comparison checks actual prepared Footer spacing and Title font sizes, all 13
part boxes per state, retained node identities, and solid Card surface/border samples.
Fixture control-button styling is outside this comparison.

The eight public constructor cases also place a real Input under a disabled logical
FieldSet: the actual input must remain enabled while inherited CSS direction is absent.
Combobox, DropdownMenu and NavigationMenu first fail with (Some(Rtl), disabled), while
the five already-connected cases pass. They now share the same boundary instead of
keeping separate adapters. Ordinary logical RTL context and physical CSS direction are tested separately. Published named-container widths,
nested boundaries, reparenting, source presence, lease retirement and foreign-window
rejection have focused semantic tests. The container test publishes a width explicitly
so a missing layout callback cannot make an empty query pass accidentally.

~~~powershell
node reference/capture-card-portal.mjs
cargo test --locked --release --workspace --features dx12
cargo build --locked --release --features dx12 --example card_portal
python tools/capture_card_portal.py --exe <absolute-path-to-card_portal.exe>
python tools/compare_card_portal.py
cargo fmt --all --check
cargo clippy --locked --release --workspace --features dx12 --all-targets -- -D warnings
~~~

## Remaining boundaries

This is a physical-selector and CSS-scope root-cause fix. It does not establish complete
CSS inheritance across Portals: generic SDK text styles, body/root declarations,
custom target containers and other component families' structural selectors still
need independent review. The separate default variable-font optical-sizing boundary
remains open. No browser optical sizing was disabled for this fixture. Card remains
in progress; passing this matrix does not retire the legacy library or complete the
64-component port.


## Final verification

The final frozen graph passes 1,394 workspace library/integration Release tests in
132 suites, with five original ignores. Documentation tests, formatting and strict
workspace/all-target Release Clippy pass. The real source-installed consumer compiles
and runs. Fifty-eight evidence-tool tests and eight reference-integrity tests pass.

Four actual Card windows match all 12 official states and 156 part boxes within
0.0029296875 logical px. All 60 solid surface/border samples match exactly. The 16
existing actual Portal/FieldSet windows also pass 160 property states, 64 trusted
pointer/keyboard actions and 2,240 control readings. The final executable hashes,
2,015 committed-input hashes, 195 generated-reference hashes and 63 archived captures
are recorded in [the frozen validation proof](screenshots/card-portal-native.json).

[Card comparison](screenshots/card-portal-comparison.json) ·
[FieldSet interaction comparison](screenshots/card-portal-fieldset-comparison.json) ·
[Actual Nova/light](screenshots/native-card-portal-nova-light-small.png) ·
[Official Nova/light](screenshots/browser-card-portal-nova-light-small.png).

Archived FieldSet reports keep their measured payloads unchanged; only the frame
path is relocated to the byte-identical archived PNG. JSON archives use UTF-8 without
a BOM and LF line endings, so Git normalization cannot invalidate their byte hashes.
Existing checkpoint images/reports retain their original filenames and bytes.
