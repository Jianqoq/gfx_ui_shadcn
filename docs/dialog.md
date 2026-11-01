# Dialog

Seven native visual exports are available from `gfx_ui_shadcn::dialog`: `DialogContent`,
`DialogPortal`, `DialogOverlay`, `DialogHeader`, `DialogFooter`, `DialogTitle`, and
`DialogDescription`. The public `Dialog`, `DialogTrigger`, and `DialogClose` parts and their
Root lifecycle are not implemented yet. This is not a complete usable modal controller.

`DialogContent::configure` accepts theme, optional close-button visibility, label/description IDs,
and optional external viewport/progress cells. Progress affects paint opacity and centered scale,
not layout. `body()` returns a native dynamic child host. Portal keeps normal ownership while
painting and hit-testing in window coordinates. Explicit sources release old observers when
replaced. Footer likewise accepts a logical viewport override and optional generated Close button.
Callbacks currently belong to the caller; the visual parts do not dismiss themselves.

`examples/dialog_parts.rs` is a real window fixture that fixes content open, with a title,
description, editable input and action footer. Its explicit focus request is fixture setup, not
an implemented Root contract. Run with `SHADCN_CAPTURE=1`, optional `SHADCN_STYLE=vega`,
`SHADCN_MODE=dark`, and `SHADCN_NARROW=1` to verify the eight reference cases. Its finite focus
transition is settled before capture; the intentionally infinite caret animation prevents a global
idle wait. Browser/native evidence lives in `docs/screenshots`; run
`node reference/compare-dialogs.mjs` to check all corresponding positions and dimensions.

Required remaining behavior includes controlled/managed open state, cancelable and reentrant
transactions, native trigger/close composition, nested scopes, mode-specific background isolation,
initial/final focus policies, factory mounting/unmounting, source enter/exit timing, outside/Escape
and imperative actions, and completion callbacks. These remain in scope before Dialog is verified.
