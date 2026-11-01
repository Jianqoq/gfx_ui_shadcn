# Native prose descendants

`prose::Paragraph<W = Text>` is a native paragraph block, not an Accordion-specific spacer.
Its root has the native Paragraph accessibility role, no default focus or activation target,
full block width, transparent paint and zero preflight margin. Typed content keeps its own
layout and interaction declarations. Only intrinsic DynChildren/DynSlot hosts use block flow.

An Accordion Content context supplies its descendant recipe:

```rust
let prose = panel.context().prose()?;
paragraph.configure(ctx, Some(&prose))?;
paragraph.content.text("Native paragraph".to_owned());
```

This applies the source `[&_p:not(:last-child)]:mb-4` rule: a paragraph receives 16px bottom
margin only within that owner's actual native ancestry and when it has a following element
sibling. Ordinary and hidden siblings count, exactly as in the pinned browser source. Appending,
removing and reordering real dynamic children updates the result. Supplying a logical context
from an unrelated ancestor does not style the paragraph. A paragraph without a context has no
recipe margin. Reconfiguring replaces the recipe; a later explicit StyleExt margin declaration
remains authoritative even after topology changes.

Contexts are weak and window-local. Configuration rejects foreign/retired contexts before
replacing the current binding; equal numeric element IDs in different windows do not identify
the same owner. A cleanup Drop lease retires the source on node removal and on whole-window
context destruction, even if application code retains the source widget. An already-bound
paragraph clears the retired source's spacing on its next preparation. Resolution is cached by
native structural generation and source liveness, with changed-value publication only.

`src/prose/tests.rs` covers real sibling order, hidden/ordinary nodes, dynamic mutation, semantic
role, ancestry, explicit overrides, window isolation and retained-widget teardown. The official
browser harness checks the same hidden-sibling selector and captures paragraph/Input boxes;
`tools/compare_accordions.py` checks eight native paragraph boxes and two 16px paragraph/Input
gaps across light/dark Nova/Vega compositions. The example uses a lone Paragraph for simple
bodies and a Paragraph + actual Input for editable bodies, without an implementation-only empty
slot or a hand-authored margin. Official Taffy is unchanged.

## Native text anchors

`TextLink` accepts text, an optional destination, an optional accessible-name override and a host
navigation callback. A destination and handler are supplied together; neither makes an anchor
placeholder. An empty destination is still a real link. The host resolves/routes the supplied
string; the library does not invent a browser base URL. Reconfiguration preserves the native node.
A failed/foreign/retired configuration is rejected before retiring the current callback sources.

With a real ancestor prose context, links and placeholders receive the source underline (3px
baseline offset, 1px stroke for the reference 14px text) and hover foreground. Idle foreground,
family, size and line height remain inherited. Actual ancestry is cached by structural generation
and context liveness. Hover changes only text paint; it does not reshape text or recreate content.
Typography and route state live separately from the source skin. The visible label supplies the
native accessible name unless explicitly overridden. A navigable anchor has Link role and its
own URL; a placeholder publishes ordinary static text without Tab focus or native activation.

Only Enter activates a link; Space does not. Pointer and native/programmatic activation use the
same host handler and propagate errors. The native auto-focus cue uses a device-fitted 2px stroke
around the source 1px offset path, while layout/Text remain fractional. A failed-first actual
pixel comparison caught an incorrectly thin, antialiased 1px cue. The fix changes the cue paint
policy, not Taffy coordinates or the link's measured box. Old configuration callbacks carry an
owned retirement guard and cannot navigate after replacement/removal/window teardown.

`reference/prose-links.tsx` composes the pinned official Accordion and Button with native browser
anchors, including a non-navigable placeholder and descender-heavy text. Browser and native
scenarios verify Enter/Space, Tab skipping, href/placeholder changes without remounting and a
fresh local counter after Accordion close/reopen. `compare_prose_links.py` compares 28 actual
boxes, 16 underline bars, hover colors and the source auto-focus bands across light/dark Nova/Vega.
The default-name regression failed first: raw native Text does not imply browser name-from-content.
The component now publishes its name explicitly; the scene's output also declares its native Status.

This helper covers text-labelled anchors. Rich inline anchor-child composition and complete
four-part/polymorphic Accordion acceptance remain unverified. Neither this helper nor the
paragraph checkpoint alone completes the registry or permits retiring the App's old library.
