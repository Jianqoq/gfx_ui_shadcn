# Native Select — three native parts in progress

The pinned exports NativeSelect, NativeSelectOption and NativeSelectOptGroup have real Rust
implementations in src/native_select. They use gfx_ui primitives directly, with no Base UI Select
wrapper, legacy component dependency or browser runtime. They remain in_progress and unavailable
for direct source installation until the remaining fidelity gates below pass.

## State and actual selectedness

NativeSelectState::default() supplies ordinary native automatic selection. `single(value)` and
`multiple(values)` supply explicit initial defaults; `controlled(state)` keeps the requested value
application-owned. The independent NativeSelectValue contains a single optional String or a list
of Strings. Multiple is a separate live property so changing native display mode preserves HTML's
first-selected behavior rather than coercing values by accident.

`context().actual_selection()` and `snapshot()` expose actual value, selected index and selected
values. Selection belongs to stable native option IDs. Choosing the second of two equal values
therefore changes its index and emits input/change. The native value setter selects the first
match even in multiple mode; an unknown DOM setter clears selection. React's initial/control
property fallback is a separate algorithm and does not masquerade as the DOM setter.

Option text collapses only HTML's five ASCII whitespace characters. Explicit value attributes,
empty labels and normalized text fallback remain separate. Programmatic selectedness permits
disabled/hidden options. Successful form entries omit disabled controls and effectively disabled
options, including optgroups, while preserving duplicate values and tree order. A required
single-select placeholder is specifically the first direct option with empty value; an empty
option inside a group or later in the list is valid. Disabled controls retain intrinsic validity
but are barred from owning-Form validation. Form binding delegates reset to native default flags.

DefaultSelected and dirty selectedness are independent. Reset restores defaults, choosing the
last default in single mode or the first effectively enabled option when needed. Initial selected
properties use preconnection construction semantics, including dirtiness on equal values. Later
context-bound equal selected writes are no-ops, including before the first layout collection;
final selectedness after automatic fallback determines dirtiness. Unchanged default attributes
have no selectedness side effect. These distinct paths match the real browser, including
[Blink's owned-option binding rule](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/html/forms/html_option_element.cc). The root waits for the existing
native child transaction queue to drain before applying initial state; nested optgroup factories
otherwise made an outside fallback falsely become the initial selection. The integration first
failed for an empty-valued grouped option and now covers the final committed collection.

## Notifications, input and lifetime

Input/change are noncancelable notifications after the native selection commits. Callbacks run
outside registry/collection borrows, see actual option identity and may publish new requested
values. Controlled restoration occurs after notifications, including error paths; uncontrolled
values are published before handlers. Reconfiguration/retirement prevents an older transaction
from publishing to a replacement. Failed-first regressions cover handler failure and wrong
single-select modifier/cursor behavior. Single-select navigation uses actual restored selectedness;
multiple mode retains a separate cursor, range anchor and Ctrl toggle behavior.

Weak window-local leases retire on native removal or Rust drop. A foreign or retired context
cannot configure a part or mutate a later window. Group and option membership follows the actual
committed tree. Stable selection/palette updates reuse those nodes and their prepared labels.
Selection publication copies cheap flags and looks up weak nodes by ID rather than cloning every
option text or performing a quadratic scan. Membership/attribute reconciliation is separately cached.

Reconfiguring an option within the same context updates its native properties in place. Its native
node, selected identity, dirty/default flags and cleanup lease survive; an omitted default_selected
attribute removes the old attribute. Replacing the entry instead had let collection reconciliation
restore stale flags over new selected/default properties. Input sources are explicitly rebound and
a revision rejects activations copied before reconfiguration. Moving to a different context still
retires the old registration. Option and optgroup leases live in separate focused modules.

Availability may change between two input events, before the next collection/layout pass. Inputs,
native property edits and form snapshots refresh only the cached boolean availability flags when
sources have invalidated them; stable input paths do not scan the registry again. Committed group
identity is retained separately so an optgroup's current disabled source is honored immediately.
This fixes stale user commits, arrow navigation and Shift ranges that previously used the last
layout's flags. It does not rebuild option nodes, measure labels or reshape text on the input path.
Native text lookup considers hidden options in both modes; arrows, range selection and physical
activation exclude them. All paths reject currently disabled options and disabled groups. A
retired registration cannot authorize a copied activation or a successful form entry.

## Retained paint and intrinsic sizing

The same List composite owns option content in both modes. Multiple paints it inline; single
paints it through the portal pass. The first pixel regression caught painting only its Rect leaf,
which produced correct semantics with an empty visible list. The composite correction paints its
actual retained children without duplicating or remounting the tree. Option activation preserves
the select's native focus owner.

Retained hidden text measures option labels with the same font inheritance as the real control.
Native single-select width applies its integer text-extent rule; multiple keeps fractional width.
Grouped options account for the native option indent. A separate bold label node has the actual
anonymous optgroup label's 2px inline padding. Missing bold metrics and that shadow label box
caused the grouped multiple intrinsic-width regression. This is a native formatting correction,
not a Taffy patch or fixture-specific fixed width. The browser's anonymous label contract is in
[Chromium](https://chromium.googlesource.com/chromium/src/+/0aee4434a4dba42a42abaea9bfbc0cd196a63bc1/third_party/blink/renderer/core/html/forms/html_opt_group_element.cc).

Options and anonymous group labels use the font's normal line height, not the control's 20px
line height. The native 1.2em minimum is a font-relative box constraint; the group label adds its
1px anonymous bottom padding. Part preparation resolves inherited font declarations before
publishing these minima, then ordinary Text preparation supplies the shared default-font metrics.
The anonymous label has a separate retained Rect: an empty or HTML-whitespace-only label keeps
its box minimum/padding without creating a glyph line. Option text likewise contributes no line
when empty. Group display/intrinsic labels use the same HTML ASCII whitespace normalization as
the browser. Previously an empty Text forced a full font line, and raw group whitespace inflated
intrinsic width. These are formatting root-cause corrections, with failed-first browser cases.
There is no fixed 17px row or family-specific branch. This corrects row and group density while
retaining the same option nodes and prepared labels. Viewport and scroll behavior are measured
separately from those font metrics; neither alone establishes complete list paint.

The native system option palette is distinct from themed Base UI popup colors. The pinned source
keeps color-scheme normal even under dark Neutral tokens. Source CSS gives options Canvas and
CanvasText; platform listbox selection/disabled paint still needs complete fidelity review.

## Native viewport and scroll ownership

Multiple mode clips at the control padding box inside its 1px border, not at the text content box.
A separate retained content Rect owns recipe padding: Nova small uses 2px vertically; the other
pinned Nova/Vega sizes use 4px. The earlier content-height viewport omitted scrollable padding and
cropped the second row too early. Padding follows live style changes. This corrects the native box
model without per-case offsets or Taffy compensation.

One scroll state owns committed content/viewport extents and a position-only child transform.
Intrinsic unscrolled row coordinates refresh only when Taffy marks content dirty; scroll-only
frames reuse rows and prepared text. Post-layout reveal consumes the latest stable option ID only
after viewport dimensions settle. Wheel and semantic ScrollBy share the offset, consume only their
used delta, and reject user motion while disabled or logically closed, before a new layout. The
icon/padding area and popup viewport route
to that same state. `context().scroll_snapshot()` reads committed metrics without layout;
`set_scroll_top()` clamps finite requests without changing selection or emitting input/change.
Non-finite values fail before mutation; retired contexts reject reads and writes.

Keyboard cursor reveal remains independent of selectedness, including Ctrl navigation. Property
value/index setters request the actual selected option. Hidden typeahead targets have empty scroll
bounds and reveal the origin; removed/reparented targets have no row and are ignored. Scroll does
not feed back into row layout. Tests retain glyph allocation pointers, text redraw state, option
IDs and tree generation through scroll-only frames, and cover content shrink and coalesced reveals. A same-turn listbox selection clear preserves
the previous valid queued target; a later valid target supersedes it. Clearing selectedness is not
a scroll-task cancellation.

Home/End and Page Up/Down are distinct native operations. Pages count list items, including group
headings and hidden/disabled positions, while landing only on enabled visible options. The source
forwards no HTML size: listboxes use the native four-row default, retaining one row for context.
Unmodified vertical arrows at a boundary continue through the default 40px scroll step without
reselecting an option. Horizontal arrows do not change a vertical listbox's selection. The
[Chromium selection/reveal contract](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/html/forms/select_type.cc)
and [default line-scroll distance](https://chromium.googlesource.com/chromium/src/+/caa5e0d1c9d58de7bbcf686857034253d0a26ac8/third_party/blink/renderer/core/scroll/scrollable_area.cc)
are checked against the actual browser. Native default-scroll easing remains a motion-fidelity gate.

The scroll oracle waits for real CSS animations and native `scrollend`, with a quiescent-frame
window for no-scroll input. Integer scrollTop can stay unchanged through several easing frames on
a 1-2px motion: the former five-frame check captured a false resting position. This corrects
reference timing instead of adding runtime pixel adjustments.

## Evidence and remaining work

- `selection/tests.rs`: 34 real browser cases / 510 HTML API and form states, plus whitespace,
  duplicate identity and structural-placeholder edges.
- `model/tests.rs`: callback failure, controlled restoration/modifiers, window lifetime and retired
  option input sources/activation revisions.
- `model/availability_tests.rs`: four failed-first input regressions against 48 real browser
  actions / 96 states, before and after layout, with live disabled/hidden/group changes. These
  distinguish arrow navigation, single/multiple typeahead, Shift ranges and blocked pointer commits.
  Browser capture, source and host hashes guard the evidence.
- `tests/native_select_dynamic.rs`: five failed-first regressions against 17 real browser states:
  content/value/label reconfiguration, clean/dirty default attributes, construction versus live
  equal setters before first layout, controlled equal attributes and fallback selectedness. The
  browser capture script, official source and host hashes are checked before using the oracle.
- `tests/native_select_metrics.rs`: a failed-first real-part comparison of option and group-label
  heights across Inter, Arial and Segoe UI, five sizes including fractions, and two weights (30
  Windows browser cases), plus four empty/whitespace/intrinsic-label cases. The licensed Inter
  face and Windows reference faces are loaded explicitly;
  script/source/host hashes guard the fixture. Invalid sizes fail preparation without panicking,
  and the same widget recovers when its font size is corrected.
- `root/scroll_tests.rs`: failed-first actual retained-part comparisons against 11 real browser
  scenes / 344 states: selected identity, scroll extents/offsets and every visible row's logical
  position. Cases cover both recipe sizes/styles, empty/short lists, multiple groups, disabled and
  hidden options, oversized font rows, property setters and browser device scales 1/1.25/2. These
  browser scales do not claim native monitor-DPI coverage. Source/host/capture hashes guard the
  oracle. Glyph retention, invalid-input, shrinking-content and retired-owner checks are separate.
- `tests/native_select.rs`: all 34 actual native initial value/index/form projections and intrinsic
  widths, correct single/listbox roles without duplicate listboxes, owning-Form validation
  eligibility and retired contexts.
- `examples/native_selects.rs`: actual window hover, Tab, keyboard and physical pointer capture.
  Clicking an option retains select focus and reopening preserves its native node ID. The optional
  scroll capture checks six actual window states across element-targeted and icon-edge wheel input,
  comparing row positions with the browser oracle and retaining node identity, selection and events.
- `reference/capture-native-selects.mjs`: 136 untouched official-source appearance scenes and 34
  real HTML API + keyboard traces, with browser version and source hashes. CSS captures use the
  real document animation timeline and await transition completion: the JS virtual clock had left
  native CSS transitions at their first frame, falsely hiding Vega's final ring. The capture hash
  and timeline policy are checked to prevent stale reference evidence.
- `tools/check_native_select_captures.py`: actual value/index, ordered form entries, validation,
  input/change history, focus, nonempty option-content paint and Vega's initial shadow pixels.
  Wrapper deltas stay explicit.

The current browser multiple wrapper has a 2px inline-baseline gap that the native block wrapper
does not yet reproduce. Full popup placement and interaction,
per-option font intrinsic widths, font fallback/raster review, broader dynamic composition/reparenting,
native system-color changes, disabled group compositing, motion, accessibility and monitor-DPI/raster
parity remain required. No component verification or
full-library completion is claimed. No local Taffy modification or geometry compensation is used.

```shell
node reference/capture-native-selects.mjs
node reference/capture-native-select-dynamic.mjs
node reference/capture-native-select-availability.mjs
node reference/capture-native-select-metrics.mjs
node reference/capture-native-select-scroll.mjs
cargo test --release --locked --features dx12 --test native_select --test native_select_dynamic --test native_select_metrics
cargo build --release --locked --features dx12 --example native_selects
# SHADCN_CAPTURE=1, SHADCN_NATIVE_SELECT=<case>, SHADCN_STYLE=nova|vega,
# SHADCN_MODE=light|dark; SHADCN_NATIVE_KEYS=1 captures the keyboard sequence.
# SHADCN_NATIVE_POINTER=1 additionally checks open / choose / reopen / Escape on single-default.
# SHADCN_NATIVE_SCROLL=1 checks element/edge-area wheel routing on nova/light/multiple.
python tools/check_native_select_captures.py
# --geometry additionally rejects the recorded remaining wrapper baseline difference.
```

![Actual native and official browser focus captures](screenshots/native-select-comparison.png)
