# Native Tabs

All five pinned shadcn exports now have native implementations: Tabs, TabsList, TabsTrigger,
TabsContent and the tabs_list_variants recipe. Root/List/Content are aliases over actual dynamic
native containers. Triggers have one semantic/input root and caller-authored typed content.
There is no browser runtime or legacy component dependency.

## Selection, focus and lifetime

TabsState::default() preserves the source's numeric-zero implicit default. TabsState::automatic()
selects the first enabled arbitrary typed value; new(None) preserves an explicitly empty selection.
Controlled values remain application-owned even when absent or disabled. Uncontrolled consistency
changes commit before Initial/Disabled/Missing notifications and cannot be canceled. User changes
run a cancelable transaction; callback errors prevent commit and reentrant publications win.

The default List uses manual activation: arrows move focus, while Space/Enter select. Optional
activate-on-focus, loop suppression, Home/End, vertical arrows and DirectionProvider keyboard
context are supported. Disabled tabs remain keyboard-focusable, matching Base UI 1.6.0, but cannot
activate. Focus and selection are separate. The remembered roving position is a numeric list index,
not the selected value or an element ID. Failed-first browser-derived regressions showed that
resetting focus on blur and retaining a removed ID both break leave/return and removal behavior.

TabsContent lazily creates the active body's real native subtree. keep_mounted retains hidden
bodies and local identity; otherwise inactive bodies unmount. A factory that changes selection
cannot expose its obsolete candidate. Pending setup holds a weak factory reference. Logical Root
retirement releases application captures even when a caller retains the old widget box. Regression
tests cover active and queued factories, reconfiguration, removed owners and foreign windows with
colliding element IDs. These fix ownership and lifetime causes, rather than hiding stale content.

List replacement preserves descendant output identities within the same Root and retires old
input subscriptions. Binding another Root retires the old context and exposes a new live context.
No operation may replace a part's state through another window. Stable preparation reuses a
structure/membership cache instead of traversing the full native tree on every paint.

Core's published d1ee9ea7 revision adds TabPanel to the semantic model and AccessKit mapping. Tabs
publish TabList/Tab/TabPanel roles, selected/disabled states and both controls/labelled_by relations.
Only exposed panels are focus targets. The unstyled Root inherits its caller's font and color;
a failed-first test caught the incorrect theme reset in the original implementation.

## Styling and root-cause fixes

Nova/Vega use the official separate dimensions, Default/Line recipes, inherited radius tokens,
light/dark colors, disabled group opacity, external focus ring and the selected shadow-sm layers.
Paint transitions reuse the shared retargetable 150ms engine without rebuilding tab content.
Explicit initial selection is seeded before paint bindings, avoiding a spurious initial activation
animation. Two native shadow layers preserve the exact source shadow geometry.

The real cross-renderer comparison detected omitted List padding: the native fit-content width
was six pixels short and its first trigger started at the outer edge. Padding is now bound once
from the official recipe to the actual List root, reserving three pixels at both ends in either
orientation. The regression checks both styles, both variants and both orientations. No trigger
offset, fixture compensation or Taffy modification is used.

## Evidence and reproduction

- tests/tabs.rs covers roles/relations, ownership, fallback ordering, factory transitions, retained
  bodies, inherited text color, window isolation and layout padding.
- src/tabs/model/tests.rs consumes the actual pinned browser transactions and focus oracle. Every
  state reading checks relative selection, event reason/direction and roving stops. Additional
  regressions cover retirement during callbacks, all-disabled initialization and initial paint.
- reference/tabs.tsx uses the real immutable source-generated components and pinned Base UI.
  capture-tabs.mjs records eight Nova/Vega x light/dark x horizontal/vertical layouts, sixteen
  complete LTR/RTL transactions (144 readings), 24 sequential Tab transitions and six focus-memory
  sequences. Native acceptance separately drives actual operating-system windows, not a model.
- tools/compare_tabs.py compares every exposed part box and all transaction fields, including the
  initial keyboard entry. Four additional native Tab/Shift+Tab sequences compare leave/return,
  disabled focus memory, explicit active focus and all-disabled lists. The two synthetic browser
  remove/disable focus cases also have model and public native lifetime regressions; they are not
  claimed as native pointer acceptance for synthetic DOM clicks.

Run cargo test --release --features dx12, cargo fmt --check and strict all-target release Clippy.
Generate browser evidence with node reference/generate.mjs and node reference/capture-tabs.mjs.
Run the tabs example with SHADCN_CAPTURE=1, SHADCN_STYLE=nova/vega, SHADCN_MODE=light/dark and
SHADCN_ORIENTATION=horizontal/vertical. SHADCN_TRANSACTIONS=1 selects the SHADCN_KIND and
SHADCN_RTL transaction matrix. SHADCN_FOCUS_CASE selects the four native focus-memory cases.
Compare with python tools/compare_tabs.py. Current source/native baseline images and metrics are
retained under docs/screenshots.

This checkpoint passed 341 release checks, formatting and strict all-target release Clippy.
All 144 exposed boxes across eight real native/browser scenes matched within 0.028320px.
All sixteen complete transactions and four additional actual keyboard focus-memory sequences
matched. Original-size light/horizontal and dark/vertical native/browser images were visually
reviewed, including selected shadows and line indicators.

![Native Nova Tabs](screenshots/native-tabs-nova-light-horizontal.png)

![Official browser Nova Tabs](screenshots/browser-tabs-nova-light-horizontal.png)

## Windows desktop acceptance

The current DX12 build passed 28 native windows. Eight layout windows compare
both orientations and both Nova and Vega recipes in light and dark mode.
All 144 exposed part rectangles match within 0.028320 logical px and all
32 sampled selected surfaces and line indicators match Chromium exactly.

The native input matrix matches 24 Tab transitions, 144 readings across
16 complete keyboard transactions and four real Tab/Shift+Tab focus-memory
sequences. The current Chromium capture reproduced the pinned transactions and
focus oracles. Native tests separately cover owner lifetime and the two
synthetic browser focus cases for removed and disabled tabs.

[Current evidence](screenshots/tabs-windows/evidence.json) ·
[Native vertical tabs](screenshots/tabs-windows/native-tabs-vega-dark-vertical.png) ·
[Chromium vertical tabs](screenshots/tabs-windows/browser-tabs-vega-dark-vertical.png)

## Further fidelity coverage

Arbitrary render and attribute overrides, SVG selector composition, multiple
Lists per Root, authored exit transitions and additional nesting, form, touch
and DPI cases retain separate verification needs. Custom List heights still
need a general percentage-minus-length layout path. Comparable-value fallback
for activation direction, exact outline raster and fully inherited CSS RTL
layout also remain open.
