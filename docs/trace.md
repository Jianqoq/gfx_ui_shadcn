# Trace

The pinned Trace has eight native parts. Use the source installer to copy them into a
consumer project.

```shell
cargo gfx-ui-shadcn add trace
```

A Trace can hold plain lines, links, actions, and disclosures. Each line can contain
a leading icon, a title, an optional trailing icon and a description such as a duration.
Use a live `StateCell<TraceStatus>` for a running task that can become idle or fail.

```rust
use gfx_ui_shadcn::{
    gfx_ui::{build::{BuildContext, Widget}, var::StateCell},
    theme::Theme,
    trace::{Trace, TraceDescription, TraceLine, TraceLineProps, TraceStatus, TraceTitle},
};

fn trace(ctx: &mut BuildContext, theme: &Theme) -> anyhow::Result<Box<Trace>> {
    let mut trace = Trace::build(ctx)?;
    trace.configure(ctx, theme)?;
    let status = StateCell::new(TraceStatus::Running);
    let theme = theme.clone();
    trace.root.handle().push_with::<TraceLine, _>(move |line, ctx| {
        line.configure(ctx, &theme, TraceLineProps {
            status_source: Some(&status),
            ..Default::default()
        })?;
        let title_theme = theme.clone();
        let host = line.root.handle();
        host.push_with::<TraceTitle, _>(move |title, ctx| {
            title.configure(ctx, &title_theme, "Reading workspace files".to_owned())
        }).map_err(anyhow::Error::new)?;
        host.push_with::<TraceDescription, _>(move |description, _| {
            description.configure(&theme, "1.7s".to_owned());
            Ok(())
        }).map_err(anyhow::Error::new)?;
        Ok(())
    })?;
    Ok(trace)
}
```

Use `TraceAction` as the link or button that owns focus, pointer and keyboard activation.
Set an accessible name and use `href` to publish a link's destination. The application's
activation handler decides how to open that destination. `DialogTrigger<TraceAction>`
and `SheetTrigger<TraceAction>` apply the trigger state to the same root. The shared
render contract lives outside the Dialog implementation so adding Trace alone installs
only its native dependencies.

Build a disclosure from `TraceCollapsible`, `TraceCollapsibleTrigger` and
`TraceCollapsibleContent`. The content factory can configure an arbitrary native widget,
including another Trace or a Code Block. CollapsibleState and CollapsibleEvents supply
default or controlled open state, vetoes, and native find-in-content reveal. The
caller-supplied DirectionProvider sets inline order and reverses the shimmer.

## Layout and animation invariants

- Keep descriptions and icons at their intrinsic width. A title truncates inside the
  remaining width. The physical 4 px negative left margin applies only to an icon
  with a preceding title in the same source parent.
- A status change updates paint and data attributes. Pending alpha applies to the whole
  line. Error color wins over hover. Descriptions retain independent muted color
  and tabular numerals. Icons are decorative in the native accessibility tree.
- Running shimmer belongs to a direct title. The glyph brush uses the pinned CSS
  stops and angle over one retained native Text. Its linear two-second Motion binding
  follows effective visibility and returns to the solid text color on reduced motion.
- Detail body height is measured at its real width while its outer viewport clips the
  current animated height. The initial open render and find reveal use natural height.
  Opening and closing use a 200 ms native transition and retarget from the currently
  displayed height. The body stays mounted throughout exit. After exit it unmounts
  or remains hidden according to the underlying Collapsible retention props.
  Once open, the viewport returns to auto height so content can resize immediately.

## Verification

```powershell
node reference/capture-trace.mjs
cargo build --release --locked --example trace --features dx12
$env:SHADCN_CAPTURE = '1'
foreach ($style in @('nova', 'vega')) {
    $env:SHADCN_STYLE = $style
    foreach ($mode in @('light', 'dark')) {
        $env:SHADCN_MODE = $mode
        foreach ($case in @('wide', 'narrow', 'rtl')) {
            $env:SHADCN_CASE = $case
            & target/release/examples/trace.exe
            if ($LASTEXITCODE -ne 0) { throw 'Trace capture failed' }
        }
    }
}
$env:SHADCN_STYLE = 'nova'
foreach ($mode in @('light', 'dark')) {
    $env:SHADCN_MODE = $mode
    foreach ($case in @('motion-ltr', 'motion-rtl')) {
        $env:SHADCN_CASE = $case
        & target/release/examples/trace.exe
        if ($LASTEXITCODE -ne 0) { throw 'Trace motion capture failed' }
    }
}
python tools/compare_trace.py
```

The Windows DX12 and Chromium comparison covers Nova and Vega in both themes, across
wide, narrow and RTL layouts. The 84 states include pointer hover, Enter and Space,
keyboard focus, controlled veto, initial disclosure, retention and live status changes.
Across 3,156 measured boxes the maximum layout difference is 0.015625 logical px.
Across 72 screenshot pairs the maximum sampled RGB channel difference is one level.
The comparison samples the real Pending alpha group and the keyboard focus outline.

Four Motion runs exercise light and dark palettes in both inline directions. The
running glyphs change on screen. Hiding the trace reaches idle, showing it resumes
shimmer, and reduced motion restores solid glyphs. Closing and reversing preserve
the exact mounted body ID until an accepted exit ends. The screenshot of the native
shimmer is sampled during its live cycle and the browser example is paused at one
second. The Motion frames are recorded separately from the settled pixel checks.

The chevron publishes its trailing slot with the widget's layout style. A transient
tree order was overwritten by the next style commit when authored children mounted.
The Pending alpha is a compositor group around the entire TraceLine. A surface
opacity alone affects only its background. The regression scenes compare both
behaviors against the pinned source.

## Current Windows desktop acceptance

The current Release DX12 build passed all 16 windows. The 12 settled windows
matched 84 states and 3,156 rectangles. The maximum geometry difference
remains 0.015625 logical px, and every sampled pixel in the 72 paired images
matches current Chromium. The four Motion windows pass shimmer visibility,
reduced-motion behavior, closing and reversal with the original content
identity still mounted.

Arbitrary HTML selector and render overrides, mixed-script RTL shaping,
touch, additional platform accessibility and synchronized per-frame raster
comparison retain separate verification needs.

[Current evidence](screenshots/trace-windows/evidence.json) ·
[Native narrow Trace](screenshots/trace-windows/native-trace-vega-dark-narrow-focus.png) ·
[Chromium narrow Trace](screenshots/trace-windows/browser-trace-vega-dark-narrow-focus.png)

[Recorded comparison](trace-native.json)

![Native Trace with open details](screenshots/native-trace-nova-light-wide-open.png)

![Pinned Chromium Trace with open details](screenshots/browser-trace-nova-light-wide-open.png)

![Native Trace in a narrow dark view](screenshots/native-trace-vega-dark-narrow-focus.png)

![Pinned Chromium Trace in a narrow dark view](screenshots/browser-trace-vega-dark-narrow-focus.png)
