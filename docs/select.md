# Select — native parts in progress

The pinned Base source exports ten Select parts. Native Root, Trigger, Value, Group, Label,
Item and Separator now exist. Content and its two scrolling arrows are not implemented yet.
The registry therefore has no installable Select module. This is a component checkpoint, not
complete Select parity or an App migration.

## Current contracts

`SelectState<T>` keeps actual typed single/multiple values, independent display/submission
formatting and caller-supplied equality. Controlled values/open state remain application-owned.
Cancelable proposals preserve explicit publications, including equal-value writes, and reject
results from retired or replaced configurations. Value callbacks run outside state/collection
borrows. A canceled/controlled single item proposal still requests close; multiple selection
retains the popup. Closed-trigger typeahead changes a single value without opening.

The root owns weak window-local registrations and a lazy content factory. Trigger focus can
request an inert mounted collection for closed typeahead. Membership follows actual native tree
order; a retired registration cannot erase its replacement. Window teardown releases factories,
callbacks and typed item values. Externally retained trigger readings are disabled and cleared.
Stable preparation reuses the collection/display readings until state, membership or structure
changes. It does not rebuild a list or reshape labels on every animation frame.

Arrow navigation includes disabled items, as the pinned Base list-navigation configuration
explicitly passes an empty disabled-indices array. Pointer activation and selection reject disabled
items; typeahead skips them. Its 750ms session, repeated-character cycling and double-letter
exceptions, empty-label handling and UTF-16 key-length guard follow the actual pinned hook. Ctrl/Alt/Meta shortcuts do not become typeahead; Space
continues an active session. Custom label formatting precedes mounted labels. An empty serialized
single value uses the placeholder, while an empty multiple collection is the empty multiple state.

The native trigger opens on primary mousedown, not release. gfx_ui now carries press-time modifiers
through MouseDown and bubbling. Keyboard/accessibility activation remains explicit. Group labels
reference their actual window-owned native group. Trigger semantics expose the current value and
distinguish disabled from read-only. Palette/size/disabled/invalid/selection readings remain reactive.

## Evidence and root causes

`src/select/state.rs`, `src/select/model/tests.rs`, `src/select/model/navigation.rs` and
`tests/select.rs` cover typed equality, ownership, cancellation, navigation, matching, retirement,
stable-frame reuse, semantic values, group labels and source spacing.

`reference/selects.tsx` uses the immutable generated official Select with Base UI 1.6.0.
`capture-selects.mjs` captures actual pointer/keyboard/controlled behavior and both visual styles.
`tests/fixtures/select-browser.json` is that browser evidence. The native acceptance program
`examples/selects.rs` currently covers closed Trigger/Value rendering only. Its 144 Case/Trigger/Value
boxes match the frozen browser within 0.02px across Nova/Vega and both color modes.

The first native trigger text was 3px too low (5px for the small size). gfx_ui's unqualified
`align_center()` helper incorrectly supplied official Taffy's `SAFE_CENTER`. Padding left less
cross-axis space than the line box, so safe alignment fell back to the start. Independent core
regressions reproduced the same result without Select. Unqualified helpers now preserve CSS's
default overflow policy. Official Taffy is unchanged; no per-size text translation was added.
Core commits: `0eabafe9` (press metadata), `268f1e8f` (alignment mapping).

Twelve actual global-theme radius/size/style readings are in
`tests/fixtures/select-radius-browser.json`; regenerate with
`reference/capture-select-radius.mjs`. Native radius uses the source's multiplicative md/sm
families and the Nova small-trigger cap. Error rings inherit the actual trigger corner before
adding their spread. A real Vega corner sample first failed with the former generic ring radius.
`tools/check_select_captures.py` compares all 144 boxes and representative actual ring/shadow
pixels, while leaving text raster and popup fidelity explicitly unverified.

Label/empty-value and stable-frame regressions first failed before their fixes. Root retirement's
retained trigger-state regression also first failed. These address the controller and style-mapping
causes rather than hiding differences in fixture coordinates.

Closed screenshots: [Nova native](screenshots/native-selects-nova.png),
[Nova browser](screenshots/browser-selects-nova.png),
[Vega native](screenshots/native-selects-vega.png),
[Vega browser](screenshots/browser-selects-vega.png).

## Required next work

- Complete the real Content surface, measured selected-text alignment, normal anchored positioning,
  clipping and scrollbar/arrows. Preserve the source's selected-item alignment fallback, scroll
  growth and resize-close policy rather than positioning an ordinary Popover under the trigger.
- Finish popup focus/Tab/outside/Escape boundaries, selected initial focus, persistent force-mounted
  closed collections, opening/closing completion, blur/session synchronization and retained transitions.
- Match mouse press-drag-release selection and its source delay guards; finish rich/custom item
  composition, form/Field integration and dynamic hidden/removed item policies.
- Complete multi-select/nullable/long-list semantics, popup accessibility relations, pixel/animation
  review and actual native/browser popup interactions before exposing Select through the installer.

The full 64-component port remains unverified until its existing completion gate passes.
