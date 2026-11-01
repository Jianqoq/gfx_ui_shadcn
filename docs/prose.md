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

The generic link descendant recipe and native hyperlink interaction remain pending. This
paragraph checkpoint alone does not verify all Accordion parts or the complete registry.
