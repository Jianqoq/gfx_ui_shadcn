# Native data attributes

`data::DataAttributes<W>` aliases W's existing native root without an extra layout node.
`Attributes::with("size", "xs")` represents data-size=xs; keys are unprefixed.
Configure with `State<Attributes>` to retain live publications.

Providers on one physical node have stable construction priority. Outer aliases override only
keys they supply. Absence falls through; an empty string remains explicit. Reconfiguration does
not promote an inner provider. Parts emit only actual source attributes: Button emits its slot
without inferring size/variant attributes from Rust properties.

This is structural metadata, not HTML serialization or a CSS/browser runtime. Actual retained
ancestry and native variant classes still determine translated selectors. Item's group/description
rules consume metadata; Media icon/image rules follow the actual variant source. Card uses
effective slot values for descendant selectors and its effective size for spacing and title style.
The shared attribute matcher filters retired and source-absent nodes and honors the same alias
priority as single-node reads. Cached families can find authored slots without scanning unrelated
layout subtrees.

Registration/configuration validate window and candidate ownership before changing committed
observers. Generations reject notifications already copied from a replaced source. Rust Drop and
actual node/window retirement cancel observation and remove only that provider token. Old aliases
cannot erase newer providers. Changes wake the owner window; only families declaring attribute
selectors consume ordinary attribute changes. A separate source-presence epoch invalidates
all structural families when membership changes. Regression tests cover priorities, empty/absent
values, live replacement, rejected ownership, delayed notification, Drop and unaffected-family
cache reuse.

The adapter can supply metadata to arbitrary widgets. It does not automatically install every
contextual style on an otherwise unregistered raw widget. Broader host/style composition remains
an explicit full-port gate.

## Source render-null presence

A source part returning null is absent even when its native object is retained for later reuse.
Node-owned presence registrations model this separately from author visibility. False presence
suppresses the entire current logical subtree, including outer aliases on the same node and
caller data attributes. True presence restores ordinary provider priority. A visually hidden but
kept-mounted part remains present, matching a retained source DOM node.

Private readers receive the current validated BuildContext and query actual logical ancestry.
They neither cache parent paths nor infer membership from paint visibility; reparenting and foreign
window IDs therefore cannot expose stale attributes. Attribute and source-presence revisions are
separate: attribute-selector families observe both, and other structural families observe presence
only. Unmounted entries publish default facts instead of retaining facts from their previous mount.
Unchanged frames reuse prepared results; no full-tree or per-frame presence scan is installed.

Native assembly hosts contribute their source children in logical order and have no element
identity of their own. A literal `TextNode` is a leaf of this kind. A regular attribute
provider on the same native node makes it an authored element, even with an empty attribute
set. Source child edges skip absent subtrees and flatten assembly hosts while retaining
CSS-hidden elements. Native layout continues to use the real retained tree.

This fixes the root cause of absent ScrollBar aliases still participating in translated selectors
and non-attribute family caches retaining old membership. Regressions cover alias priority,
reparenting, retirement, cross-window reads, kept-mounted hiding and ordinary-attribute cache reuse.
