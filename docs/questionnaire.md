# Questionnaire

The pinned shadcn registry exposes fifteen styled parts. All fifteen have native counterparts in
`gfx_ui_shadcn::questionnaire`. Install their source with `cargo gfx-ui-shadcn add questionnaire`.
The [runnable example](../examples/questionnaire.rs) builds a three-step order questionnaire and
submits the actual native form data.

## State and ownership

- Without explicit definitions, native tree order drives progress and shortcut assignment. With
  definitions, their order drives navigation and letter or number shortcuts. Successful entries
  follow the native tree and retain repeated names for multiple answers.
- A controlled step or answer stays owned by its application state. Navigation proposes a step
  through `on_item_change`. A controlled input proposes changes before the native editor commits.
  Inactive steps retain drafts. Selecting a different answer in a single-choice step excludes
  the old draft from the submitted entries.
- An optional step must be answered or explicitly skipped. Submit validates the mounted enabled
  steps in logical order, returning to the first failing step. Reset restores the latest defaults
  and clears validation and skip state.
- The active item, choice, input, and actions share one keyboard policy. Native keyboard handlers
  dispatch to the focused owner, so Questionnaire attaches its policy to those owners. The
  retained editor passes its native repeat and composition state through its key interception
  seam. Radio navigation can select. Checkbox arrows only move focus.
- Hidden steps and actions withdraw from layout and native interaction while retaining their
  state. The incoming focus target is requested after layout. If a focused editor's viewport
  collapses during that transfer, caret geometry waits for a measurable viewport. Updating its
  scroll against zero width had repeatedly invalidated the frame before native blur could run.
  The native acceptance scene resets while the editor is still focused to exercise this path.
- The 640 px touch-target breakpoint uses the current logical viewport during layout, including
  the first frame. Answer styling resolves against Nova or Vega and live theme tokens, with
  color retargeting through Motion. The control width and height stay independent of hover.

The Input part's selection background and glyph foreground follow the current theme's Primary
and Primary foreground tokens, matching its explicit source selection classes. Reconfiguration
retires the old theme observer. Generic Input/Textarea keep their ordinary selection defaults.
The regression covers theme updates/rebinding; the shared Badge selection-ink scene separately
checks actual glyph replacement. Highlight decoration/font-range geometry remains a separate gate.

The Progress part publishes the current numeric step and its readable label together. The source's
generated “Question n of m” label remains available to assistive technology when an application
formats the visible text. The readable label and numeric range clear when the last step retires.
Previously the native progress bar exposed the number without the source's readable value. The
regression checks controlled navigation and clearing on the same semantic node.

QuestionnaireTitle and QuestionnaireDescription default to the source's
`text-wrap: pretty` rule. Both parts previously used ordinary wrapping, which
could leave the last word alone on a narrow line. The shared native text layout
now chooses the breaks; the caller can still override wrapping. The regression
checks the rendered rows and heights in Nova and Vega, toggles the override,
and resizes the same parts without changing their text or identity.

## Windows desktop acceptance

Run the example with `SHADCN_CAPTURE=1` and choose `nova-light-720`, `vega-dark-520`, or any
other combination of the two styles, modes, and widths via `SHADCN_QUESTIONNAIRE`.
`node reference/capture-questionnaire.mjs` records the same journey with the lock-pinned
`@shadcn/react` source and the generated official registry wrappers.
`python tools/compare_questionnaire.py` checks geometry, focus, readable and numeric progress,
and ordered form values. The eight current DX12 windows match all 56 states and 576 rectangles.
The maximum difference, including intrinsic title widths, is 0.015625 logical px. The same journey
checks validation focus, shortcuts, restoring answers, skipped values, keyboard submission,
and reset while the input remains focused.

[Current wrap and Windows workflow evidence](screenshots/questionnaire-wrap.json) ·
[Earlier workflow captures](screenshots/questionnaire-windows/evidence.json) ·
[Nova native](screenshots/questionnaire-windows/native-nova-light-720-invalid.png) ·
[Nova Chromium](screenshots/questionnaire-windows/browser-nova-light-720-invalid.png) ·
[Vega native](screenshots/questionnaire-windows/native-vega-dark-520-multiple.png) ·
[Vega Chromium](screenshots/questionnaire-windows/browser-vega-dark-520-multiple.png)

### Remaining platform and composition differences

The Input part supports a native single-line editor with an optional constraint callback.
HTML input subtypes, arbitrary focused descendants outside the owned parts, screen-reader live
announcements, RTL, touch, other operating systems and per-frame motion retain separate
verification needs.
