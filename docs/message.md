# Native Message parts

MessageGroup, Message, MessageAvatar, MessageContent, MessageHeader and MessageFooter are six
independent caller-composed parts. They install no invented avatar, message, text, button or
focus behavior. Nova and Vega use identical pinned source rules. The roots publish their source
slots; Message publishes live align and respects caller data-attribute override priority.

## Structural semantics

Message reverses its row from effective data-align. All six parts bind the nearest authored
LayoutDirectionProvider to their native layout node. Previously the Message styles left Taffy
at its LTR default, so an inherited RTL Start message kept its avatar on the left and the
Header and Footer still ordered their children left to right. Taffy now resolves the row,
column cross-axis alignment and metadata ordering from the inherited direction. Live direction
changes preserve the mounted message, its authored children and the existing slot selectors.

Named Message ancestor selectors match any qualifying ancestor in the same physical tree,
including outside nested Start messages. An actual descendant message-footer slot translates
the whole Avatar subtree upward 32px without reserving extra layout space.
A hidden footer still matches the source attribute selector. A footer whose slot was overridden
no longer matches it. Any ghost-variant descendant removes Header and Footer horizontal padding.
Their own classes, font size and weight remain independent from overridden source attributes.
Bind the Footer root's `visible` property to remove its subtree from layout, paint, keyboard
navigation and accessibility. The Footer remains a retained descendant, so the Avatar translation
continues to match the Footer slot. Native `display` controls layout participation.

End MessageContent aligns only immediate source children carrying any data-slot attribute,
including an empty attribute value. Ordinary untagged children and deeper wrapped elements retain
their authored alignment. Transparent native assembly hosts do not invent source elements.
The renderer's owner-scoped child alignment overlay preserves live authored style bindings
under the selector and reveals their latest value when it stops matching. It also prunes removed
targets and owners. This fixes the root cause without component snapshots, binding replacement,
layout offsets, a Taffy fork or per-frame child traversal on an unchanged structure.

### Portal boundaries

Message used the retained widget tree to resolve both named groups and descendant selectors.
That tree keeps a portal under its logical owner even though the popup renders in a separate
surface. A footer inside a popup moved the host avatar up by 32px. In the opposite direction,
a host's End alignment and Ghost buttons aligned the popup footer to the right and removed
its 12px horizontal padding.

Message now matches effective footer slots and Ghost variants against physical ancestors.
The same boundary applies when a part reads a group's alignment, footer presence or padding.
Content visits immediate source children through transparent assembly hosts and updates their
alignment only on slot, presence, topology or alignment changes. The tests attach and retire a
portal boundary with the same native controls mounted, checking both directions and restoration.
Ordinary nested messages continue to inherit every matching group.

Bubble now publishes its live source attributes, so real Ghost Bubble composition drives the
same Message ancestor selectors as arbitrary caller-authored attributes. A failed-first native
regression covers repeatedly entering and leaving Ghost. Reconfiguration retires old input
subscriptions without remounting caller children. All parts retain passive container semantics.

## Windows desktop acceptance

reference/message.tsx composes actual immutable generated official Message and Bubble parts.
Four browser windows (Nova/Vega, light/dark) capture 18 states each. The original matrix covers
Start, End, Ghost, End/Ghost, omitted footer or avatar, untagged children, both align overrides,
an empty footer slot, long text, narrow width and authored Stretch under the selector.
The same mounted scene tests inherited RTL Start, RTL End and RTL End/Ghost, then switches back
to LTR. Slot-tagged and untagged children, the Avatar and separate Header and Footer children
exercise the logical alignment and internal order. These 16 direction states match Chromium
with a maximum box error of 0.02344 CSS px.
The same caller-authored cases drive a shared native scene in tests and actual DX12 windows.
Source hashes, screenshot hashes and binary identity accompany the native comparison report.
The source-copy CLI consumer builds and configures all six public exports independently.
The current run contains 72 states, 812 actual part boxes and all 144 original PNGs. All 72
previous native frames have the same bytes. The 20 recorded geometry differences are limited
to the two intrinsic-width cases below.

[Native light](screenshots/native-message-nova-light-start.png) ·
[Official light](screenshots/browser-message-nova-light-start.png) ·
[Native dark](screenshots/native-message-nova-dark-end-ghost.png) ·
[Official dark](screenshots/browser-message-nova-dark-end-ghost.png)

[Native RTL Start](screenshots/native-message-vega-dark-rtl-start.png) ·
[Official RTL Start](screenshots/browser-message-vega-dark-rtl-start.png)

The authored-control scenario composes an avatar button and Copy and Retry actions inside Message,
plus a button after the group. Both fixtures cover focus retention when alignment reverses,
keyboard and coordinate activation of the moved Avatar button, forward Tab past a hidden Footer
and reverse Tab past a disabled button after the Footer returns.
The portal scenario opens a second message with an independently aligned footer. Its authored
metadata slot replaces the default footer slot, so its avatar stays at the bottom. Reply keeps
its 12px inset and keyboard focus when the two messages change alignment independently.
The test activates Reply by click and then Enter. Browser screenshots wait for focus and hover
transitions to finish so the previously focused button cannot leave a transient ring.

All 72 native action states matched Chromium, including the original 52 unchanged states.
The 824 measured bounds differed by at most 0.01661px. The native semantic snapshots expose
Button roles and the accessible names
`Open profile` and `Copy`. [Action comparison](message-actions-native.json) ·
[Native light](screenshots/native-message-actions-nova-light.png) ·
[Official light](screenshots/browser-message-actions-nova-light.png)

[Native popup](screenshots/native-message-actions-nova-light-portal.png) ·
[Official popup](screenshots/browser-message-actions-nova-light-portal.png) ·
[Native dark popup](screenshots/native-message-actions-vega-dark-portal.png) ·
[Official dark popup](screenshots/browser-message-actions-vega-dark-portal.png) ·
[Standard comparison](message-comparison.json)

The original preview explicitly disabled WindowConfig.pixel_align. That opted stationary UI
text out of the renderer's existing pixel-fitting policy, causing fractional glyph placements
to be bilinearly resampled. An eight-window controlled comparison changed only pixel fitting
and grayscale/RGB mask selection, with the same font, size, weight and source composition.
Restoring fitting raised neutral text coverage purity from 84.5% to 99.4% of the browser in light
mode and from 90.3% to 101.7% in dark mode. Coverage mass remained within 2% of the browser,
and every measured semantic box stayed identical. Selecting RGB masks alone did not fix it.

The preview now uses the normal UI pixel policy, which fixes the resampling at its source. The
permanent native acceptance checks the actual unscaled Ghost text pixels and measures coverage
mass independently of edge purity. Two actual unfitted frames exercise the failure path.
See [the controlled policy comparison](message-text-policy.json).

## Remaining differences

Two intrinsic-width extremes differ from the browser.
At 180px Message width, the content track is 140px and CSS Bubble's 80% cap produces 112px.
Official Taffy 0.15.1 with Cosmic Text produces about 89.84766px after measuring wrapped lines.
The reduced regression uses only official Taffy, Cosmic Text and Inter; it reproduces the
same width without gfx_ui layout, component lifecycle, data selectors or generated child slots.
Using word-only min-content measurement does not remove the discrepancy. Long unbroken text
also leaves about 0.28516px intrinsic width difference in BubbleContent. Both browser conformance
checks remain explicitly ignored until the intrinsic-width contract can be met without local
compensation. The other sixteen cases run normally for both styles and both palettes.

Other display scales, additional font raster comparisons, direct assistive-technology testing,
touch and non-Windows platforms remain outside this acceptance.

Run `node reference/capture-message.mjs` for the standard browser cases. Run the `message`
integration test and build the `message` example in Release with `dx12`. Compare the Windows
captures with `python tools/capture_message.py --exe <absolute release example path>`.

For the composed actions, run `node reference/capture-message-actions.mjs` and build the
`message_actions` example in Release with `dx12`. Run
`python tools/compare_message_actions.py --capture --executable <absolute release example path>`
to launch and compare all four profiles.
