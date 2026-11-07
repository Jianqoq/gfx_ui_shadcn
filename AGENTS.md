# gfx_ui_shadcn

Implement the complete pinned shadcn/ui Base registry, directly on gfx_ui primitives.
Do not read, copy, wrap, depend on, or use gfx_components as a reference implementation.
The authoritative source is upstream/manifest.json and its hash-verified official source snapshot.
Default: Base UI, Nova, Neutral, Inter. Preserve component parts, variants, semantics and behavior.
Use independent native Rust APIs; do not add a browser runtime or ship React as the implementation.
Use official Taffy dependencies only. Do not vendor, patch or maintain a Taffy fork.
Known upstream layout differences are accepted; document them without component-local compensation.

Keep status honest: source snapshots and recipe data alone are not implemented components.
Every entry needs working native parts, semantic/edge tests and native visual/interaction evidence.
Route all animation execution through gfx_ui::motion / gfx_motion. Do not introduce component
animation clocks, independent samplers, legacy easing aliases or compatibility engines.
Preserve authored CSS timing and explicit color-space policy; see docs/motion-integration.md.

Coordinate published shadcn/renderer updates with the user-authorized active App chat.
The App uses the Git crate directly for ordinary components; source copying is reserved for explicitly
chosen fully custom components. Keep the source-install CLI for that separate use case.
Send exact verified revision pairs, material API/behavior changes, release results and limitations;
await the App's accepted pair and integration result. Preserve concurrent work in isolated checkouts,
and use independent build targets while both chats validate. See docs/dependency-coordination.md.

Run cargo test --release, cargo fmt --check and cargo clippy --release --all-targets -- -D warnings.
Document new invariants and root causes. Do not commit temporary probes or placeholder implementations.
Do not mark the full port complete until tools/audit.py --complete passes after manual fidelity review.
