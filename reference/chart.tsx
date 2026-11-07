import * as React from "react"
import { createRoot } from "react-dom/client"
import {
  Area, AreaChart, Bar, BarChart, CartesianGrid, Line, LineChart, Pie, PieChart,
  PolarAngleAxis, PolarGrid, PolarRadiusAxis, Radar, RadarChart,
  RadialBar, RadialBarChart, XAxis, YAxis
} from "recharts"
import {
  ChartContainer, ChartLegend, ChartLegendContent, ChartTooltip, ChartTooltipContent,
} from "./generated/components/chart"
import { THEMES } from "../upstream/themes"
import data from "../tests/fixtures/chart-data.json"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
const style = params.get("style") ?? "nova"
const mode = params.get("mode") ?? "light"
const kind = params.get("kind") ?? "bar"
document.documentElement.classList.add("style-" + style)
if (mode === "dark") document.documentElement.classList.add("dark")
const neutral = THEMES.find(theme => theme.name === "neutral")!
for (const [key, value] of Object.entries(neutral.cssVars![mode])) {
  document.documentElement.style.setProperty("--" + key, value)
}
document.body.style.background = "var(--background)"
document.body.style.color = "var(--foreground)"

const pieData = data.slice(0, 4).map(d => ({...d, fill: "var(--color-" + d.key + ")"}))
const config = {
  desktop: {label: "Desktop", color: "var(--chart-1)"},
  mobile: {label: "Mobile", theme: {light: "var(--chart-2)", dark: "var(--chart-3)"}},
  ...Object.fromEntries(pieData.map((d, i) => [d.key, {label: d.month, color: "var(--chart-" + (i+1) + ")"}])),
}
const margin = {left: 12, right: 12, top: 8, bottom: 0}
const grid = <CartesianGrid vertical={false} />
const x = <XAxis dataKey="short" tickLine={false} axisLine={false} tickMargin={8} interval={0} />
const y = <YAxis domain={[0,400]} ticks={[0,100,200,300,400]} allowDataOverflow tickLine={false} axisLine={false} width={36} />
const yHidden = <YAxis hide domain={[0,400]} ticks={[0,100,200,300,400]} allowDataOverflow />
const yStack = <YAxis hide domain={[0,600]} ticks={[0,150,300,450,600]} allowDataOverflow />
const legend = <ChartLegend content={<ChartLegendContent />} />
const tooltip = <ChartTooltip isAnimationActive={false} content={<ChartTooltipContent className="chart-tooltip-content" />} />
const lineTip = <ChartTooltip isAnimationActive={false} content={<ChartTooltipContent className="chart-tooltip-content" indicator="line" />} />
const angle = <PolarAngleAxis dataKey="short" tickLine={false} />
const radius = <PolarRadiusAxis tick={false} axisLine={false} domain={[0,400]} ticks={[0,100,200,300,400]} />
const disabled = {isAnimationActive: false}
const base = {data, margin, accessibilityLayer: true}
const plot = (() => {
  switch (kind) {
    case "stack": return <BarChart {...base}>
      {grid}{x}{yStack}{tooltip}{legend}
      <Bar dataKey="desktop" stackId="devices" fill="var(--color-desktop)" {...disabled} />
      <Bar dataKey="mobile" stackId="devices" fill="var(--color-mobile)" radius={[4,4,0,0]} {...disabled} />
    </BarChart>
    case "line": return <LineChart {...base}>
      {grid}{x}{y}{tooltip}{legend}
      <Line type="monotone" dataKey="desktop" stroke="var(--color-desktop)" strokeWidth={2} dot={false} {...disabled} />
      <Line type="linear" dataKey="mobile" stroke="var(--color-mobile)" strokeWidth={2} dot={false} {...disabled} />
    </LineChart>
    case "area": return <AreaChart {...base}>
      {grid}{x}{yStack}{lineTip}{legend}
      <Area type="monotone" dataKey="desktop" stackId="devices" fill="var(--color-desktop)" fillOpacity={0.35} stroke="var(--color-desktop)" {...disabled} />
      <Area type="monotone" dataKey="mobile" stackId="devices" fill="var(--color-mobile)" fillOpacity={0.35} stroke="var(--color-mobile)" {...disabled} />
    </AreaChart>
    case "pie": return <PieChart margin={margin}>
      <ChartTooltip cursor={false} isAnimationActive={false}
        content={<ChartTooltipContent className="chart-tooltip-content" nameKey="key" labelKey="key" indicator="dashed" hideIndicator={false} />} />
      <Pie data={pieData} dataKey="desktop" nameKey="key" innerRadius="38%" outerRadius="76%" paddingAngle={2} {...disabled} />
    </PieChart>
    case "radar": return <RadarChart {...base} outerRadius="72%">
      <PolarGrid />{angle}{radius}
      <ChartTooltip cursor={false} isAnimationActive={false} content={<ChartTooltipContent className="chart-tooltip-content" />} />
      <Radar dataKey="desktop" fill="var(--color-desktop)" fillOpacity={0.45} stroke="var(--color-desktop)" {...disabled} />
    </RadarChart>
    case "radial": return <RadialBarChart data={pieData} margin={margin} innerRadius="28%" outerRadius="90%" startAngle={90} endAngle={-270}>
      <PolarAngleAxis type="number" domain={[0,400]} tick={false} axisLine={false} />
      <ChartTooltip cursor={false} isAnimationActive={false} content={<ChartTooltipContent className="chart-tooltip-content" nameKey="key" hideLabel />} />
      <RadialBar dataKey="desktop" background {...disabled} />
    </RadialBarChart>
    default: return <BarChart {...base}>
      {grid}{x}{yHidden}{tooltip}{legend}
      <Bar dataKey="desktop" fill="var(--color-desktop)" radius={4} {...disabled} />
      <Bar dataKey="mobile" fill="var(--color-mobile)" radius={4} {...disabled} />
    </BarChart>
  }
})()
function Scene() {
  return <main style={{padding: 24}}>
    <ChartContainer id="acceptance" config={config} data-testid="chart">{plot}</ChartContainer>
  </main>
}
createRoot(document.getElementById("root")!).render(<Scene />)
