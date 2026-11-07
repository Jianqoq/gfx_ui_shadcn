# gfx_ui_shadcn

An independent native Rust translation of shadcn/ui's Base UI component registry, using gfx_ui
primitives directly. It does not depend on gfx_components. The upstream MIT notice and Base UI MIT notice (`assets/MIT-Base-UI.txt`) are retained; bundled Lucide-derived vectors retain their ISC notice in `assets/ISC-Lucide.txt`.

The source version and complete component inventory are pinned in `upstream/manifest.json`.
The default visual system follows official `DEFAULT_CONFIG`: Base UI + Nova + Neutral + Inter.
Vega is a separate visual style, not a synonym for Base UI or the current official default.

## Status

Port in progress. All 64 upstream component files are inventoried. An entry is complete only after
native implementation, semantic/edge tests and real rendered/interaction review. An upstream source
copy is reference material, not a native implementation. See [parity](docs/parity.md).

## Install component source

```shell
cargo install --git https://github.com/Jianqoq/gfx_ui_shadcn.git --locked cargo-gfx-ui-shadcn
cargo gfx-ui-shadcn add button card dialog
```

This copies native component source, assets and necessary dependencies into your own Rust
project. `init`, `list`, custom namespaces, workspace selection and safe source-conflict handling
are described in [Source installer](docs/source-installer.md). Only existing native implementations
are installable; their remaining parity status stays explicit.

## Local development

gfx_ui is pinned to a Git commit, so no sibling checkout is required. Enable the platform backend (`--features dx12` on Windows,
`--features metal` on macOS). Release tests are required. Run `python tools/audit.py` to inspect
the upstream inventory; `--complete` additionally enforces the full-port completion gate.

For Windows DX12 checks, set `TILEINK_NATIVE_DXC_PATH` to the absolute path of your installed
DXC compiler (or install it in Tileink's standard user cache). The source-installer acceptance
compiles an independent consumer in an isolated target directory, so it cannot rely on a DXC
binary discovered only through this project's target directory. Keep the compiler environment
consistent across builds, Clippy and tests to avoid unnecessary dependency recompilation.



The current [Dialog checkpoint](docs/dialog.md) includes real native Root/Trigger/Close factories
and teardown; examples/dialogs.rs runs the actual interaction acceptance. Remaining component and
parity gates are tracked explicitly, and the library is not yet a complete App replacement.

## Native body text

For arbitrary native content, provide theme font/foreground at the application or themed
surface root, equivalent to the reference app's font/color context:

```rust
theme.provide_text_style(ctx, root.id())?;
```

Native Text descendants inherit Inter and reactive foreground while retaining surrounding font
size, line height and weight. Component recipes use a separate default layer; authored same-owner
fields override just the supplied properties and survive reconfiguration. Explicit child setters
retain priority. [Authored native text styles](docs/text-style.md) includes a runnable example.
Accordion Content supplies its own 14px/20px text-sm metrics while preserving inherited foreground. Dynamic children receive current defaults
when they mount; changing a theme updates retained text without recreating their local state.


Use `prose::Paragraph` for native paragraph structure. Within Accordion Content,
`panel.context().prose()?` supplies actual descendant spacing through
`paragraph.configure(ctx, Some(&prose))?`. No manually authored 16px spacer is required;
ordinary/hidden siblings and explicit child margins retain their source semantics.
Use `prose::TextLink` with the same weak context for text anchors, with host-owned navigation,
Enter-only activation and non-navigable placeholders. Typography remains inherited. See
[native prose](docs/prose.md) for actual browser/native evidence and remaining composition gaps.


[Card composition](docs/card.md) now uses seven independent native parts, arbitrary retained
children and actual structural inheritance. Run `examples/cards.rs` for the native light/dark
acceptance scene. Card and the full port remain in progress; the new scene is not an App migration.

Empty's six independent native parts and honest default-font/layout evidence: [Empty](docs/empty.md).

The unstyled Collapsible primitive and its native/browser interaction evidence: [Collapsible](docs/collapsible.md).

Native Sheet and shared modal behavior, including actual edge/breakpoint evidence: [Sheet](docs/sheet.md).

Native Drawer with directional swipes, snap points and nested portals. [Drawer](docs/drawer.md)

Native responsive Sidebar, with retained desktop menus and a mobile Sheet. [Sidebar](docs/sidebar.md)

Native multi-step Questionnaire, with retained drafts and keyboard navigation. [Questionnaire](docs/questionnaire.md)

Native Toast notifications, a retained stack and a provider-local manager. [Toast](docs/toast.md)

Native Sonner notifications with multiple placements, a retained history and a window hotkey. [Sonner](docs/sonner.md)

Native Chart composition, with grouped and stacked bars, lines, areas, pies, radar, and radial bars. [Chart](docs/chart.md)

Application-owned Button styles can override colors and layout through a Rust type, with independent live paint and geometry dependencies. [Custom Button styles](docs/button-style.md)

A root-owned native document automatically shares ordinary Text ranges across components,
while preserving editor and command ownership. [Document selection](docs/document-selection.md)

Native AlertDialog confirmation policies and responsive parts: [Alert Dialog](docs/alert-dialog.md).

Root-cause fixes and actual comparison images for native UI text: [Text clarity](docs/text-clarity.md).


Native typed Tabs and actual official-browser interaction/layout evidence: [Tabs](docs/tabs.md).

Native Label/FieldLabel host typography, arbitrary descendants and actual parent-color evidence:
[Labels](docs/label.md).


Native Bubble parts and independent source evidence: [Bubble](docs/bubble.md).


Native Tooltip Root/Provider/Trigger/Content, shared anchored geometry and remaining fidelity gates: [Tooltip](docs/tooltip.md).

Native link-triggered previews, timed focus/hover and retained content: [Hover Card](docs/hover-card.md).

[Native Table formatting and parity](docs/table.md) documents all eight new parts and remaining gates.

Native image/fallback lifetimes, grouped avatars and real blend-border evidence: [Avatar](docs/avatar.md).

Select typed controllers, all ten current native parts and explicit popup gates: [Select](docs/select.md).

Shared explicit native form ownership, mixed-control submission/reset and official browser evidence: [Forms](docs/forms.md).

Independent native Item parts, metadata selectors, ready images and their actual comparison gates:
[Item](docs/item.md) and [data attributes](docs/data-attributes.md).

Native HTML select selectedness, native parts and explicit remaining fidelity gates:
[Native Select](docs/native-select.md). This is separate from the Base UI composite Select.

Native typed Scroll Area, overlay ScrollBar parts and actual browser/native acceptance: [Scroll Area](docs/scroll-area.md).

[Marker](docs/marker.md) has three native composable parts and its variant recipe, including true
generated separator boxes, inherited content typography and direct-child link styling. Its actual
Nova/Vega light/dark geometry and pointer/Space acceptance is recorded; full parity remains open.

[Combobox](docs/combobox.md) now has native counterparts for all sixteen pinned exports,
including standalone Trigger, retained chip rows, collections and weak geometry references.
The Trigger has actual Source/native focus, keyboard, callback and layout acceptance; full
component parity, forms, unrestricted composition, motion and platform assistive actions remain open.


[Attachment](docs/attachment.md) has all nine independent native parts and a Source/native
layout and activation acceptance scene. Dashed idle borders, title shimmer and scroll snap/fade
remain unverified implementation work; Attachment and the full port remain in progress.

[Calendar](docs/calendar.md) covers native date selection, month navigation and browser comparison.
