# Native Message parts

MessageGroup, Message, MessageAvatar, MessageContent, MessageHeader and MessageFooter are six
independent caller-composed parts. They install no invented avatar, message, text, button or
focus behavior. Nova and Vega use identical pinned source rules. The roots publish their source
slots; Message publishes live align and respects caller data-attribute override priority.

## Structural semantics

Message reverses its row from effective data-align. Named Message ancestor selectors match any
qualifying ancestor, including outside nested Start messages. An actual descendant message-footer
slot translates the whole Avatar subtree upward 32px without reserving extra layout space.
A hidden footer still matches the source attribute selector. A footer whose slot was overridden
no longer matches it. Any ghost-variant descendant removes Header and Footer horizontal padding.
Their own classes, font size and weight remain independent from overridden source attributes.
Bind the Footer root's `visible` property to remove its subtree from layout, paint, keyboard
navigation and accessibility. The Footer remains a retained descendant, so the Avatar translation
continues to match the Footer slot. Native `display` controls layout participation.

End MessageContent aligns only immediate logical children carrying any data-slot attribute,
including an empty attribute value. Ordinary untagged children and deeper wrapped elements retain
their authored alignment. Transparent native assembly hosts do not invent source elements.
The renderer's owner-scoped child alignment overlay preserves live authored style bindings
under the selector and reveals their latest value when it stops matching. It also prunes removed
targets and owners. This fixes the root cause without component snapshots, binding replacement,
layout offsets, a Taffy fork or per-frame child traversal on an unchanged structure.

Bubble now publishes its live source attributes, so real Ghost Bubble composition drives the
same Message ancestor selectors as arbitrary caller-authored attributes. A failed-first native
regression covers repeatedly entering and leaving Ghost. Reconfiguration retires old input
subscriptions without remounting caller children. All parts retain passive container semantics.

## Windows desktop acceptance

reference/message.tsx composes actual immutable generated official Message and Bubble parts.
Four browser windows (Nova/Vega, light/dark) capture 14 states each: Start, End, Ghost,
End/Ghost, omitted footer or avatar, untagged children, both align overrides, empty footer
slot, long text, narrow width and live authored Stretch under the selector.
The same caller-authored cases drive a shared native scene in tests and actual DX12 windows.
Source hashes, screenshot hashes and binary identity accompany the native comparison report.
The source-copy CLI consumer builds and configures all six public exports independently.
The archived native run contains 56 states, 604 actual part boxes and all 112 original PNGs.
There are no unexpected geometry differences; the 20 recorded scalar differences are limited
to the two intrinsic-width cases below. The report records both the native executable hash
and exact native source hashes.

[Native light](screenshots/native-message-nova-light-start.png) ·
[Official light](screenshots/browser-message-nova-light-start.png) ·
[Native dark](screenshots/native-message-nova-dark-end-ghost.png) ·
[Official dark](screenshots/browser-message-nova-dark-end-ghost.png)

The authored-control scenario composes an avatar button and Copy and Retry actions inside Message,
plus a button after the group. Both fixtures cover focus retention when alignment reverses,
keyboard and coordinate activation of the moved Avatar button, forward Tab past a hidden Footer
and reverse Tab past a disabled button after the Footer returns.
All 52 native action states matched Chromium. The 484 measured bounds differed by at most
0.01661px. The native semantic snapshots expose Button roles and the accessible names
`Open profile` and `Copy`. [Action comparison](message-actions-native.json) ·
[Native light](screenshots/native-message-actions-nova-light.png) ·
[Official light](screenshots/browser-message-actions-nova-light.png)

The library and Message integration tests pass 1,014 Release cases. One opt-in performance test
and two known intrinsic-width checks are ignored in that run. Rust formatting and strict all-target
Release Clippy pass. [Standard comparison](message-comparison.json)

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
compensation; the other twelve cases run normally for both styles and both palettes.

Other display scales, additional font raster comparisons, direct assistive-technology testing,
touch and non-Windows platforms remain outside this acceptance.

Run `node reference/capture-message.mjs` for the standard browser cases. Run the `message`
integration test and build the `message` example in Release with `dx12`. Compare the Windows
captures with `python tools/capture_message.py --exe <absolute release example path>`.

For the composed actions, run `node reference/capture-message-actions.mjs` and build the
`message_actions` example in Release with `dx12,native-window-tests`. Run
`python tools/compare_message_actions.py --capture --executable <absolute release example path>`
to launch and compare all four profiles.
