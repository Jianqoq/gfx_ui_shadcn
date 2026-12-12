# Hover Card

All three immutable shadcn Base exports now have real native parts: HoverCard,
HoverCardTrigger and HoverCardContent. The pinned Base UI 1.6.0 PreviewCard defines the popup
and input behavior.

## Native interface and source defaults

Root owns lazy typed content, weak context, independent open/trigger/payload state and stable
anchored inputs. Controlled publications stay with the application. Accepted logical open, native
mount/exit, retained body and actual teardown remain separate lifetimes. Missing references use
same-input replacement checks; rejected or foreign/retired configurations retain working inputs.
Context state reads clone sources and never republish modal policy: a failed-first regression
caught constructor work mistakenly being performed by the read interface.

Content defaults to bottom/center, sideOffset=4px and alignOffset=4px. The latter differs from
Popover and must not be replaced by its zero alignment offset. Width is 256px, text 14px/20px,
padding 10px in Nova and 16px in Vega, and radius is the source rounded-lg in both. Unlike Popover,
HoverCard has no built-in body gap or Dialog role. Its popup is a generic native focus target,
not a Tab stop. The source ring/shadow and 100ms ease/95%-zoom/8px entry recipes share the retained
native anchored panel implementation with Popover; the two actual recipe types preserve their
public defaults and semantic roles. They add no extra hit or layout wrapper.

Trigger defaults to a native text anchor and supports arbitrary DialogAction render roots. It
preserves the actual root, URL, Enter-only link activation and authored focus eligibility. Host
callbacks own navigation, as with the library's existing TextLink interface. An anchor without
href still forwards pointer clicks while remaining outside keyboard focus order. Registering a
focus observer must not promote that placeholder into a focus target. A failed actual-window
comparison and public regression exposed both the lost click and unwanted focus before repair.

The trigger callback is a component action. The [shared TextLink binding](prose.md#retained-link-activation)
preserves handlers the application installs before configuring a trigger. The Windows
`hover_cards` example checks a veto followed by an accepted Enter on a link and the
same pair of pointer actions on a placeholder. Canceling the native navigation default
alone leaves the trigger callback available.

PreviewCard uses a 600ms entry delay, not a hover rest timer: pointer movement inside the link must
not restart opening. Close delay defaults to 300ms. Re-entering a hover close or switching active
triggers can open immediately, retaining the same child/body state. Clicking a reference follows
ordinary anchor behavior and does not toggle the popup. The source accepts mouse and pen hover
and opens independently on keyboard-visible focus.

Keyboard-visible focus also waits 600ms unless it moves from another enabled trigger while the
card is already open. Core Focused.related_target captures the actual previous native owner;
modality-only notifications name the current owner. The trigger ignores those modality-only
notifications while the authored control still updates its focus cue. This avoids inventing a
focus transition or guessing from the last trigger callback. Native preparation performs deferred
blur decisions after the final focus owner is known. Focus entering popup content keeps it open;
focusing out of popup content alone is not a new Trigger blur. Root acquires neither a modal focus
trap nor document scroll lock.

## Shared ownership and root-cause repairs

Tooltip and HoverCard use one retained input owner for actual trigger world bounds, weak links,
handler lifetime markers and default-group restoration. Core observe_focused/observe_blurred
register typed observers without granting input capabilities. They validate the live/candidate
owner, return exact HandlerScope lifetimes and follow window/node teardown. Normal control focus
registration remains an opt-in control interface. No private hooks, extra input dispatcher or
per-frame subscriptions are needed by the new component library.

Passive focus-open and blur tasks replace the same owner-scoped timer reservation. Old leases,
source replacement and retired roots cannot publish into a new trigger. Hover work has its own
owned deadline and gated pointer observation. A source close delay still applies when an earlier
open proposal was controlled or canceled: closing too early changed the controlled window's event
sequence. The expiry remains observable while raw open is false, but fires once and can be canceled
by a later press. Failed-first actual-window and shared-controller regressions cover both defects.

Generic native mouse dismissal preserves the pinned pointerdown/compatibility-mousedown proposal
phases when a controlled or canceled popup remains open. A normal accepted close or reentrant
replacement stops stale follow-up notifications. Pointer activation continues to reach the outside
control. All policies use the existing native transaction/lifecycle, not a browser runtime.

## Evidence and reproduction

Public tests/hover_card.rs checks source defaults, lazy mount/remount, layout and semantics,
controlled payload ownership, retained body geometry, pure context reads, placeholder eligibility
and foreign/retired/invalid input rejection. Shared hover/controller regressions retain expired
close proposals even when opening was not accepted. Source fixtures are generated independently
by reference/capture-hover-cards.mjs from the immutable installed official implementation.

The real-window hover_cards example drives pointer, focus, keyboard and timed input. It checks
entry delay while moving inside a reference, popup interaction, ordinary reference clicks,
body identity across trigger switches, Escape, delayed focus, focus into popup content, controlled
opening/dismissal, veto, placeholder clicks, close timing and transfer between enabled triggers.
Its barriers wait for presentation phases rather than consuming future hover/focus deadlines.

Build/run with --release --features dx12 and SHADCN_CAPTURE=1. Capture default nova/vega and
light/dark, then nova/light SHADCN_KIND=controlled/veto/placeholder/timed-close/focus-switch.
Compare complete records and exposed boxes with tools/compare_hover_cards.py. The standalone
Content unit fixture checks layout rather than assuming its dry build has dispatched mounted
window events; actual native windows verify settled painted geometry.

## Windows touch input

Windows promotes a primary touch to legacy mouse messages, and can also send a later
cursor refresh without device metadata at the same position. Treating that refresh as a
new mouse entry let a tap or hold arm the Hover Card delay. The renderer now carries the
original motion device through its window queue and retains it across source-less refreshes.
The PreviewCard hover controller filters touch-derived motion according to Base UI's mouse-like
pointer rule. The same anchor keeps regular touch navigation, keyboard focus opening and
mouse re-entry. A tap cannot be converted into a hover by a stationary refresh.

The Windows test drives OS touch injection, a real Tab sequence and device-tagged mouse input
on the verified native window. The browser runs the pinned PreviewCard with matched input.
Run the native fixture and compare complete interaction records with these commands.

```powershell
node reference/capture-hover-card-touch.mjs
pwsh -File tools/capture_hover_card_touch.ps1 -Executable <release-example>
python tools/compare_hover_cards.py --touch --freeze
```

## Windows desktop acceptance

Nine native and pinned-browser mouse and keyboard profiles match 76 complete readings and 36
layout boxes within 0.011719 logical px. Four Nova/Vega touch profiles in light and dark match
all 20 state readings. Each touch tap navigates once and neither a held contact nor its release
arms hover opening. Keyboard focus and genuine mouse re-entry open with their respective source
reasons. The final executable and source hashes are in the touch report. The renderer pin is
2d754c6cfee47a941af27a28e0cc21226139992e. [Touch acceptance evidence](hover-card-touch.json)

## Wrapped trigger placement

A single root rectangle used to include the unpainted area beside short lines and supply the
same width to every position. A wrapped `HoverCardLink` now uses the prepared font-content
fragments for pointer hits and positioning. The existing hover transaction remembers the last
line sampled before opening and retains that line through pointer movement. Focus clears the
sample. A hover already scheduled before focus can still use its original entry point.
Without a pointer sample, Top aligns to the first line and Bottom aligns to the last, even
after a collision flip. Both use the full vertical span. Left and Right use the rows sharing
the outward edge.
This also supplies the selected reference dimensions to custom offset callbacks.

Custom `HoverCardAction` implementations can return a prepared `Text` and its link's source range
through `inline_anchor_source`. Rectangular actions preserve their existing layout and hits.
Reflow refreshes the fragment cache through the renderer's prepared revision and transform.
Sampling a pointer uses cached fragments and the existing hover observer.

The Chromium 158.0.8127.108 fixture covers pointer entry and movement, pending hover followed
by focus, keyboard focus and flipping above the last viewport rows. All 96 popup rectangle
fields from the 24 actual Windows DX12 scenarios match Chromium exactly across Nova and Vega
in both modes. The native run also checks an exposed first-line hit after opening from the last
line and verifies that hovering the gap beside the short line stays closed. A solver regression
uses an indented first line to check candidate-specific reference selection.
[Browser fixture](../tests/fixtures/hover-card-inline-browser.json)

```powershell
node reference/capture-hover-card-inline.mjs
cargo build --release --locked --features dx12 --example hover_cards
# SHADCN_CAPTURE=1; SHADCN_KIND=inline; SHADCN_STYLE=nova|vega; SHADCN_MODE=light|dark
# SHADCN_INLINE_CASE=hover-first|hover-last|hover-move|hover-focus|focus-bottom|focus-flip
```

## Ancestor clipping

The open hosted card retains its placement, paint, semantic subtree and pointer actions when
an ancestor clips its trigger. Clipping updates `Placement::anchor_hidden`, the native equivalent
of the source Positioner's `data-anchor-hidden`. A partially visible reference stays available.
Standalone HoverCardContent keeps its existing availability policy.

The previous trigger reported only its placement geometry, so the host could miss an
ancestor clip. The trigger now reads the renderer's committed clip chain. Each side uses
the same inline rectangle for clipping and placement. A visible first line can therefore
keep a Top reference visible while the shorter last line of a Bottom reference is clipped.
The clipping update leaves the rectangle and offset callbacks untouched. It does not
recreate the content or run on an inactive trigger.

The browser fixture moves the clipping edge while holding the reference in place. It covers
partial and complete clipping, restoring the reference, and a wrapped reference that flips
above the available viewport space. All 60 states from 12 actual Windows DX12 windows
match Chromium 158.0.8127.108 for clipping status, placement side and popup bounds, across Nova
and Vega in both modes. All 60 native clicks activate the retained popup button.
[Browser fixture](../tests/fixtures/hover-card-clipping-browser.json)

```powershell
node reference/capture-hover-card-clipping.mjs
cargo build --release --locked --features dx12 --example hover_cards
# SHADCN_CAPTURE=1; SHADCN_KIND=clipping; SHADCN_STYLE=nova|vega; SHADCN_MODE=light|dark
# SHADCN_CLIP_CASE=rect|inline-bottom|inline-top
```

## Remaining differences

Further coverage includes nested floating trees, advanced render and handle compositions,
real pen hardware, reduced motion, transient frames, high DPI and
other desktop platforms. Glyph rasterization differs between the Windows renderer and Chromium
even when their measured boxes agree.


## Current measured checkpoint

Nine actual native/source sequences match all 76 complete readings: open/close proposals,
completion, focus, navigation callbacks, counter values and visibility. Four Nova/Vega light/dark
layout captures match 36 exposed boxes with a maximum difference of 0.011719 logical pixels.
The actual native and browser screenshots plus native records are retained in docs/screenshots;
python tools/compare_hover_cards.py docs/screenshots reproduces the record/geometry comparison.

The independent crate passed 393 Release checks across 41 suites, formatting and strict all-target
Release Clippy. Core's immutable focus provenance passed 1,316 Core/macros Release checks; its
capability-preserving observations passed 1,317, including the native-window/GPU feature gates,
formatting and strict all-target Clippy. Both published Core revisions are recorded in Git; the
crate uses the latter as an actual locked Git dependency, without a local path override.

The final shared-input revision also passed 38 fresh actual-window regression runs: Tooltip
(default palettes plus controlled/veto/keep-on-click and three edge flows), Popover (default
palettes plus controlled/veto/modal and nine hover flows), and Dialog/Sheet/AlertDialog across
all four palettes. Together with the nine HoverCard runs, this is 47 actual windows. The independent
Tooltip, Popover and Popover-hover comparison tools all still match their immutable browser
fixtures. This evidence covers those tested paths, not the remaining fidelity gates above.

## Calculated position offsets

`HoverCardProps::offsets` and `HoverCardContentProps::offsets` use the shared
[calculated placement contract](popover.md#calculated-position-offsets). A live offset
change repositions the retained PreviewCard body.
