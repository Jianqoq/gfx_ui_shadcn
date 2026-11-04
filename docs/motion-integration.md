# Native component motion integration

The shadcn port owns component semantics and pinned CSS motion parameters. It does not
read or use the retired gfx_components implementation. The independent Motion work owns
`gfx_motion`, Core animation execution and frame integration. No Core source files are
currently being modified by the Slider acceptance work.

The dependency direction can remain `gfx_ui -> gfx_motion`; the independent motion crate
must not depend on UI or OS types. A `Motion<W>` adapter belongs in the UI layer. Do not
introduce a `#[motion]` attribute. Native nodes retain identity and window-local ownership.
The private port currently pins published Core `d4f4d4348326eab77979ac11657c86c8a600a8d7`;
new APIs require a published commit before updating that ordinary Git dependency.

Required integration semantics:

- One window frame clock, shared across components and paint; no per-component timers.
- Numeric, color, ring and shadow interpolation. Preserve Core/Tileink color composition
  and text sampling; do not introduce additional smoothing or offscreen text resampling.
- Exact pinned duration/easing parameters, including 150ms `cubic-bezier(.4,0,.2,1)` for
  Slider color/shadow transitions. Interrupted transitions start from the displayed value.
- Instant mode and global reduced-motion policy; cancellation on reconfiguration, unmount
  and window retirement. Copied stale callbacks must not wake or mutate retired owners.
- Paint-only transitions must not dirty layout, reconstruct nodes or reload source data.
- Completion must participate in native automation's idle barrier so reference captures
  wait for actual presented completion rather than arbitrary delays.

Slider currently uses existing `DynChildren.foreground_children` for planned paint/hit
stacking. That API preserves layout, semantic and Tab order and requires no Core change.
Its source of truth is actual official source captures, including nested-input focus
behavior; do not add a keyboard ring absent from the pinned wrapper's actual rendering.

The port uses `G:/Code/northstar-trading-app/target` for Cargo acceptance. Concurrent
Motion builds should use a separate target directory to avoid shared Cargo artifact locks.
