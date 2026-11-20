# Hover Card

All three immutable shadcn Base exports now have real native parts: HoverCard,
HoverCardTrigger and HoverCardContent. Behavior comes from pinned Base UI 1.6.0 PreviewCard,
not a Popover click policy. The entry remains in_progress until the remaining gates below close.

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

PreviewCard uses a 600ms entry delay, not a hover rest timer: pointer movement inside the link must
not restart opening. Close delay defaults to 300ms. Re-entering a hover close or switching active
triggers can open immediately, retaining the same child/body state. Clicking a reference follows
ordinary anchor behavior and does not toggle the popup. Mouse-only hover and safe-polygon source
behavior are distinct from focus opening.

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

## Remaining completion gates

Inline/multiline anchor rectangles, nested floating trees, clipping ancestors beyond the viewport,
additional render/attribute/handle compositions, touch/pen filtering, broader motion/reduced-motion
and DPI/raster matrices still require implementation or proof. The current native mouse tests do
not prove touch exclusion. These are full-port requirements, not exceptions to fidelity. The whole
64-component/387-export target, App migration and legacy retirement remain unfinished.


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
