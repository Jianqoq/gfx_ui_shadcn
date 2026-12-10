# Command and CommandDialog

Command uses retained gfx_ui widgets for all nine exports in the pinned Base wrapper. The
command root owns search policy and highlight. The input owns text editing and IME. Item
activation calls the row's on-select handler. Moving the pointer or navigating with keys
changes the highlight without running the handler.

Install the owned Rust source with the same Cargo subcommand as the other components.

```powershell
cargo gfx-ui-shadcn add command
```

Create a CommandState and configure Command before its children. Pass its context to
CommandInput, CommandList and the row parts. CommandItemProps accepts an explicit value,
keywords, disabled and checked sources, an optional leading SVG and an on-select callback.
The label supplies the default value. The typed item body can contain a CommandShortcut
or caller-owned widgets. CommandDialog accepts the same command body through its factory
and uses DialogState and DialogTrigger for opening and dismissal.

```rust
let state = CommandState::default();
let mut command = Command::<DynChildren>::build(ctx)?;
command.configure(
    ctx, &theme, &state,
    CommandProps { label: "Actions", ..Default::default() },
    CommandEvents::default(),
)?;
let context = command.context();
command.body_mut().handle().push_with::<CommandList, _>(move |list, ctx| {
    list.configure(ctx, &theme, &context, "Suggestions")?;
    list.body_mut().handle().push_with::<CommandItem, _>(move |item, ctx| {
        item.configure(ctx, &theme, &context, CommandItemProps {
            value: Some("new-note"),
            keywords: &["memo", "draft"],
            on_select: Some(Rc::new(|value| {
                println!("run {value}");
                Ok(())
            })),
            ..CommandItemProps::new("New note")
        })?;
        Ok(())
    }).map_err(anyhow::Error::from)?;
    Ok(())
})?;
```

## Native invariants

- The first automatic highlight waits for queued nested factories. Otherwise an ungrouped row
  can commit before the children of an earlier group and win the initial selection.
- Search ranks use the pinned cmdk default filter, including JavaScript whitespace, UTF-16
  indexing, case penalties, word breaks, transposition and keyword aliases. A custom filter
  can return its own score. A false should-filter source leaves the list under application
  control. Forced rows are rendered outside the tracked result count.
- Search changes publish a new collection using committed rows. Layout order and accessible
  child order share that collection. Pointer highlighting looks up a retained row without
  reranking or reconstructing items. Only a valid activation executes a command.
- A controlled selection callback reports internal highlight changes. A subsequent explicit
  publication to CommandState.value supersedes the internal highlight. A controlled input
  callback accepts the proposed text by writing CommandState.search. Keep these two sources
  separate when handling Enter.
- The search frame paints its translucent fill and border on separate native surfaces. This
  preserves the CSS overlap at the edge even when both layers use the same color and opacity.
- Input, group headings and items resolve the closest authored
  [layout direction](direction.md#authored-native-layout-direction) at their own roots. The
  search addon moves to inline start while its padding remains physical. In RTL the
  pinned physical left auto margins place the shortcut and indicator beside the label.
  An empty retained body contributes no extra gap, and a nested direction declaration
  affects only its own row. Direction changes preserve the editor and the option identities.
- List geometry retains the natural sizer with a 288 px viewport limit. The List owns keyboard
  fallback when the input lacks focus. It can reveal the selected option and its group heading
  with 4 px scroll padding. Wheel and accessibility scrolling use the shared Scroll Area.
- CommandDialog retains the shared modal scope and animation. The popup can mount before its
  queued editor. The dialog's default entry target holds focus until the editor exists.
  Transfer only while that same target owns focus. With no editor, the default target
  remains active. Explicit initial-focus settings continue through the Dialog API.

## Comparison

The browser harness runs the installed official wrapper with cmdk 1.1.1 from the
[pinned upstream lock](https://github.com/shadcn-ui/ui/blob/24a16429815cc4d691f38b49d0f4ffc11a9daef4/pnpm-lock.yaml).
Its development-only dependencies use an isolated lock and the cmdk MIT notice accompanies
the installed Rust source.

Install with npm ci --prefix reference/command-deps --legacy-peer-deps, then run
node reference/capture-command.mjs. Build with cargo build --release --locked --features dx12
--example command. Run the example with SHADCN_CAPTURE=1 and select SHADCN_STYLE,
SHADCN_MODE and SHADCN_CASE. Supported cases are inline, policy, scroll and dialog.
Run the executable with --verify-scores to check its native scorer against all 375
browser inputs. Run python tools/compare_command.py to compare the captured states.
The --freeze option archives the report and PNG pairs.

The 16-scene Windows DX12 and Chromium matrix compares 148 states, 2,286 bounds and 64
PNG captures. The largest measured geometry difference is 0.013672 logical pixels.
Sampled surface, border and highlight colors differ by at most one RGB channel level.
All 375 fuzzy scores match the browser's values.

The native accessibility target follows the current highlight immediately. The pinned cmdk
build can briefly retain the prior active-descendant ID or omit it after changing the search.
In the controlled filter-policy case it also leaves a 9 px offset from revealing the previous
forced item. Native reveal uses the newly highlighted row and resets to the top in that case.
The report records these differences separately from the measured layout bounds.
[Native and browser evidence](command-native.json)

## Windows desktop acceptance

Nova and Vega in light and dark passed the 16 DX12/browser scenarios above. Eight additional
native windows exercised 48 checkpoints through Windows UI Automation and actual Win32 touch.
The editor exposed its ComboBox name and projected focus to the selected option. CommandDialog
also passed Expand through its opener, automatic focus entry and Escape with focus restored to
the opener. SelectionItem invoked one enabled command and left the disabled command untouched.
ValuePattern search removed the previous option and updated focus without running another command.
A touch on the filtered row executed that command once.

The shared [Dialog trigger](dialog.md#trigger-accessibility) now advertises an actionable live
expansion state. Previously the Windows opener reported collapsed state, but Expand was dropped
before the activation handler. The semantic regression and the real window replay exercise the
same disclosure contract.

Build the Command example as above and run `pwsh -File tools/capture_command_uia.ps1 -Executable`
with the path to the Windows binary. The [UI Automation receipt](command-uia.json) records
window styles, action results, and the verified source and executable hashes.

## Inline layout direction

Wrap the palette or its ancestor in `LayoutDirectionProvider` to supply a fixed
or live direction. For a CommandDialog, supply `LayoutDirectionProvider` as the
typed Command body in its content factory. The provider belongs inside the modal
because authored layout direction follows the physical source tree. The browser reference
uses the official Command wrapper under a document `dir` change, which also reaches
its portal host. Setting the Profile row to `dir="ltr"` leaves the rest
of an RTL palette unchanged. The native regression checks the same layout transition
and verifies that inserting or removing inline body content updates only the needed
spacing. An RTL query that fits aligns to the start edge, and an overflowing query
can extend left of the viewport. The shared editor derives its scroll bounds from
the untransformed text box, including the negative extent on the left. Previously
the editor clamped its scroll position to zero or above and could only reveal
overflow on the right.

Run `cargo test --release --locked --features dx12 --test command_direction` for
the retained direction regression. Set `SHADCN_COMMAND_RTL=1` alongside the other
example options to open the RTL palette inline or in its modal.

Eight Windows DX12 runs compare Nova and Vega in both color modes, inline and in
the modal. The 92 captured states include filtering, row selection, opening and
dismissal, and dragging across overflowing query text. The checked horizontal
positions and widths differ from Chromium by at most 0.005066 logical pixels.
[Comparison receipt](screenshots/command-rtl-evidence.json) ·
[Native](screenshots/command-rtl-native.png) ·
[Chromium](screenshots/command-rtl-chromium.png)

## Remaining differences

The Windows desktop acceptance covers the pinned Nova and Vega recipes in light and dark.
Cross-platform text rasterization, complex bidirectional editing, nested or externally
wrapped item structures and the broader runtime contract remain open in the full parity audit.
The tested Ctrl+Left gesture from the end of an all-Latin RTL query leaves the
caret in place in both Chromium and the native editor. The viewport endpoint
test separately positions the caret at the logical start.
