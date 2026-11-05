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

Run cargo test --release, cargo fmt --check and cargo clippy --release --all-targets -- -D warnings.
Document new invariants and root causes. Do not commit temporary probes or placeholder implementations.
Do not mark the full port complete until tools/audit.py --complete passes after manual fidelity review.
