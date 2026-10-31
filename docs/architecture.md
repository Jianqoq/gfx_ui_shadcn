# Native architecture

Dependency direction: consumers -> gfx_ui_shadcn -> gfx_ui. No gfx_components dependency or wrapper.
Official Base source owns anatomy and semantics; official style CSS owns dimensions, visual states,
spacing and typography. Theme tokens and style metrics are separate from interaction controllers.
Components retain their gfx_ui nodes across state changes. Hover/focus must not remount content.
Bindings initialize immediately, retire old sources on replacement and end with the owning node.
Semantic activation unifies pointer, keyboard and accessibility. Disabled state changes interaction,
opacity and focus together. Visibility hides absent parts from layout and semantic traversal.

Native style defaults must match upstream/config.ts, not the first item in a style list.
App migration and retirement of its old library must preserve domain-specific chart behavior and
saved application data; existing App dependencies remain until their native replacement is ready.
