# gfx_ui_shadcn

An independent native Rust translation of shadcn/ui's Base UI component registry, using gfx_ui
primitives directly. It does not depend on gfx_components.

The source version and complete component inventory are pinned in `upstream/manifest.json`.
The default visual system follows official `DEFAULT_CONFIG`: Base UI + Nova + Neutral + Inter.
Vega is a separate visual style, not a synonym for Base UI or the current official default.

## Status

All 64 components in the pinned Base UI registry have native implementations and Windows desktop
acceptance evidence. The [registry inventory](docs/parity.md) tracks the 387 public exports.
Each component's acceptance record lists the tested interactions and visual comparisons.
New interaction cases can uncover gaps after acceptance. For example, opening a menu with a
click and [dragging to a command before releasing](docs/dropdown-menu.md#press-and-drag) need
separate checks. Touch, other platforms and pixel-level differences are documented per component.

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

gfx_ui is pinned to a Git commit, so no sibling checkout is required. Enable the platform backend
(`--features dx12` on Windows, `--features metal` on macOS). Run tests in Release mode.
`python tools/audit.py --complete` checks the pinned inventory, public exports and recorded
evidence.

For Windows DX12 checks, set `TILEINK_NATIVE_DXC_PATH` to the absolute path of your installed
DXC compiler (or install it in Tileink's standard user cache). The source-installer acceptance
compiles an independent consumer in an isolated target directory, so it cannot rely on a DXC
binary discovered only through this project's target directory. Keep the compiler environment
consistent across builds, Clippy and tests to avoid unnecessary dependency recompilation.



The [Dialog acceptance record](docs/dialog.md) covers native Root/Trigger/Close factories and
teardown. Run the `dialogs` example to exercise those interactions.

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


[Card](docs/card.md#windows-acceptance) covers seven independent parts in both sizes,
including retained children, media edges, form controls and portal boundaries.
Run `examples/cards.rs` for the native light and dark scenes.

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

[Marker](docs/marker.md) includes three composable parts and a variant recipe. Its Nova and
Vega comparisons cover generated separators, text and link styling, and pointer and Space input.

[Combobox](docs/combobox.md#windows-desktop-acceptance) has native counterparts for all sixteen
pinned exports. Windows checks cover single selection, chips, grid navigation, popup focus
and accessibility through UI Automation.

[Attachment](docs/attachment.md#current-windows-desktop-acceptance) covers all nine native
parts, including dashed idle borders, title shimmer, scroll snapping and edge fades.
The comparison records the remaining differences in corner and text rendering.

[Calendar](docs/calendar.md) covers native date selection, month navigation and browser comparison.

## Licensing and distribution

Original Rust contributions to the crate and CLI are dual-licensed under
[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Keep the [shadcn/ui notice](LICENSE)
and the third-party terms with redistributed material. These include Base UI and other
MIT notices, Lucide (ISC), Inter and its renamed optical faces (OFL), Chromium image
and [Decimal](licenses/chromium-decimal.txt) notices, and Unicode data terms.
The source installer copies the project licenses, the notices in `assets/*.txt` and
the files in [licenses](licenses) into the generated module.

[Dependency notices](licenses/rust-dependencies.txt) include the pinned SDK notices and
additional versions selected by this component workspace. The source installer has
[its own dependency notices](cli/THIRD_PARTY_NOTICES.txt). Use
`cargo gfx-ui-shadcn licenses` to print the terms for the executable and bundled sources.

After a pin or lockfile change,
run `cargo fetch --locked`, `python tools/dependency_notices.py` and
`python tools/dependency_notices.py --check` from the checkout. Application owners should
check the versions and assets in their own distribution.

The Cargo file list covers runtime code, data and licenses. Run tests and the source
installer from a Git checkout, which includes the upstream snapshots and browser
fixtures. The Git dependency on gfx_ui requires access to its private repository.
