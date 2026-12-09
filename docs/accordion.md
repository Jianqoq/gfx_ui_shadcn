# Accordion native port

Source: pinned shadcn/ui Base commit `24a16429815cc4d691f38b49d0f4ffc11a9daef4`,
`upstream/base/accordion.tsx`, with installed Base UI `1.6.0`.

## Current Windows desktop acceptance

All 20 Release DX12 windows pass in Nova and Vega with light and dark surfaces.
The style, rich-body and direction scenes match 80 states and 1,048 part boxes
within 0.0234375 logical px. The base scene separately matches 24 Trigger boxes,
four open Panels, eight paragraph boxes and two paragraph/Input gaps. It verifies
the focus-ring band. The other scenes match 120 interior paint samples, 5,172
underline samples and 252 keyboard checks. The native checks also cover disabled
focus, veto, focus reentry, mount and retention of editable body state.
The locked Release suite passes 1,821 tests across 186 suites, with eight
existing ignores. Rust formatting, strict all-target Release Clippy and the
64-component, 387-export source audit pass.

The late-mount check now measures its inside editor against normal Inter font
extents. The old assertion compared that text box to the CSS line height of the
outer Input. In both styles, Chromium computes a 16 px font at window width 640
and 14 px at width 920. Native editors mounted after the window opens match an
independent Text using those sizes. The outer Input still matches the browser
control box. This updates the test to the current shared font policy.

Remaining differences include DirectWrite glyph raster and optical sizing, and
paragraph-base RTL shaping with official Cosmic Text, which can move the terminal
punctuation of Latin sentences. Native typed factories cover the tested composed
content and style overrides. Arbitrary HTML selectors and render tags, touch and
additional platforms retain separate verification needs.

[Current evidence](screenshots/accordion-windows/evidence.json) ·
[Native retained Input](screenshots/accordion-windows/native-accordions-vega-retained.png) ·
[Chromium retained Input](screenshots/accordion-windows/browser-accordions-vega-retained.png) ·
[Native rich focus](screenshots/accordion-windows/native-accordion-rich-nova-light-focus.png) ·
[Chromium rich focus](screenshots/accordion-windows/browser-accordion-rich-nova-light-focus.png)

## Current implementation

- Implemented: `Accordion` native root and `AccordionItem` retained decorated body, stable generated
  values, weak window-scoped contexts, default/controlled values and shared cancelable/error-returning
  Item -> Root proposals. Item accepts arbitrary typed or dynamic native content.
- Implemented: `AccordionTrigger` Header/Button composition, source Nova/Vega styling, Enter/Space,
  ordinary Tab order, focusable ARIA disability, pointer suppression, focus ring, hover underline,
  live Item/Root rebinding and swapped Lucide chevrons. `control_id()` addresses the actual button;
  StyleExt edits the source button and `header_mut()` addresses its generated h3 wrapper.
- Implemented: `AccordionContent` with real typed body factories, clipped native height keyframes,
  mount-scoped local state, retained/searchable overrides, labelled region and explicit search reveal.
- Implemented: connected Item indices, reactive view-state/snapshots, source orientation metadata
  and owner-scoped next-frame transition flags, independent of Panel height keyframes.
- Implemented: native Panel text-sm inheritance, with theme body defaults and explicit child controls
  retaining their own declarations.
- Implemented: native Paragraph descendants with actual non-last-sibling spacing and weak
  window-scoped prose contexts. See [native prose](prose.md).
- Implemented: native text-link descendant defaults, readable accessible names, Enter-only
  navigation and placeholder state, with actual browser/native interaction and pixel evidence.
- Implemented: automatic Panel descendant recipes and typed inline anchor-child composition,
  including passive custom Trigger captions. The rich-content checkpoint below records its scope.
- The manifest records all four parts as verified within the Windows desktop scope above.

## Source requirements

The checkpoint sections below retain the scope and totals from their original runs.

The Root is one undecorated full-width vertical flex node, with direct caller children and no
extra layout wrapper. It adds no focus target or group
role. Its value array is accepted verbatim, even if an application passes multiple values while
`multiple` is false. A single-mode request compares `value[0]` to the requested value; it does not
use contains() or normalize the input. Multiple mode appends on open and removes all equal values
on close, preserving order. Item onOpenChange must run before Root onValueChange, sharing the
cancelable details. Controlled mode only proposes values and never publishes them automatically.

The native transaction releases model/source borrows before application callbacks. Cancellation,
errors, configuration replacement and actual retirement reject old proposals. An explicit value
publication, including a same-value round trip, takes precedence over an older proposal. Actual
unmount retires source subscriptions and callbacks even if application code retains the widget.
Contexts cannot be rebound to a different window. Old callback resources are released outside
model borrows, so a destructor may read or replace the context without panicking or reviving
subscriptions from the older configuration.

Base UI 1.6.0 no longer implements Accordion roving focus. All headings use ordinary Tab order;
deprecated orientation/loopFocus do not change keyboard navigation. Disabled triggers remain
focusable with aria-disabled, but cannot activate. The shadcn trigger's pointer-events:none and
opacity apply to its disabled state; preserve focused keyboard semantics instead of reusing a
hard-disabled button policy. Trigger default Header is provided by the Base primitive. Chevron
up/down are swapped on expansion; do not replace that behavior with a rotation animation.

An omitted Item value uses a stable generated ID, not its CompositeList index. Reconfiguring or
reordering the native Item retains that fallback; explicit duplicate values share open state.
The native border resolves the actual last sibling before layout, including non-Item siblings.
Its topology cache reads live child IDs without allocating or walking Item bodies. Item itself
installs no focus or activation target and does not hard-disable its arbitrary descendants.

Item onOpenChange and Root onValueChange share one transaction. An Item cancellation/error,
retirement or Root configuration replacement prevents the older Root callback/commit. The Root
captures the value revision before either callback so an explicit application write from Item is
preserved. Input disability is checked before callbacks and again before commit; explicit
application requests remain independent of input disability. Actual Item removal releases its
callback resources and retires weak contexts. These enforce native ownership and proposal rules;
they are not layout workarounds.

Source Item index is separately exposed as connected native tree state. Panel is a
labelled region; aria-controls is emitted by the trigger only while open. Closed panels unmount by default after their exit transition, with
keepMounted and hiddenUntilFound overrides. Initially open panels suppress their first open
animation; search reveal skips author motion once. These lifecycle cases are implemented with
focused tests and native editable-body acceptance; they alone do not prove descendant styles.

Nova uses 10px vertical trigger/panel-bottom padding; Vega uses 16px. Both use 14px medium trigger
text, a transparent one-pixel trigger border, 16px muted chevrons, a focus-visible ring and
non-last Item bottom borders. Actual style metrics must come from the pinned CSS and browser
capture, not a guessed default.

The native port continues to use official Taffy without vendor patches or component-local layout
compensation. Accepted upstream sizing differences are recorded separately.

## Checks

`tests/accordion.rs` exercises the actual public root and state/context APIs. Private model tests
cover retirement, window identity, disabled input and copied-observer/reentrant ownership edges.
Run `cargo test --release --features dx12`, `cargo fmt --check` and strict release Clippy.


## Header / Trigger evidence and ownership

`reference/capture-accordions.mjs` executes the installed official component in both Nova and Vega.
The full source scene verifies Header h3, ordinary Tab/disabled focus, Root veto, role=region,
conditional controls, default body destruction/remount and the actual 200ms ease-out panel keyframe.
The optional-panel scene uses real official Root/Item/Trigger with no Content, exactly matching
`examples/accordion_triggers.rs`. These captures prove Header/Trigger behavior, not a native Panel.
`tools/compare_accordions.py` checks all twelve light/dark button boxes and their initial semantic
states. Native scenarios also assert real keyboard input, callback order, veto and focusable disabled
activation suppression. The screenshots include idle and focus states for both source styles.

The Trigger owns a complete pointer-subtree guard rather than hard-disabling its Rect: doing the
latter either removes Tab focus or leaves descendants hit-testable. Portal descendants retain their
separate window-level hit pass. Events and visual recipes live in separate modules; style/state
changes reuse the same elements and parsed glyphs. Weak Item sources, tokenized part leases and
retired-input guards prevent old configurations or removed parts from publishing into replacements.
A Trigger validates both its original window and live tree membership before replacing hooks. This
fixes numerically identical cross-window IDs and retained-but-unmounted widgets at their ownership
boundary. Both fixes have failed-first regressions.

Item changes only intrinsic DynChildren/DynSlot content hosts to ordinary block flow. It preserves
the authored display mode of typed composed controls. The earlier unconditional override changed
native buttons to block layout; the focused composed-Button regression proves this root fix.
All layout remains delegated to official Taffy; no engine patch or sizing compensation is involved.

The SDK revision now publishes ordered `controls` relationships and a distinct Region role through
native accessibility. Trigger controls are resolved only when open and when the referenced native
part is present in the current semantic domain. Native Panel creation, label relationships and animation are implemented; typed rich inline
recipes are covered by the rich-content checkpoint below. No missing part is a placeholder.

The Trigger also exposes Windows UI Automation ExpandCollapse. A platform request runs the
same Item activation transaction as the button, so Root constraints and cancellation apply
to assistive input. [Windows disclosure comparison](collapsible.md#windows-disclosure-actions)

The Trigger's `transition-all` applies to its foreground, focus border and ring as well as disabled
opacity. One retained palette track follows the source 150ms standard curve; disabled opacity is
composited afterward rather than being repeatedly retargeted into the color animation. A failed-first
regression checks that focus actually schedules native motion and that Instant policy cancels it.
Focus captures wait for both renderers' resting state, rather than comparing different clock phases.

The focus ring uses the renderer's existing zero-blur outer shadow with border-box knockout.
Its spread and color both transition, matching CSS box-shadow. An absolutely positioned border
child had referenced the padding box and lost one pixel on every edge. The failed-first raster
check in `compare_accordions.py` samples the actual outer bands in both Nova/Vega focus captures;
it allows two RGB channel levels for renderer/browser quantization. This fixes the paint-primitive
choice, without changing Taffy, introducing a sizing probe, or compensating for a layout defect.


## Content lifecycle and evidence

`AccordionContent::configure` installs a typed factory called on each real mount, not on every
frame or state change. Reconfiguring a live part replaces its sources and future mount factory;
reactive application values update a currently mounted body. Configuration does not replay the
application factory into live local state. A superseded queued factory cannot run caller setup. A committed reservation whose setup was
skipped must be physically retired before a newly reopened value can initialize a fresh body;
a focused lifecycle regression prevents a blank candidate from being mistaken for an open panel.
Default closed bodies are removed after their exit completes. `keep_mounted` retains local state;
`hidden_until_found` forces retention even when an explicit keep override is false. Hidden retained
bodies do not appear in semantics or ordinary interaction. The native `context().reveal()` hook is
for a host's find/search integration; it is not a claim that gfx_ui has browser find-in-page.
It uses the cancelable Item -> Root transaction, waits for controlled publication and skips only
the accepted next open animation. An already open Item is not toggled by search.

There is one reusable paused native timeline per Content. The pinned CSS is a 200ms ease-out
keyframe (`cubic-bezier(0,0,.58,1)`), independently of the shared 150ms control transition.
Browser interruption measurements confirm that a direction change restarts at the authored
0/full-height endpoint for a full duration; CSS transition reversal shortening would be incorrect.
Initially open bodies skip that first keyframe. Both prepare and post-layout commit enter through
one policy so a same-frame dynamic commit cannot bypass the initial/search suppression flags.
That ordering defect and an incorrectly retired region-label binding both have failed-first tests.

The expanded body is measured at its final width independently of the clipping host. A width or
content change updates natural dimensions without restarting the current native track. No body,
input state, glyph or application factory is rebuilt by animation/resize. Pending mutation and
animation completions are lease checked; actual retirement releases bindings, callbacks and
factory ownership, including retained widget handles. Pending body setup holds only a weak owner.

`tests/accordion_content.rs` covers real node destruction/remount, retained identity, default closed
laziness, root/part overrides, search cancellation/controlled publication, failed candidate rollback,
foreign windows, queued replacement, initial open, the native keyframe curve/reversal and responsive
wrapped-content height. `SHADCN_CAPTURE=1 SHADCN_CONTENT=1` on `accordion_triggers` executes actual
native keyboard, veto, disabled and editable-state destruction/retention in Nova and Vega.
The browser fixture composes the same official Input child. `compare_accordions.py` compares all
12 full-composition Triggers and four initially open Panels in addition to the optional-panel scene.

The example's body Text no longer supplies font/size/line-height/weight/foreground. The native
Panel provides text-sm (14px/20px) through the shared renderer inheritance interface, while
`Theme::provide_text_style` supplies global Inter and reactive foreground at each
light/dark surface root. This matches the source's body/Panel declaration layers; the Panel does
not force a foreground over an application's inherited color. Explicit Input/Text recipes retain
individual overrides, including the responsive Input's 16px narrow-window size.

The native Paragraph recipe now resolves non-last spacing from actual native ancestry/siblings;
the example no longer authors the margin. TextLink supplies underline/offset/hover and native hyperlink
behavior for text anchors; typed rich anchor-child composition is covered by the later checkpoint.
Complete four-part/polymorphic and font-fidelity acceptance remain open.

## Item order, render state and frame ownership

`AccordionItemContext::index()` exposes the source CompositeList position independently of stable
Item values. Reorder, removal and membership replacement follow actual native tree order, including
disabled/hidden Items; ordinary non-Item siblings do not count. Sorting is cached by document root,
structural generation and membership revision. Only paths to registered members are visited;
unchanged frames do not walk arbitrary Item bodies. Tokenized cleanup cannot remove a newer lease.

`view_state()` provides reactive index/open/hidden/disabled/orientation/transition flags, and
`snapshot()` pairs them with the full Root value array. Orientation remains metadata: Base UI 1.6
removed roving Accordion keyboard behavior. The native model does not invent horizontal layout or
arrow-key navigation for that deprecated option.

Opening publishes `Starting`, followed by `Idle` on the next actual frame. Closing defers `Ending`
to that frame; the current Panel's exit completion clears mounted/phase and then publishes hidden,
including retained bodies. As in the source primitive, opening an Item with no Panel leaves its
mounted flag set after closing because no Panel completes the exit. The status clock is the shared
owner-scoped native frame callback, not an invalid zero-duration animation or a small timer.
Reversal cancels the exact earlier reservation; removed owners cannot receive later callbacks.

Root/Item configuration releases old application callbacks only after the new sources and render
flags agree. Destructor-time reads previously mixed new values with old flags; focused failed-first
regressions cover both replacement paths. Root retirement notifies every subscriber explicitly:
relying on index changes missed Items removed before their first prepare (still at index -1).
Retained public state sources reset when that logical Root or the actual Item is retired. These
fix ownership/publication at their source rather than compensating in a particular Trigger/Panel.

`tests/accordion_state.rs` covers tree/dynamic order, stable values, rebinds, orientation/disability,
actual frame delivery, rapid reversal, destructor reads and Root removal before/after layout.
The Content tests verify that mounted flags survive the actual exit animation, then reset for both
retained and default bodies. The later rich-content checkpoint covers typed inline children;
status stays in_progress pending the remaining complete-part and font-fidelity gates.

## Inherited typography acceptance

The raw-child regression failed first with a 24px line box, proving the missing Panel declaration.
It now checks the 20px source line box without any child font recipe, an independently authored
18px/27px control, retained IDs and one factory mount through theme/style changes. A separate
public theme test covers preservation of outer metrics, explicit controls, late
DynSlot content, repeated provider configuration and stale-owner rejection.

The Native Accordion example relies on the shared inheritance interface for its body text and
retains the same browser fixture. Actual light/dark Nova/Vega scenes cover 920px and 640px client
widths. The renderer resolves defaults before shaping/layout, caches ancestor identity/topology,
releases source subscriptions and owned producers on removal/rebinding, and treats color-only
updates as paint changes. These are native text/style semantics, not a Taffy patch or per-example
font compensation. Paragraph spacing is separately accepted through actual native/browser boxes; text-link recipes are accepted separately, with typed rich composition covered by the later checkpoint.


## Native paragraph and window teardown acceptance

The full native example now uses `Paragraph` and `AccordionContentContext::prose()` for inherited
non-last-child spacing. The official browser fixture supplies matching paragraph IDs and actual
retained-body measurements. The comparison covers eight paragraph boxes and two paragraph/Input
gaps in addition to Trigger/Panel geometry. A synchronous source assertion confirms that a hidden
following element still participates in `:not(:last-child)`; native tests cover the same case.
All eight real native scenarios (Nova/Vega, 920/640px, with/without Content) pass interaction checks.

A failed-first regression retained Content beyond its native build context and found that its
application factory survived window destruction. An explicit on-unmount callback body does not
run when that context itself is dropped. Content now owns cleanup in a Drop lease and makes
retirement idempotent, invalidating weak contexts before releasing factories outside model borrows.
This fixes resource ownership at teardown, rather than adding an example-specific cleanup.


## Text-link descendant acceptance

`prose::TextLink` uses the current Panel's weak prose context and real native ancestry. Its default
accessible name is the displayed label; missing names were caught by a failed-first native semantic
regression. Navigable links publish separate URL metadata and respond to Enter, pointer and native
activation. Placeholders remain readable static text, preserve hover styles and skip Tab/actions.
Their native IDs survive destination changes; default Panel close/reopen instead creates fresh
body/local state. Foreign/retired/invalid configuration cannot release an existing valid route.

The actual source/native light/dark Nova/Vega scenes match 28 boxes within 0.014 logical px, all
16 sampled underline bars (including descender text), hover foregrounds and straight auto-focus
bands. A failed-first pixel assertion caught the too-thin focus cue; only its device-fitted paint
changed. See [native prose](prose.md) for the interface and remaining composition limitations.
The overall component remains in_progress until the full source surface is independently accepted.

## Native Trigger FieldSet ancestry — 2026-11-04

The default native Trigger now resolves FieldSet ancestry independently of its
focusable authored ARIA disability. It keeps source opacity tied to aria-disabled
and does not overwrite Root/Item flags. See [native pressable scopes](native-pressables-fieldset.md)
for the root cause, failed-first regression and official/native interaction matrix.

## Direction and native retirement

The pinned Base Root authors dir from useDirection by default. AccordionState.dir is a live
resolved HTML-direction override: None uses that context default; Some(Ltr/Rtl) replaces only
the layout declaration. It never changes Base DirectionProvider context, orientation or keyboard
navigation. Explicitly passing JavaScript undefined is not the same as omitting a DOM prop:
the independent browser scene omits the override property when testing the default behavior.

Root publishes the declaration without an extra layout node. Its own Taffy node, Trigger
Header/button/opacity/content wrappers, Panel and its inner wrapper consume the declaration.
Neutral DynChildren/DynSlot body hosts receive inherited flow before the application factory,
so caller-authored direction retains priority. Arbitrary typed body controls retain their own
layout ownership. Text uses logical start by default while preserving authored ancestor alignment;
Trigger's source text-left remains physical, with 14px/20px Medium defaults for custom children
as well as the built-in label. The Lucide icons retain physical margin-left:auto from the source.

Prepare hooks follow context ancestry changes without remounting bodies or reconstructing
wrappers. Direction binding belongs to the same generation-protected Root model as selection,
so a reentrant direction observer cannot reinstall older configuration sources.

Failed-first tests prove Root declaration, custom Trigger typography and Panel neutral-host
flow. Edge tests cover live context/override separation, source replacement, reparenting,
authored text alignment, explicit factory LTR/RTL priority and retained body identity.
A retained Root also releases application callbacks when the entire native window closes:
the former callback-body-only cleanup did not run on context destruction. A Drop lease now
handles both native removal and whole-context teardown; retirement is idempotent. These are
ownership/inheritance root-cause fixes, not layout-engine workarounds.

reference/capture-accordion-direction.mjs runs the pinned installed official components through
seven live states in Nova/Vega Light/Dark. It separately asserts all six navigation keys do
not move Accordion focus, ordinary Tab includes the disabled trigger, and Space cannot activate
that trigger. examples/accordion_direction.rs runs the matching real native window scene.
The existing optical-size and upstream bidi text-fidelity gates stay open; this scoped
direction/keyboard evidence does not claim full component or font-raster parity.

### Verified direction checkpoint

The frozen Git graph passes 1,355 Release tests across 129 suites (five original ignores),
including 730 library tests, ten public direction cases and the independent source-installed
consumer's actual compile/run. Documentation tests, formatting, strict all-target workspace
Release Clippy, 53 Python evidence tests, eight reference-integrity tests and the complete
64-component/387-export source check pass.

Four fresh OS windows cover Nova/Vega Light/Dark, each with seven live states. All 420 layout
boxes match within 0.018555px, and 252 keyboard checks agree with the installed official source.
The evidence binds 1,962 frozen inputs, the actual native executable and all 64 capture/JSON files:
[Accordion direction evidence](screenshots/accordion-direction-native.json).

The text-raster/optical-size gate remains open. This scene also makes a separate paragraph-base
bidi limitation visible: in RTL the browser places the final period of the Latin Panel sentence
at its visual left, while native keeps it at the right. TextAlignDirection controls logical
alignment, not paragraph-base shaping. The geometry/keyboard comparator deliberately does not
claim text-order equivalence, and no Unicode-control injection or dependency fork conceals it.
Root dir and wrapper flow are implemented. The following checkpoint covers typed rich-inline
composition; complete polymorphic acceptance remains pending, and Accordion remains in_progress.

## Automatic rich content and caption input

Panel constructs one automatic descendant prose scope. Typed body factories configure Paragraph,
TextLink and InlineText with no explicit context; native ancestry determines the applicable
paragraph margins, underline offset and hover foreground. Explicit contexts remain valid.
Source hover/focus changes retain the same prepared inline anchor nodes. Default close destroys
the local body and reopen mounts a fresh one; keepMounted preserves its editor and anchor IDs.

The actual Trigger button declares the native Button selection host. InlineText reads that policy
and suppresses its anonymous local text pointer/focus target under the passive button default.
Explicit user-select:Text restores the authored surface, while anchor interactions remain separate.
Previously a rich caption stole focus and prevented pointer activation of its button. The failed-first
regression checks actual hit routing and semantic focus capability; the native scene clicks the
original InlineText caption, rather than substituting a plain Text fixture.

Owner, Root, Panel and Item share one validated FnOnce native-retirement action. The action runs
on node removal and when the entire window drops its callback registry. Item retirement is
idempotent. A retained Item callback release test first failed on whole-window teardown.
These fix native ownership and source inheritance, without altering Taffy or adding new clocks.

reference/capture-accordion-rich.mjs composes the installed pinned official component with a
mixed-weight caption, wrapped anchors, placeholder, two paragraphs and an actual Input.
examples/accordion_rich.rs exercises the corresponding native window. The comparison checks
all six stages, four interaction outcomes per profile, source/node identity, paragraph geometry
and isolated straight underline paint in Nova/Vega Light/Dark. It does not assert complete font
raster, optical-size, bidi or arbitrary polymorphic equivalence. Accordion remains in_progress.

### Verified rich-content checkpoint

The frozen Git graph passes 1,361 Release tests across 129 suites (five existing ignores),
including 735 library tests and the source-installed consumer's actual compile/run.
Documentation, formatting and strict all-target workspace Release Clippy pass. The 53 Python
evidence tests, eight reference-integrity tests and pinned 64-component/387-export audit pass.

Four real OS windows match the pinned official Nova/Vega Light/Dark scenes through 24 states,
304 part boxes (maximum 0.02148438px), 16 navigation/caption/retention outcomes and 32 straight
underline bands with 5,172 isolated RGB samples. Hover/focus preserve anchor identity; default
reopen replaces it and keepMounted retains it. The independent source scene asserts the same
identity/retention behavior. This is measured source/native composition, not a synthetic paint mock.

[Rich-content evidence](screenshots/accordion-prose-native.json) binds 1,970 frozen inputs,
the final executable, actual run receipts and 56 capture/JSON files. The font optical-size,
RTL paragraph-base shaping and complete polymorphic gates remain open. Five of the 64 entries
remain fully verified; this checkpoint does not claim the full library is complete.

## Independent Content inner styles

The pinned source sends Content className to its inner div, while ordinary Panel props/style
remain on the outer clipping region. Native configure_with_inner exposes that actual inner Rect
and the typed child to one mount factory. AccordionContent StyleExt continues to address the
outer Panel. The ordinary configure factory delegates to the same lifecycle without an inner
customization, rather than keeping a second mount implementation.

~~~rust
panel.width(px(400.)); // Outer Panel size, independent of the inner recipe.
panel.configure_with_inner::<Text, _>(
    ctx, &theme, &item.context(), AccordionContentProps::default(),
    move |inner, text, _| {
        inner.pad_left(&padding).pad_top(px(6.)).pad_bottom(px(4.));
        text.text("Custom content".to_owned());
        Ok(())
    },
)?;
~~~

The source recipe is installed before the application factory. Explicit padding, paint and
other native declarations win; StateCell properties update live and survive theme changes.
Factories run once per real mount, not on hover, resize, theme or application-style changes.
Default reopen creates a new inner/child owner. keepMounted preserves both and their local
state; updates authored while closed apply when the retained body is shown again.

This closes a missing native customization seam, not a layout-engine workaround. It adds no
container or animation clock: measurement and the existing height track continue to use the
same source inner owner. Foreign/retired configuration is rejected by the same transaction,
and factory replacement/rollback keep their existing ownership rules. The redundant ContentView
configuration delegate is removed. Six semantic/edge tests and the independent source-installed
consumer exercise the public method, including actual inner geometry.

### Source fixture style ownership

The generated official Nova/Vega modules are selected once from the profile URL. Changing a
parent style class alone does not change their authored utility classes. The live comparison
therefore applies the official py-2.5/rounded-lg or py-4/rounded-md Trigger class override through
the same mounted source Trigger. Its native counterpart changes the Accordion recipe while
keeping Button/Input on their original profile. Their constructors are not replaced, and the
same source inner/editor identity assertions remain active. This fixture tests dynamic native
part styling, not React component-type replacement or global style-file hot swapping.

### Positioned Trigger paint order

The source Trigger explicitly authors position:relative, so its paint (including the focus
shadow) is above later ordinary flow siblings. The native peer is the generated Header, which
contains only that Trigger. It now declares the existing positioned paint layer on that peer,
not merely on the nested button. This preserves the source draw and reverse-hit order without
changing layout, semantics or keyboard order. It is unconditional source positioning, not a
focus-only foreground boost or a new renderer algorithm.

A failed-first overlap regression uses a later ordinary block with negative margin and real
pointer targeting; the earlier implementation incorrectly hit that covering block first.
The independent style scene also first failed where the authored Panel background covered
the focus ring bottom. Its original pixel assertion remains unchanged.

### Verified inner-style and input checkpoint

The final published Git dependency graph passes 1,368 component/CLI Release tests in 129 suites
(five original ignores), documentation, formatting and strict workspace all-target Release Clippy.
The separately source-installed project compiles and runs the new public inner-container factory,
including real geometry assertions. Six new inner-style semantic/edge tests and the positioned
Trigger overlap regression cover the missing customization seam and actual draw/input ordering.

Eight real native windows match 52 official Nova/Vega Light/Dark states, 628 part boxes (maximum
0.02343750px), 32 interaction outcomes, 120 inner-background RGB samples and 32 isolated underline
bands with 5,172 matching RGB samples. Two additional native windows verify that keyboard-modality
callbacks which redirect focus or disable the old owner cannot deliver Space to a different owner.
The shared root fix is renderer 2b151f2709f13e82cbd96423963fb8ba4f0fc9f9, independently validated
with 2,195 Release tests and four documentation tests.

[Inner-style evidence](screenshots/accordion-inner-native.json) binds all 1,978 frozen component
inputs, both final executables, 120 capture/JSON files and actual terminal validation receipts.
The 53 Python evidence tests and eight reference-integrity tests also pass. Complete polymorphic,
font optical-size and paragraph-base bidi acceptance remains open. Five of the 64 entries remain
formally verified; the full 64-component/387-export target and App HOLD are unchanged.
