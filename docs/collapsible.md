# Native Collapsible

The pinned shadcn Base wrapper exports Collapsible, CollapsibleTrigger and CollapsibleContent
and adds no visual recipe or default motion. Its underlying primitive is Base UI 1.6.0. The
native parts therefore do not acquire Accordion typography, chevrons, panel padding or a 200ms
animation. Borders, padding, buttons and backgrounds in the acceptance scene are authored by
that scene on both sides.

## Interface and ownership

Collapsible owns one real block/DynChildren root and a weak, window-local context. Configure it
with CollapsibleState and CollapsibleEvents. An uncontrolled state commits an accepted proposal;
a controlled state notifies its owner without publishing. Cancellation and callback errors prevent
commit. Explicit publications, same-value revisions, a newer reentrant request, retirement and
model replacement supersede an older proposal. Callbacks and resource destructors run outside
model borrows. Replaced sources and whole-window teardown retire their observers/resources.

CollapsibleTrigger is one actual button-like DynChildren root. content_mut() accepts arbitrary
native content; accessible_name declares its control name. No text/chevron is invented. Disabled
inherits Root unless the caller explicitly supplies a value/source, so false can override a disabled
Root. ARIA disability retains Tab focus and does not fade the primitive; ordinary pointer hits and
activation are suppressed. Enter/Space use the Core's native button activation policy. Expanded and
controls relationships follow the live Root and registered Panel; closed triggers expose no controls.
The default native auto-focus outline still needs broader raster/platform review.

CollapsibleContent owns one real block/DynSlot surface. Layout overrides live on the part and
surface()/surface_mut() expose its actual painted root; the child slot remains private and
lifecycle-owned. Its typed factory configures a fresh caller
body per logical mount. Default closed panels do not construct that body; closing really removes
it, and reopening reconstructs local state. keep_mounted retains the existing body and its state.
hidden_until_found also forces retention, skips body layout/paint/input while preserving the
Panel's own box decoration/padding, and exposes context.reveal() for native find-in-page/beforematch.
Reveal reports reason:none, is cancelable and works even when Root is disabled.

A private root alias changes inherited body visibility without adding a layout element or overwriting
caller-authored visibility. The same compile-time proxy protocol forwards all renderer/portal/drag
and teardown hooks for Trigger and body aliases. The proxy adds no layout node, widget registry or additional dynamic dispatch; the Slot
still uses Core's normal typed dynamic-child protocol. The application body is a direct layout child of the actual Panel.

Panel configuration/factory ownership is separate from physical lifecycle work. Existing retained
bodies survive same-type configuration; a type replacement remounts only the body. Queued callbacks
carry a configuration serial and cannot resurrect replaced/retired content. A rejected factory
surfaces its error and does not retry every frame; reconfiguration can recover. Structural work
runs in Core safe mutation phases, with ordinary stable frames doing no reconstruction.

## Root-cause regression

Closing Root from inside its content factory used to let the obsolete body appear for one frame:
only a redraw request was published, leaving visibility stale until the next preparation. A
failing-first regression checks that same committing frame. Visibility now updates immediately
with the source change; actual removal remains queued in the safe phase. This fixes the cause
without an artificial frame delay, extra wrapper, layout offset or eager data reconstruction.

The browser harness also prebuilds the newly enabled Base UI entry point with its common React
instance. Otherwise Vite's first-load dependency reload could mix two module generations and
produce an invalid-hook error. The real browser scenario rejects all page errors and covers this
reference-loader fix; no official component source is modified.

## Native source attributes

Root, Trigger and Panel register their shadcn `data-slot` on the actual native owner.
Root and Panel publish `data-open` or `data-closed`. Trigger publishes `data-panel-open`
while expanded. All three derive `data-disabled` from Root; a Trigger override affects
its accessible state and activation policy independently. Outer `DataAttributes` and
Trace slots continue to take precedence for the keys they declare.

The previous implementation exposed accessibility and visibility changes without projecting
the corresponding source attributes. It also kept the closed, non-retained Panel owner in the
source tree. The same logical lifecycle now controls source presence and body mounting. A
normal closed Panel drops out of structural selectors, including any caller attributes on
its owner. `keep_mounted` and `hidden_until_found` keep the Panel present while closed.
The mounted exit interval of styled Trace panels also keeps its source owner. Stable state
allocates no attribute maps during panel layout or motion frames.

`node reference/capture-collapsible-attributes.mjs` captures the installed Base component.
All 68 Chromium captures agree across Nova/Vega and light/dark. The Release test replays
the 17 distinct source states against the native nodes using
[`collapsible-attributes-browser.json`](../tests/fixtures/collapsible-attributes-browser.json).
Another test covers live retention, local disability overrides, attribute precedence and
retired sources. The Trace lifecycle test checks the retained slots during exit.

Root owns the shared transition phase. Its open and phase flags reach Trigger and Content in
one state update. An opening publishes `data-starting-style` immediately and clears it at the
next owner frame. A close with a mounted exit publishes `data-ending-style` at that frame.
The currently registered Content reports exit completion using its registration serial.
An open-value change replaces pending frame work, including a callback already copied for
delivery. An unstyled close completes before the next frame and produces no ending marker.

Content inherits both phases from Root when its height transition is active. A plain opening or
search reveal bypasses the Content entry marker. Closed searchable Content still exposes its
own starting marker. The old native implementation derived both markers solely from the
Content height binding, so Root and Trigger could never match a phase selector and Content
entered the exit phase before the official frame boundary. The lifecycle now uses the existing
owner frame callback for the discrete phase and the existing Motion binding for interpolation.
The phase regression checks positive and suppressed markers for the three real parts against
the installed browser, including initial open, reversal, a controlled proposal and a veto.
[Chromium phase fixture](../tests/fixtures/collapsible-phases-browser.json)

## Evidence

The shared case inputs exercise all three parts, initially open/closed, true unmount/reset,
retention, until-found own padding and reveal, disabled Tab focus, explicit enabled override,
controlled/canceled proposals and native pointer/Enter/Space. Browser and native event sequences
are compared in order. Both Nova/Vega and light/dark have actual window captures. DOM measurements
of hidden-until-found descendants can still return boxes; those descendants are explicitly excluded
from visible-layout comparison, while the Panel's visible own box remains compared and pixel-checked.

Semantic/edge regressions additionally cover source retirement, reentrant proposals, cross-window
atomicity, failed factories/recovery, caller-hidden bodies, body type replacement, same-frame
factory-close safety and whole-window teardown with a retained widget. A strict headless layout
regression compares the same authored boxes with the unmodified official browser (0.03px bound).
No Taffy change, font normalization, geometry compensation or old component dependency is used.

![Actual native Collapsible](screenshots/native-collapsible-nova.png)

![Official installed Collapsible](screenshots/browser-collapsible-nova.png)


The initial checkpoint passed 273 crate release tests, formatting and strict release all-target Clippy.
The two actual native window scenarios pass. They match 88 visible official-source boxes (maximum
0.014648 logical px), 24 ordered change events and 12 panel/border pixel samples. The pinned source
hashes and 64-component/387-export inventory remain intact; complete registry fidelity and App
migration/legacy retirement remain unproven and unfinished.

## Windows desktop acceptance

With renderer `7a05e7fa86c0eacf054d11e74240ac7edfcfe6f6`, the refreshed
Windows DX12 comparison matches 88 visible bounds within 0.014648 px,
24 ordered operations and all 12 sampled surface colors within the fixture
tolerance. It also matches 44 authored Trigger states, 18 authored Root
and Panel states, eight authored keyframe states, six keyframe dimension
states and the four linear width samples. The authored Panel, mounted
presence and keyframe screenshots match at every pixel. The padded
keyframe dimension shot differs at four border-corner pixels.

The refreshed Windows UI Automation comparison matches the nine
disabled, controlled, canceled, labelled and initially expanded configurations
described in [Windows disclosure actions](#windows-disclosure-actions).

The [single-contact comparison](collapsible-touch.json) matches 96
Windows and Chromium states, including their callback sequence, names and
expanded and disabled states. Closing a default panel resets its counter.
A retained panel preserves the value across close and reopen. The disabled
trigger emits no proposal. The enabled override opens even when its Root
is disabled, and controlled and canceled proposals leave the panel closed.
The explicit find action reveals the retained searchable panel.

The Windows desktop scope covers keyboard, mouse, injected single-contact
touch, UI Automation and the typed native authored surfaces. Search hosts
call the native reveal action. Browser find-in-page, non-Windows input and
accessibility providers, and broader authored portal and RTL combinations
remain separate fidelity checks.

```powershell
node reference/capture-collapsible-touch.mjs
cargo build --release --locked --features dx12 --example collapsibles
pwsh -NoProfile -File tools/capture_collapsible_touch.ps1 -Executable target/release/examples/collapsibles.exe
python tools/compare_collapsible_touch.py
```

## Native Trigger FieldSet ancestry — 2026-11-04

Trigger disabled=false can override Root but cannot override HTML FieldSet
disability. Native focus remains available for authored ARIA disability and is
removed by inherited native disability. See [native pressable scopes](native-pressables-fieldset.md)
for source evidence and the independent actual-button regression.

## Styled Trace panel transition

`CollapsibleContent::configure_height_transition` accepts a motion policy, an authored duration
and an easing curve. Trace uses the same entry point with its 200 ms recipe. Duration and easing
changes apply to future retargets. An instant policy or zero duration settles the current track.
The stock Collapsible still uses the immediate unstyled recipe.

A projected body supplies the expanded layout after its real width and body position are known.
The old height track targeted the body box alone and clipped the panel's own padding. It also
attached measurement only while constructing a body, so opting in after mount would miss that
body. The panel now measures the committed body in its own coordinates, including the panel's
padding and border sizing, independently of the clipped viewport's current height. A retired or
replaced body's serial cannot retarget the current panel.

The existing shared Motion transition samples the displayed height for an interrupted
opening or close. Logical expanded state updates immediately and exit keeps the body
available through the binding's actual endpoint. An overshooting curve can reach a zero
height early. The layout clamps the used height while the body stays mounted for the rest
of the Motion track. The final closed state applies the existing
retention or unmount policy. Initial opens and native find reveals use auto height.
Settled panels use auto height for subsequent layout changes.

`CollapsibleContentContext::transition_dimensions` reports the measured width and height during
the native height track. These correspond to the Base UI panel scroll dimensions, without borders.
Root and Content keep the ending marker through the Motion endpoint. A closed
`hidden_until_found` panel keeps `data-starting-style` until reveal.

Run `node reference/capture-collapsible-motion.mjs` to capture the official browser scene.
The fixture records the size variables and physical midpoint of a linear transition on a padded
panel, the auto-height resize, the closing midpoint, the closed hidden-until-found marker and a
curve that passes the closing endpoint before it finishes. The native Release regressions seek
the real Motion binding at the same times. [Browser fixture](../tests/fixtures/collapsible-motion-browser.json)
· [Trace window evidence](trace.md)

## Width and paired size transitions

`CollapsibleContent::configure_width_transition` accepts the panel's expanded layout width as a
dimension or reactive source and the same Motion options as the height entry point. Use
`Dimension::auto()` for a block that follows its container. The size rule is active again at rest
so resize and content reflow remain ordinary native layout.

An animated entry or a reversal measures the committed body at the expanded width in the
frame's layout stabilization pass. Measuring the clipped node at its current animation sample
would feed a shrinking width and a newly wrapped height back into the targets. Only the next
stable pass can be presented. Motion then interpolates from the displayed width. The two axes can
run with different durations. The panel returns to its expanded layout when both are done and
retains its body through the later closing endpoint.

Run `node reference/capture-collapsible-width.mjs` to capture Chromium's width rule for the
official Collapsible. The fixture records the 120 px opening sample, the fully open 240 px,
resizing to 180 px at rest, and the 90 px closing sample. Release regressions seek the real native
Motion bindings at the same points and check interruption, paired-size lifetime, caller-hidden
content, and reduced motion. The native DX12 window fixture also seeks these four states and
captures the actual frames. Set `SHADCN_CASE=width` and run the `collapsibles` example.
[Browser width fixture](../tests/fixtures/collapsible-width-browser.json)

## Windows disclosure actions

Collapsible and Accordion triggers publish the native ExpandCollapse action along with their
expanded state. They previously published the state alone, so an assistive client could read it
but could not change it through ExpandCollapse. The renderer routes an applicable expand or
collapse request through the same button activation as keyboard and pointer input. The trigger
keeps its existing disabled policy and the Root can reject or delegate the request.
[Core Accessibility API Mappings](https://www.w3.org/TR/core-aam-1.2/)

The Windows comparison uses the pinned shadcn components in Chromium and the same nine named
Nova fixtures in the native DX12 examples. It checks accessible names, focusability, enabled state,
initially open and closed panels, retained panels, disabled override, controlled and canceled
proposals, and retained trigger identity. A semantic regression also checks availability of the
action and the panel relationship in closed and open state.
For a disabled trigger, Chromium returns `ElementNotAvailableException` and the native
provider returns `ElementNotEnabledException`. Both reject the action and leave the panel closed.

```powershell
cargo build --release --locked --features dx12 --example label_pressables --example collapsibles
node reference/capture-disclosure-accessibility.mjs target/release/examples/label_pressables.exe target/release/examples/collapsibles.exe
```

## Authored Trigger roots

`CollapsibleTriggerRender<W>` uses the caller's widget directly. Configure layout, paint,
accessible names and authored handlers through `content_mut()`. The disclosure binds its
state, focus and panel relation to that same element. Reactive data attributes can override
the generated slot and state declarations.

Both Trigger entry points own their event registrations. Reconfiguration replaces only
the Trigger's callbacks, and an authored activation callback runs before the disclosure
change. Canceling that change and canceling a native default are independent. An authored
button can supply its form action, and an authored anchor can supply its navigation callback.
An anchor's Space release follows the Base UI disclosure route without invoking navigation.

A custom button or anchor with ARIA disability can still deliver an authored pointer callback
while its disclosure and native default are disabled. A native button under a disabled
fieldset follows the fieldset's stronger input restriction. The existing unstyled Trigger
uses its built-in button surface and focus ring.

Run `node reference/capture-collapsible-render.mjs` to capture the official authored roots.
Run the `collapsible_render` DX12 example with `SHADCN_CASE` set to a case key from
`artifacts/browser-collapsible-render.json`. The fixture compares authored geometry, focus,
state, disabled inheritance, handler order, form entries, navigation and the panel relation.

## Authored Root and Panel surfaces

`CollapsibleRender<W>` binds disclosure state directly to a caller's widget, including its
existing layout, semantic role and accessible name. The optional reactive data declarations take
precedence over the default disclosure attributes.

`CollapsibleContentRender<W>` uses a caller's `DynSlot` as the painted Panel surface, or a
typed `CollapsiblePanelSurface` that exposes the slot at its actual root. A nested slot would make
layout sizing, clipping and the Trigger control relation target different elements, so construction
rejects it. Put Panel content in the body factory for the regular unmount, retained and
hidden-until-found policies. Those policies gate inherited visibility so the caller can still
control the Panel surface's own visibility. Motion tracks and measurement use the same root.

The native slot surface retains its identity while closed. The default close removes the body and
its local state, suppresses the surface in layout and accessibility, and removes its selector
presence. The browser also removes the authored DOM element itself.

Run `node reference/capture-collapsible-parts.mjs` and the `collapsible_render` DX12 example with
`SHADCN_CASE=parts-unmount`, `parts-retained` and `parts-found`. The scenes check the authored
region names, the Trigger's control relation, painted bounds, body mount count and find reveal
against unmodified official Chromium components.

All nine states match. The 360 × 220 capture of the initial open state matches at every RGBA
pixel. [Native DX12](screenshots/native-collapsible-parts.png) ·
[Official Chromium](screenshots/browser-collapsible-parts.png)

## Authored keyframe playback

Build native Motion bindings on the Panel element and pass their IDs to
`CollapsibleContentContext::configure_keyframes`. The enter and exit lists can combine independent
numeric and brush tracks with their own timing. The supplied restore callback applies the
underlying authored style once an animation is removed. Motion handles easing, keyframe sampling,
delays and completion on the window's existing clock.

Initially open and search-revealed panels use the settled style. Normal entry waits for the body
to mount. Exit retains the Panel and body until every active exit binding completes or is
cancelled. Reversal cancels the old bindings, clears their styles and starts the new bindings
from their authored first keyframes. Reduced motion cancels active playback and applies the
settled style. Replacing a keyframe recipe validates its bindings before changing the active exit.

Run `node reference/capture-collapsible-keyframes.mjs` and the `collapsible_render` DX12 example
with `SHADCN_CASE=parts-keyframes` to compare authored opacity and layout keyframes, early
completion of one track, reversal, unmount and fresh entry.

All eight states match. The 360 × 220 capture halfway through exit matches at every RGBA pixel.
[Native DX12](screenshots/native-collapsible-keyframes.png) ·
[Official Chromium](screenshots/browser-collapsible-keyframes.png)

## Scroll dimensions for authored keyframes

`CollapsibleContentContext::keyframe_dimensions_source()` exposes the resolved scroll width and
height as a reactive measurement output for native Motion keyframes. The value is `None` when the
variables resolve to `auto`. With authored keyframes alone, `transition_dimensions()` also reports
the same snapshot. The scroll box includes padding and reachable content overflow and excludes the
Panel border. Values retain native logical-pixel precision.

Entry and exit take separate snapshots of the committed layout before the first Motion sample.
An entry probe cannot paint its expanded size before the starting keyframe. The snapshot remains
fixed throughout a playback even if the content changes or wraps. Exit reads the layout again,
including any resize that took place during entry or while open. Completion, cancellation and
teardown release the published measurement. Callers animating the border box can add their
authored border widths to the measurement, as demonstrated in the reference fixture.

Run `node reference/capture-collapsible-keyframe-dimensions.mjs` and the `collapsible_render`
DX12 example with `SHADCN_CASE=parts-dimensions` for the padded, bordered Panel and live resizing
cases.

All six measured and displayed states match. The exit screenshot differs at four border-corner
pixels because the native and browser renderers apply different edge coverage there.
[Native DX12](screenshots/native-collapsible-keyframe-dimensions.png) ·
[Official Chromium](screenshots/browser-collapsible-keyframe-dimensions.png)

## Fully mounted and unmounted authored surfaces

Use `CollapsibleRender<CollapsibleContentPresence>` when the intended Panel parent is also the
Collapsible Root. The presence host can also be the Panel's intended nested layout parent. It
mounts `CollapsibleContentRender<W>` directly as a keyed native child with the authored surface's
identity, so the default close releases both `W` and its body. A later open constructs both
again. The static authored siblings keep their order, and the next Panel occupies the same
dynamic position.

`CollapsibleContentPresence::configure` accepts the authored surface setup and body factory.
Both run for each mount. Reactive retention inputs can preserve the original surface or reveal
it through native find-in-page. Changing the factory recipe replaces its current subtree.
The sized and authored Motion transitions use the same Panel lifecycle as the static
`CollapsibleContentRender<W>` surface.

The Trigger's control relation is published after the native host commits the Panel. The
same lease is released at physical removal. The keyed host waits on the Panel's existing
exit state, and a reversal preserves its native identity while that exit is active. Surface
setup failures leave the previous committed subtree, body, and control relationship active.
The host holds the old recipe until the candidate commits because the native layout transaction
can reject a replacement after configuration. The old recipe can still remount on a later open.
On success, the host retires Panel state before removing the subtree as one structural mutation.
The retired Panel stops queuing child changes while its parent removes it.

Run `node reference/capture-collapsible-parts.mjs` and the `collapsible_render` DX12 example with
`SHADCN_CASE=parts-mounted`, `parts-mounted-retained` and `parts-mounted-found`. The shared
reference checks the layout, control relation, retained identity and replacement after close.
All nine states match. The 360 × 220 initial open frame also matches Chromium pixel for pixel.
[Native DX12](screenshots/native-collapsible-presence.png) ·
[Official Chromium](screenshots/browser-collapsible-parts.png)
