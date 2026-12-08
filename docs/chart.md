# Chart

ChartContainer, ChartStyle, ChartTooltip, ChartTooltipContent, ChartLegend, and ChartLegendContent
implement the six exported parts of the pinned Base Chart. The Rust chart draws grouped and
stacked bars, lines, stacked areas, pies, radar, and radial bars on gfx_ui Canvas. The
browser fixture uses the pinned Recharts 3.8.0 only as the development reference.

Install the source with `cargo gfx-ui-shadcn add chart`. ChartContainer sets an aspect ratio
of 16:9. Its content can be the built-in ChartPlot or any native widget. Pass the
ChartStyle returned by the container to the plot and other Chart parts. A style
maps your data keys to labels, SVG icons, and fixed or light/dark colors.

```rust
use gfx_ui_shadcn::chart::{
    CartesianChart, CartesianSeries, ChartAxis, ChartConfig, ChartKind, ChartLegendOptions,
    ChartPlotProps, ChartSeriesStyle, ChartSpec, ChartToken, SeriesMark,
};

let config = ChartConfig::from([("net".into(), ChartSeriesStyle {
    label: Some("Net P&L".into()),
    color: Some(ChartToken::Two.into()),
    icon: None,
})]);
let style = chart.configure(&theme, config)?;
let spec = ChartSpec::new(ChartKind::Cartesian(CartesianChart::new(
    vec!["January".into(), "February".into()],
    vec![CartesianSeries {
        key: "net".into(),
        values: vec![Some(120.0), Some(165.0)],
        mark: SeriesMark::Bar { radii: [4.0; 4] },
        stack: None,
    }],
    ChartAxis::new(0.0, 200.0),
)));
let mut props = ChartPlotProps::new(spec);
props.legend = Some(ChartLegendOptions::default());
chart.content.configure(ctx, &style, props)?;
```

Update the data through ChartPlot::set_spec and the styles through ChartStyle::set_config.
Validation happens before publication. Missing Cartesian samples split lines and areas.
Positive and negative stack members accumulate separately. Tooltip and Legend can also
consume caller-supplied payloads through native State, with custom text formatting and
direct or nested payload keys. Tooltip numbers default to English digit grouping.

## Implementation

The chart rounds its internal geometry viewport as Recharts does, while preserving the
actual container aspect ratio. Separate retained Canvas layers draw axes and grid, cursor,
marks, and active dots. Pointer changes only affect the two interactive layers and the
Tooltip. When a pointer stays within the same category, the native Tooltip moves with a
paint transform and keeps its rows. A category change retains rows with the same icon.
The Tooltip's width and height come from native layout before its position is clamped.
Tooltip visibility drives both the painted subtree and the accessibility tree.
Escape dismisses the Tooltip at its current coordinate, so the existing selection still
drives the cursor and active marks. Moving to a new coordinate restores the Tooltip. The
window observes Escape for both a focused Chart and a hovered Chart. Arrow keys continue
from the current sample after dismissal.

Pie selects an actual sector and uses its angular midpoint. RadialBar selects a band of
the radius axis, including when the foreground arc is empty at the pointer angle. It
keeps that angle and places the Tooltip at the midpoint of the selected band. The
regression test covers a zero-value band and an inactive point in the center hole.

## Reproduction

Install the base browser reference dependencies with `npm ci --prefix reference` and the
chart dependencies with `npm ci --prefix reference/chart-deps --legacy-peer-deps`.
Run `node reference/capture-chart.mjs` for all eight Nova/Vega, light/dark, and
360/700px combinations. Append a profile such as `nova-light-700` for one profile. Add
`--keyboard` to record Tab, arrow, Escape, and Enter states for the native acceptance.

The native example uses the same data. In PowerShell, set `$env:SHADCN_CHART` to the
same profile and `$env:SHADCN_CHART_KIND` to `bar`, `stack`, `line`, `area`,
`pie`, `radar`, or `radial`. Set `$env:SHADCN_CAPTURE='1'` for automated mouse
and keyboard verification and run `cargo run --release --locked --features dx12 --example chart`.
`python tools/compare_chart.py` compares all captured bounds, Tooltip text, and PNGs
using Pillow.

The DX12 matrix exercises 56 chart cases and 112 matched images. The largest measured
logical box difference is 0.5px, from fractional container height versus SVG rounding.
Tooltip text matches in all cases. Six keyboard steps match in each case, including
continuing from the selected sample after Escape. Browser rounding of nearly closed SVG
arcs shifts the radial background rings slightly off center. Native full-circle paths keep
the ring edges and the foreground marks concentric.

[Native grouped bars](screenshots/native-chart-nova-light-700-bar-hover.png) ·
[Chromium grouped bars](screenshots/browser-chart-nova-light-700-bar-hover.png) ·
[Comparison measurements](screenshots/chart-comparison.json)

## Windows touch and accessibility

```powershell
node reference/capture-chart.mjs --keyboard --touch
./tools/capture_chart_touch.ps1 -Executable target/release/examples/chart.exe
python tools/compare_chart.py --touch
```

The 56 Nova/Vega cases use real touch injection after verifying the window owns the input
surface. The Windows UI Automation provider exposes the visible Tooltip as `Chart tooltip`
with a read-only value. Each value after touch release matches the pinned browser.
[Recorded touch and UI Automation comparison](chart-touch.json)

## Scope differences

- The browser exposes an SVG application role. The native plot exposes a named, focusable
  region and publishes the Tooltip text as a read-only value.
- Native formatters supply text and SVG icons, and ChartContainer accepts an application-owned
  native plot. Arbitrary React renderers and broader Recharts composition, including additional
  axes, synchronization, and series animation, belong to the browser dependency.
- The captures cover Windows DX12. Screen-reader speech output, other native backends, and other
  operating systems require separate validation.
