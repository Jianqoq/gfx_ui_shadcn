# Avatar

The six pinned Base exports now have real native implementations: Avatar, AvatarImage,
AvatarFallback, AvatarBadge, AvatarGroup and AvatarGroupCount. No legacy component library is
read, linked or wrapped. This entry remains **in_progress** until the remaining fidelity gates
below have evidence; the full 64-component port and App migration are still required.

## Composition and ownership

Avatar owns the source status provider and exposes a weak `context()`. Queue authored parts with
`avatar.handle().push_with()`. Unlike rearranging DOM/layout children, the root's cached paint
projection puts its border pseudo surface after ordinary content and direct AvatarBadge children
last, preserving structural, accessibility and keyboard order. Pending child reservations must
survive an unrelated earlier commit; only a previously committed removal retires a badge key.
Group/Badge/Count expose their actual native root child hosts. AvatarIcon is a native SVG helper
for the source's direct-child SVG selectors, not a seventh registry export.

Images take application-owned AvatarImageState. Missing/error, loading and decoded-ready inputs
map to Error, Loading and Loaded; a root without an image stays Idle. `Ready(ImageBrush)` checks
intrinsic dimensions through the same shared decoded cache used by paint. A bad file becomes
Error/fallback. There is no Avatar-specific HTTP client, image cache, upload cache or resize IO.
The actual image surface exists only while its local source is loaded. Its circular clip and
centered object-cover transform update with the actual native frame; changing size does not
recreate it. Replacing alt/automation props updates the retained image. Empty alt excludes its
image subtree; restoring alt restores its image role/name without remounting.

Loading callbacks run before the root status publication. Unchanged status does not replay merely
because events/configuration were rebound. Image cleanup publishes Idle, even if another image
sibling remains Loaded: this deliberately follows Base's provider effect semantics rather than
inventing an any-loaded aggregate. Old input subscriptions retire on replacement/removal. A
window-scoped drop lease also retires a provider when callbacks are dropped without invocation;
a retained widget cannot keep a destroyed window's context live. Image callback captures and
fallback factory captures also retire on whole-window destruction, even with retained widget boxes. Foreign/retired configuration
is rejected before changing the working source.

Fallback takes a factory for caller-authored native content. Hidden intervals actually unmount
that content; the next visible interval creates fresh child-local state. Unchanged delay sources
preserve the existing deadline. None passes immediately; Some(0) requests a later frame. Once the
delay passes, later delay changes never rehide the fallback. Invalid native clock ranges are
rejected before replacing working configuration. Timers/subscriptions are scoped to their owner.
Factories supply a mounted interval's content; update its retained child state through normal
native bindings rather than re-running an imperative factory on every frame.

A visible fallback updates its automation ID and palette on that same native
surface. Previously both were captured at mount, so a new configuration took
effect only after the image hid and remounted the fallback. The controller
now owns a retained palette cell and rebinds it when the theme source changes.
The live surface applies only new automation ID revisions, including removal.
The root and caller content retain their identities, and a retired theme source
can no longer change their appearance. The regression first reproduced a stale
automation ID, and the pinned Nova and Vega source fixtures confirmed the
equivalent prop and light/dark theme updates on one DOM node and its content.

## Source styling

Default/small/large root sizes are 32/24/40px. Fallback is 14px/20px, or 12px/16px under a small
avatar ancestor. Root overflow remains visible; images/fallback round themselves. The real
one-pixel pseudo border uses darken in light mode and lighten in dark mode, in its own retained
blend layer. Painted widths are configured with Rect.border_widths, not layout-only border
spacing; a real screenshot regression caught and fixes the initial missing paint. The retained
descriptor revision includes size, affine and mode, so resize/theme changes cannot reuse an old
blend boundary. Badge sizes are 10/8/12px with a 2px outside background ring; small hides direct SVG.

AvatarIcon preserves standard SVG subpixel stroke geometry instead of opting into integer glyph
fitting inherited from the native window. The source's 16px viewBox/stroke-2 cross at 20px is a
2.5px stroke; fitting had made it 3px and shifted its centerline. A real-image regression first
failed with 98 RGB-level error, and now verifies identical transect width/phase/coverage within
5 levels. Geometry/path/viewBox are unchanged; this is a source-rendering policy, not an icon
coordinate compensation. Two opposite intersection corners still differ by up to 16 levels in
this capture because browser/native stroke contour antialiasing differs; complete raster parity
remains open. No Tileink pixel-fitting contract or global App alignment is changed.

Groups overlap non-last direct children by 8px and give only direct Avatar roots the source's
2px background ring. Count uses 32px normally, 40px for a large descendant and 24px for any small
descendant (small wins when mixed). Hidden DOM-equivalent avatar descendants still participate in
`:has` size selectors. Structural facts are cached by actual membership/source revisions; they do
not rescan the tree on stable frames. Theme tokens and content typography stay reactive.

## Evidence and commands

`tests/avatar.rs` and `avatar::children::tests` exercise actual source lifetimes, callback order,
retired/foreign ownership, stable loaded-image identity/props, hidden descendant selectors,
fallback delay changes, invalid delay rejection and pending layer membership.
`reference/capture-avatars.mjs` mounts all six actual pinned official parts, both Nova/Vega styles
and light/dark themes. `examples/avatars.rs` opens real native windows from the same 15 authored
cases; it checks passive semantics and records actual pixels/boxes. `tools/verify_avatars.py`
compares 200 nonempty native/browser boxes (maximum raw delta 0.010406px in this run), 56
text-free image/border/blend pixels and 320 SVG stroke transect samples. Fractional side edges are still covered geometrically but
are omitted from exact pixel samples because native/browser edge coverage differs. This is not
a claim of full raster equality.

```text
cargo test --release --features dx12
cargo fmt --all --check
cargo clippy --release --features dx12 --all-targets -- -D warnings
cargo run --release --features dx12 --example avatars
node reference/capture-avatars.mjs
python tools/verify_avatars.py
```

Set SHADCN_CAPTURE=1 and SHADCN_STYLE=nova/vega for automated native acceptance.

![Native Avatar](screenshots/native-avatars-nova.png)
![Official browser Avatar](screenshots/browser-avatars-nova.png)

Final checkpoint verification: 415 Release checks across 43 suites, formatting and strict
all-target Clippy passed. The pinned source hash audit passed; full registry verification is
still incomplete.

## Remaining fidelity gates

Verify real timed image-loading/delay transitions against an instrumented official lifecycle
reference (including cached image, srcset/cross-origin resources and zero-delay effects); broad
nested/render-as composition, detached/portal styling, arbitrary badge wrappers/stacking and
changes to arbitrary content in an already-mounted fallback; image accessibility against the platform
adapter; fractional/DPR raster/resize/theme matrices and complete text pixel review. Application
IO/srcset choice belongs to the application resource boundary. These are required follow-up gates,
not an exception reducing the full registry/App migration objective.
