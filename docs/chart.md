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

Pie selects an actual sector and uses its angular midpoint. RadialBar selects a band of
the radius axis, including when the foreground arc is empty at the pointer angle. It
keeps that angle and places the Tooltip at the midpoint of the selected band. The
regression test covers a zero-value band and an inactive point in the center hole.

## Reproduction

Install the base browser reference dependencies with `npm ci --prefix reference` and the
chart dependencies with `npm ci --prefix reference/chart-deps --legacy-peer-deps`.
Run `node reference/capture-chart.mjs` for all eight Nova/Vega, light/dark, and
360/700px combinations. Append a profile such as `nova-light-700` for one profile.

The native example uses the same data. In PowerShell, set `$env:SHADCN_CHART` to the
same profile and `$env:SHADCN_CHART_KIND` to `bar`, `stack`, `line`, `area`,
`pie`, `radar`, or `radial`. Set `$env:SHADCN_CAPTURE='1'` for automated mouse
and keyboard verification and run `cargo run --release --locked --features dx12 --example chart`.
`python tools/compare_chart.py` compares all captured bounds, Tooltip text, and PNGs
using Pillow.

The DX12 matrix exercises 56 chart cases and 112 matched images. The largest measured
logical box difference is 0.5px, from fractional container height versus SVG rounding.
Tooltip text matches in all cases. In the browser, rounding the nearly closed SVG
arcs shifts the radial background rings slightly off center. Native full-circle paths
keep both edges and the foreground marks concentric.

[Native grouped bars](screenshots/native-chart-nova-light-700-bar-hover.png) ·
[Chromium grouped bars](screenshots/browser-chart-nova-light-700-bar-hover.png) ·
[Comparison measurements](screenshots/chart-comparison.json)

## Fidelity still open

The current plot covers the typed families above. Further Recharts composition includes
arbitrary custom mark and Tooltip renderers, reference lines, extra axes, scatter and
composed chart variants, chart synchronization, and animated series transitions. Chart
interaction has been exercised with mouse and keyboard on Windows. Touch, assistive
announcements, and non-Windows raster and font behavior still require verification.
The registry remains in progress.
