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

Checkbox and Switch bind explicit checked, disabled, read-only and invalid cells. Checkbox mixed
state is a separate cell, matching Base UI rather than overwriting its underlying checked value.
Changes run one cancelable transaction for pointer, keyboard and native semantic activation.
Read-only/disabled state is checked before callbacks and before commit; callback errors never
commit the proposed value. Keyboard focus modality survives a disable/enable pair until real blur.

Native opacity requires a generated opacity scope; setting a Rect property alone does not fade
its children. Checkable controls use an opacity surface for body and glyph/thumb, with the outer
validation/focus ring outside that scope's bounded clip. Ring alpha includes disabled opacity.
Native acceptance checks both body pixels and pixels outside the disabled invalid control.

Progress computes one clamped reading shared by all its parts. None/non-finite values are
indeterminate and clear previous numeric semantics. Valid equal endpoints produce 0% and complete;
reversed or non-finite domains are rejected before retiring bindings. Extreme finite domains use
scaled differences to avoid arithmetic overflow. Default percent formatting rounds halves up and
uses tabular figures. The same state renders a 4px Nova track and 6px Vega track without remounting.

Browser references import the immutable official source files directly and pin the official Base UI
package version. Fixture layout, import aliases and icon selection are the only local adapters.
Every reference scene loads the same Inter asset as its native counterpart. Reference generated
CSS, node_modules and build outputs are ignored; the entire harness is excluded from the Cargo
package. Runtime components continue to depend only on Rust/gfx_ui, with no legacy component use.

Card separates its decorated root from a clipped content surface. Its one-pixel outer ring occupies
no layout space; Nova's footer border reserves one pixel before its padding. Rounded overflow is
clipped by the surface while the ring remains outside. This fixes the root cause of the initial
one-pixel content inset and footer misalignment found against the official browser fixture.

Checkbox explicitly uses Space-only semantic keyboard activation. Enter must not toggle its bound
value; form submission remains the form controller's responsibility. Switch keeps Enter+Space.
The same native and pinned Base UI 1.6.0 scenes assert the underlying mixed checkbox value, not
just aria-checked="mixed", because mixed accessibility text can conceal an incorrect toggle.
