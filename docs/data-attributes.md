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
rules consume metadata; Media icon/image rules follow the actual variant source.

Registration/configuration validate window and candidate ownership before changing committed
observers. Generations reject notifications already copied from a replaced source. Rust Drop and
actual node/window retirement cancel observation and remove only that provider token. Old aliases
cannot erase newer providers. Changes wake the owner window; only families declaring attribute
selectors consume the shared metadata epoch. Regression tests cover priorities, empty/absent
values, live replacement, rejected ownership, delayed notification, Drop and unaffected-family
cache reuse.

The adapter can supply metadata to arbitrary widgets. It does not automatically install every
contextual style on an otherwise unregistered raw widget. Broader host/style composition remains
an explicit full-port gate.
