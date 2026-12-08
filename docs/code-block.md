# Code Block

The pinned Base Code Block has native Root, Header, Title, Actions, CopyButton, Content,
Line, and Footer parts. Content accepts either a string or authored lines with styled spans.
The pinned component delegates syntax colors to the caller. A syntax highlighter can supply
`CodeBlockSpan` values without changing selection or clipboard content.

```rust
use gfx_ui_shadcn::code_block::{
    CodeBlock, CodeBlockContent, CodeBlockContentOptions, CodeBlockContentState,
    CodeBlockLine, CodeBlockLineVariant, CodeBlockState,
};
use gfx_ui_shadcn::{gfx_ui::build::{BuildContext, Widget}, theme::Theme};

fn example(ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<Box<CodeBlock>> {
    let mut block = CodeBlock::build(ctx)?;
    block.configure(ctx, theme, &CodeBlockState::default())?;
    let theme = theme.clone();
    let state = CodeBlockContentState::new(
        vec![
            CodeBlockLine::new("fn main() {"),
            CodeBlockLine::new("    run();").with_variant(CodeBlockLineVariant::Added),
            CodeBlockLine::new("}"),
        ],
        CodeBlockContentOptions { line_numbers: true, start_line: 98, ..Default::default() },
    );
    block.root.handle().push_with::<CodeBlockContent, _>(move |body, ctx| {
        body.configure(ctx, &theme, &state, "Rust source")
    })?;
    Ok(block)
}
```

Use `cargo gfx-ui-shadcn add code-block` to copy the component source and dependencies.
`examples/code_block.rs` includes the header, footer, Copy button, and Wrap action.
For custom buttons inside `CodeBlockActions`, pass its `button_style` to
`Button::configure_with_style` to inherit the action area's foreground and floating surface.

## Native behavior

- One native text buffer owns selection, styling and wrapping. A line's number and diff marker
  are outside the selectable and accessible text. Wrapped fragments share one source line
  number. Empty source lines retain their logical boundaries.
- A captured text drag scrolls in the 20 px belt at the content viewport's edge. The same
  native Motion driver that keeps edge drags alive reveals the small rect ahead of the pointer
  each frame. Once the viewport translation has been projected, Text recomputes the active
  selection end against the newly revealed glyphs. Previously only new pointer events updated
  the selection. In the top or bottom padding, hit testing keeps the pointer's column on the
  nearest text row, since the generic Text fallback would select a buffer endpoint. Reentry,
  release, capture cancellation, loss of focus, hiding, replacement
  of the source, and exhaustion of the scrollports stop the corresponding motion.
  [Chromium's viewport edge calculation](https://chromium.googlesource.com/chromium/src/+/3b57c0aaa01b5318ac3b44561620779cfe44a378/third_party/blink/renderer/core/layout/layout_box.cc#1787)
- During a nested selection drag, each scrollport consumes the movement needed to reveal the
  same pointer rectangle in its local frame. Outer `ScrollArea` viewports receive the
  rectangle translated by the distance already consumed by inner viewports. Previously the
  driver stopped as soon as the Code Block viewport ran out of travel. The viewport index
  uses committed native transforms, respects user-scroll eligibility, and stops at an
  independent native viewport such as a portal. Once ancestor scrolling moves the pointer
  beyond the Code Block, the selection can reach the source boundary.
  [Chromium's ancestor reveal](https://chromium.googlesource.com/chromium/src/+/d80340771321ba42a504c4998aad693199f8554c/third_party/blink/renderer/core/scroll/scroll_into_view_util.cc)
- The preformatted viewport accepts keyboard focus by default, including without overflow.
  Floating actions reveal on hover or focus within. A caller with a coarse-pointer surface can
  opt into the always-visible behavior. After the first committed layout, opacity changes
  use native Motion. Direct actions stay above the code for painting and hit testing
  while retaining their authored Tab order.
- Thin scrollbar gutters participate in layout only while content overflows. Reset the previous
  gutters on source or wrap changes before measuring the new content. This prevents two stale
  gutters from sustaining each other's overflow. The scroll fade uses a composited alpha mask
  driven by the actual offset and distance to each edge.
- Thin scrollbar buttons and track presses now retain the part that started the press. A press
  used to scroll one step and then ignore subsequent pointer activity outside thumb drags.
  After the 250 ms hold delay, a native Motion binding scrolls toward the axis boundary or the
  point where the painted thumb reaches the pointer. Leaving the pressed part pauses the
  movement. Returning resumes in the original direction. The initial step uses the browser's
  100–200 ms distance-dependent easing and can finish after release, which stops repeat.
  The previous input handler committed the first step immediately, with no way to preserve it
  independently of the hold. Motion now owns both phases. Capture cancellation, hiding and
  reconfiguration stop both. Rapid clicks accumulate at the pending destination and retarget
  from the visible position and signed velocity published by Motion. Previously each click
  reset the curve to zero velocity. The new curve keeps the previous tangent and limits the
  duration of a same-direction retarget close to its endpoint. A reverse click can continue
  in the original direction briefly before turning. A press that reaches the same pending
  destination at the scroll limit preserves the current curve.
  Shift-click on the track centers the thumb under the pointer and
  uses the same captured drag path as a direct thumb press. Shift on an arrow button performs
  one eased step.
  [Chromium scrollbar controller](https://chromium.googlesource.com/chromium/src/+/HEAD/cc/input/scrollbar_controller.cc)
  [Chromium pixel scroll timing](https://chromium.googlesource.com/chromium/src/+/HEAD/cc/animation/scroll_offset_animation_curve.cc)
- Windows thin-thumb dragging uses the painted travel and a cross-axis gutter extending
  eight rail widths on each side of the track. The previous drag path discarded that
  axis, keeping the scrolled position indefinitely. Moving beyond the gutter restores
  the pre-press offset, including the offset before a Shift jump. Moving back while
  held reapplies the drag relative to its original anchor. Releasing outside keeps
  the restored position. When scroll extent or painted thumb travel changes during a
  drag, the next move establishes a new anchor at the visible offset. The snap origin
  survives reflow. Ordinary Scroll Area thumbs use their source-specific mapping.
  [Chromium scrollbar controller](https://chromium.googlesource.com/chromium/src/+/HEAD/cc/input/scrollbar_controller.cc#189)
- Copy writes the current supplied value. Its successful acknowledgement changes the native
  accessible name and icon for two seconds. Repeated activations during that interval keep the
  original expiry. The owner-scoped expiry also clears the independent polite announcement.
  The announcement is a semantic sibling of the button without layout or hit-test participation.
  The prior button name alone could not announce clipboard success politely, especially when the
  caller supplied a fixed accessible name. The same acknowledgement drives both regions. At
  expiry the native status clears its label so Windows does not publish an empty announcement.
  Use `copy.button.root` for metadata or styling on the interactive button itself.

Code content and KbdGroup now resolve the same pinned UI mono named fallback stack from
loaded fonts. Selection runs during configuration. This replaces the duplicate Windows-only
Consolas constant and the unrelated generic fallback on other platforms, without metric,
spacing, shaping or scroll offsets.

## Readable code in Windows UI Automation

Painted text had no native text metadata. A screen reader could find the
named, focusable viewport and the Copy button, but the source and title
appeared as unnamed groups and passive footer text was absent. The source
and title now publish Windows Text controls. The source uses the same
pre-wrap logical text as selection, so styling, soft wraps, line numbers
and diff markers leave the published text unchanged. Replacing or clearing
the source updates that text on the same node. The footer publishes its
passive text through its own naming scope and retains authored semantic
roles and actions. [Windows UI Automation Text control](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-supporttextcontroltype)

The [UI Automation receipt](code-block-uia.json) matches readable content in
24 Chromium and native Windows scenes, including numbered, styled, RTL
and empty samples in both styles and themes. It also verifies the Windows
viewport name, keyboard focus eligibility and Copy's InvokePattern. The
capture reads the exposed properties without invoking Copy.

```powershell
node reference/capture-code-block.mjs
cargo build --release --locked --example code_block --features dx12
pwsh -NoProfile -File tools/capture_code_block_uia.ps1 -Executable target/release/examples/code_block.exe
```

## Browser comparison

```powershell
node reference/capture-code-block.mjs
cargo build --release --locked --example code_block --features dx12
$env:SHADCN_CAPTURE = '1'
foreach ($style in @('nova', 'vega')) {
    $env:SHADCN_STYLE = $style
    foreach ($mode in @('light', 'dark')) {
        $env:SHADCN_MODE = $mode
        foreach ($case in @('plain', 'sectioned', 'diff', 'vertical', 'rtl', 'empty')) {
            $env:SHADCN_CASE = $case
            & target/release/examples/code_block.exe
            if ($LASTEXITCODE -ne 0) { throw 'Code Block capture failed' }
        }
    }
}
python tools/compare_code_block.py
```

The fixtures check both styles and themes, horizontal and vertical overflow, footer spacing,
explicit diff lines, wrapped markers, selected text, keyboard scrolling, and RTL chrome with LTR
code. Set `SHADCN_TEST_CLIPBOARD=1` for both captures to include Copy acknowledgement and expiry.
The browser uses an isolated in-page clipboard for that scenario. The native opt-in case writes
to the system clipboard and restores its prior text, so use it with a text-only clipboard.
The earlier 24-scene, 50-state comparison included Copy. Its maximum measured
layout difference was 0.007812 px. The maximum scroll difference was 0.5 px from CSSOM
integer rounding. [Recorded comparison](code-block-native.json)

SDK `99dbb6b8776418bef8e82731a4f3b1bdb7f00515` is independently rechecked in
[the current native report](code-block-native-current.json): 24 freshly executed scenes /
48 states, 292 bounds and 40 screenshot pairs. Maximum geometry difference is 0.007812px,
scroll difference 0.5px and sampled RGB difference one level. All captured native PNGs are
byte-identical to the retained native images; the report records their hashes and the new
executable/source identities. This run deliberately omits Copy acknowledgement and expiry
because the user's clipboard contains image/rich data; it does not overwrite that clipboard
or relabel the earlier 50-state report as new evidence. These are bounded checks, not full
Code Block parity.

The copy announcement was rechecked in 24 DX12 scenes and 48 states against the installed
browser component. All 292 bounds match within 0.007812 px, and 40 image pairs differ by at
most one level in the sampled RGB channels. Windows UI Automation reports a separate
non-focusable StatusBar with Polite live setting and an empty initial name. The browser's
in-page clipboard run observes the message on success and clears it at expiry. Native
semantic tests cover those transitions and an authored button name without writing to the
system clipboard.

### Drag selection comparison

Set `SHADCN_TEST_CODE_DRAG=1` for `node reference/capture-code-block.mjs` and for the DX12
example. Run the native capture with `SHADCN_CAPTURE=1` in the `plain` and `vertical` cases
across Nova and Vega in both color modes, then run `python tools/compare_code_block.py --drag`.
The fixture checks the continuous held edge, return to the center, selection at the scroll
limit, reverse motion and release while still scrolling. It captures intermediate offsets
without requiring two windows to present an identical number of frames between events.
The 8 DX12 scenes match all 64 Chromium observations of scrolling and stopping. The selected
source ranges are exact at the measured interior and terminal positions in both axes.

Set `SHADCN_TEST_CODE_NESTED=1` for the reference capture and the native example, then
use `python tools/compare_code_block.py --nested`. These scenes check a center drag at rest,
continued scrolling through the outer viewport, the selected source range, and release.
All eight DX12 and Chromium scenes reach both scroll limits and agree on the selected
source text at the center, both limits, and after release.

### Thin scrollbar comparison

Set `SHADCN_TEST_CODE_RAIL=1` for both the browser capture and the DX12 example. Run the
native example with `SHADCN_CAPTURE=1` for `plain` and `vertical` across Nova and Vega in
both color modes, then run `python tools/compare_code_block.py --rail`. The scenarios measure
an intermediate offset and the completed 40 px step after a short press, sustained hold,
leave/reentry, release, track repeat through the thumb's arrival, Shift-click with continued
drag, and the single step on a Shift-held arrow. The native capture checks the thumb edge
for repeat and the thumb center for Shift-click within one physical pixel of the pointer
at the fixture scale. Platform thumb geometry affects the final positions as a share of
the full scroll range. The eight paired DX12 and Chromium scenes measured maximum
differences of 3.92% for the held track stop and 0.34% for the Shift jump. The 24 layout
and eight selection-drag comparisons passed as well.

All eight Windows DX12 and Chromium cases also passed the checks on both sides of
the snap threshold, live reentry, release outside the gutter, and snap-back to the
pre-jump offset after a Shift drag. The unit checks cover both cross-axis directions,
raw RTL offsets and a geometry change during capture.

The rapid-click fixtures check that two forward presses reach 80 px and a reverse press
while moving first overshoots its interruption offset and then returns to the origin.
Deterministic native tests seek the old and new curves to verify velocity transfer and
the same-direction duration limit. The window comparison observes the turn and settled
offset from each window's own frame times.

The velocity trigger is provided by renderer `6acfda46270312a14bdee6475079b44d3408146b`
and Motion `395d744485fa5b99e21445f72d6b216a8b11e9c6`. The component reads the last
committed numeric sample through the same owner-scoped binding that plays the step.

## Windows desktop acceptance

The accepted build uses renderer `7a05e7fa86c0eacf054d11e74240ac7edfcfe6f6`.
The current DX12 run matches 48 layout and interaction states across 24
scenes, with 292 bounds and 40 image pairs. Maximum geometry and scroll
differences are 0.007812 px and 0.5 px. The sampled RGB maximum is one
channel level. The eight drag scenes match 64 browser states, eight
nested scenes match the selected source text through both scroll limits,
and eight scrollbar scenes pass easing, hold, Shift-click and snap-back.
The maximum normalized differences for the track stop and Shift jump
are 3.92% and 0.34% respectively.

The current Chromium clipboard run covers 50 states using a page-local
clipboard. The retained Windows clipboard comparison and native
acknowledgement regression cover the write and live region lifecycle.
The current [Windows UI Automation receipt](code-block-uia.json) uses
read-only inspection and covers each scene's exposed source and controls.

Separate fidelity work remains for automatic coarse-pointer detection,
thumb behavior on other systems, and nested scrolling through external
scroll container implementations. Native accessibility exposes readable
static text. The Windows TextPattern range API and other platform
accessibility providers are outside this receipt.

![Native Nova diff lines after wrapping](screenshots/native-code-block-nova-light-diff-wrapped.png)
