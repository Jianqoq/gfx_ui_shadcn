# Native context ownership

A native ElementId is local to its layout tree. Equal IDs in two windows do not identify
the same widget. Checking only that an ID exists in the supplied BuildContext can silently
register callbacks, structural attributes or redraw ownership against another live widget.

Direction and Tooltip share the typed scoped registry. Its first registration now checks
BuildContext::validate_widget_owner before creating or looking up that window's registry.
The structural data provider and shared controller lifetime Owner use the same guard.
Later retained operations continue validating their stored LayoutTreeScope and lifetime.

This fixes the registration root cause, rather than detecting a poisoned context after
resources were installed. No extra wrapper, platform UI, per-frame scan or animation exists.
The pointer-identity check and native liveness/candidate validation run at registration.

Four failed-first component regressions create independent native build contexts with colliding numeric
IDs. They cover provider registration into an existing registry, a reading seeding a fresh
registry, structural data and the shared controller lifetime lease. Rejection preserves the
accepted context and later correct local registration. SDK tests cover cross-window collision,
retained owners after removal, pure validation and root aliases.

The published component goal remains the complete pinned 64-entry registry. These ownership
regressions do not assert complete component, platform accessibility or text-raster fidelity.

## Final Git validation

Renderer ae3bc25dac9462182c1ce4f672f3e9c0a9a7f55f supplies the reference-based guard.
The component candidate pins that exact published revision, without a local path override.
Tileink 2ac9c89f, Motion ed9807a0 and official Taffy/Cosmic Text stay unchanged.

The final component/CLI combination passes 1,331 Release tests in 127 suites, with five original
ignores. The source-installed independent project compiles and runs. Documentation tests (zero
cases), formatting, strict all-target workspace Release Clippy and 53 tool tests pass.
The SDK passes 2,187 Release tests in 41 suites (three original ignores), four documentation
tests (one original ignore), its native backend acceptance, formatting and strict Release Clippy.

Eight fresh OS windows cover four Direction and four Card form profiles. Direction retains
120 source/native boxes within 0.002930px and all 16 keyboard transitions. Card retains
52 states, 156 Label relationships and 572 control/part boxes within 0.009766px, including
editing, checkbox/switch activation, disabled actions, focus, theme/size changes and stable owners.
These actual windows are distinct from the headless colliding-ID regression contexts.

[The source/executable report](screenshots/context-ownership-native.json) binds the exact Git
graph, 1,950 final component inputs, 800 SDK inputs, native binaries, captures and log hashes.
Historical screenshots/reports retain their bytes. The separate optical-size gate remains open;
the 224px native / 210px browser title is not repaired by this ownership change.

App adoption remains HOLD. The full registry remains 64 entries with five fully verified.
