# Slider public Root accessibility

The pinned shadcn wrapper exports Root props, not private Thumb callbacks. Root's
aria-label names its group only. Root aria-describedby also remains on the group.
Root aria-labelledby is the shared context read by each private Thumb's nested
range input. These channels must not be collapsed into one name.

## Root cause and native contract

The previous binding copied SliderProps.accessible_name into each physical thumb
and never named Root. The failed-first regression observed a nameless Group with
named inputs. This change fixes the component binding, not font rendering,
geometry, numeric state, Taffy or a screen-reader workaround.

SliderProps now accepts the independent labelled_by and described_by fields as
Option<SemanticTargets>. Native ElementId references replace HTML string IDREFs.
They support static arrays and live State<Vec<ElementId>> through the SDK's public
semantic relationship source. Root receives both relationships; existing and
subsequently born physical inputs receive labelled_by only.

```rust
SliderProps {
    accessible_name: "Trade risk",
    labelled_by: Some([label.id()].into()),
    described_by: Some([explanation.id()].into()),
}
```

Reconfiguration replaces prior relationships, including explicit clearing with
None, without remounting numeric inputs. Invalid numeric configuration is rejected
before semantic metadata is written. Live target text and ordered target changes
do not emit value callbacks. Input name, value text, numeric value and successful
form entries remain separate from Root's accessible name.

This API owns cloned relationship sources, so SliderProps is Clone rather than
Copy. Existing crate call sites use defaulted additional properties. The custom
ColorPicker names its channel groups and supplies each group as the actual range
label through labelled_by. Its existing four-range regression now checks that
explicit relationship. This fixes the consumer of the former incorrect propagation
without silently injecting names into the official Slider's private inputs.

## Independent evidence

reference/slider-accessibility.tsx renders the untouched installed official wrapper.
The capture executes Nova/Vega in light and dark: 32 source windows and 256 states.
It records actual attributes, the browser accessibility tree for Root and every
input, target text, form entries, callbacks, focus, and DOM geometry.

The matching native windows use real retained widgets and native focus. Native
output is projected from AutomationSnapshot; no source result fills its fields.
Across 256 states, explicit Root names, ordered unique relationships, Root-only
descriptions, live text, scalar/range/empty/triple values, disabled controls, form
entries, callback absence, focus and retained input identity match their recorded
source projection. Maximum measured geometry delta is 0.012512px.

tests/slider_accessibility.rs includes the failed-first name regression, the full
256-state semantic projection, source/hash completeness, and relation-source
replacement/clearing plus failed-configuration atomicity. The semantic projection
does not seed focus; actual-window acceptance supplies that separate evidence.
The checker has focused negative tests for missing/reordered phases, leaked thumb
names, changed relationship order/scope, remounted input IDs, altered value/focus,
and nonfinite or excessive geometry.

## Explicit limits

The SDK publishes ordered unique target relationships. Repeating the same HTML
IDREF can make Chromium repeat a target's text in its computed accessible name.
The recorded ordered-labels source scene preserves that fact in browser_ax; the
native comparison checks structural unique relationships, not equivalence of
platform-computed speech. Windows UIA/AccessKit computed name precedence, duplicate
IDREF speech and actual assistive-technology output remain open acceptance gates.

Automatic Field/Label association, full Field interaction, complete Slider raster,
Motion and high-DPI fidelity also remain open. No private Thumb getAriaLabel or
getAriaValueText callback is invented as a public shadcn wrapper prop. Slider stays
in_progress and the complete 64-component port remains unfinished.

The App's initial-hidden zero-value Slider regression is isolated separately on
its accepted dependency graph. Its documented upstream measurement defect is not
silently changed by this Root metadata checkpoint.


## Actual Windows UIA follow-up

An own-process Windows UIA probe confirmed a remaining name failure:
label-and-reference reports Root name Group fallback rather than Allocation.
The two numeric inputs correctly report Allocation. The public renderer bridge
publishes a direct label alongside labelled_by, and AccessKit gives the direct
label precedence. A separate native-node regression found that described_by
did not materialize the description property.

Property-mapping correction: this older managed probe recorded empty HelpText.
The pinned adapter maps HelpText to placeholder, and description to FullDescription.
Its empty HelpText observation alone therefore was not proof of missing description;
the corresponding old validation classification was inaccurate. The immutable raw
receipt remains useful for the actual name failure. The platform follow-up queries
FullDescription through public UIA COM and verifies that separate property.
This checkpoint claims structural metadata agreement only and remains HOLD.


## Release checkpoint

The component branch passes 1,429 Release tests / 140 suites / five original
ignores, documentation, fmt and strict workspace/all-target Clippy. The final
executable repeats 32 real windows / 256 states within 0.012512px. The immutable
bundle binds 729 producer inputs, 512 PNGs and 17 receipts. The bound Windows UIA
receipt preserves the actual name failure and empty placeholder-help observation.
Its older description-failure classification used the wrong property, as corrected
above. Structural metadata agreement does not close native accessibility acceptance.
App integration stays HOLD.


The common native property defects are corrected in the separately pinned
[platform follow-up](slider-platform.md); this earlier immutable bundle remains the failing baseline.
