import * as React from "react"
import { createRoot } from "react-dom/client"
import { DirectionProvider } from "@base-ui/react/direction-provider"
import { Slider } from "@base-ui/react/slider"
import { THEMES } from "../upstream/themes"
import novaSource from "./generated/nova/slider.tsx?raw"
import vegaSource from "./generated/vega/slider.tsx?raw"
import "./generated/reference.css"

type Direction = "ltr" | "rtl"
const query = new URLSearchParams(location.search)
const style = query.get("style") ?? "nova"
const mode = query.get("mode") ?? "light"
const css = (query.get("css") ?? "ltr") as Direction
const vertical = query.get("orientation") === "vertical"
const installed = style === "vega" ? vegaSource : novaSource
const classes = Object.fromEntries(
  Array.from(installed.matchAll(/<SliderPrimitive\.(Control|Track|Indicator|Thumb)\b[^>]*className="([^"]+)"/g),
    match => [match[1], match[2]])
)
if (Object.keys(classes).length !== 4) throw new Error("The installed Slider recipe changed")
const tokens = THEMES.find(theme => theme.name === "neutral")!.cssVars![mode]
const theme = Object.fromEntries(Object.entries(tokens).map(([key, value]) => ["--" + key, value]))

function Scene() {
  const [outer, setOuter] = React.useState<Direction>(css)
  const [local, setLocal] = React.useState<Direction | undefined>()
  const [control, setControl] = React.useState<Direction>("rtl")
  const [first, setFirst] = React.useState<Direction>("ltr")
  const [value, setValue] = React.useState([25, 75])
  const events = React.useRef<unknown[]>([])

  React.useLayoutEffect(() => {
    Object.assign(window, {
      setFirst,
      setControl,
      setOuter,
      setLocal,
      resetControlRtl: () => {
        setValue([25, 75])
        setControl("rtl")
      },
      readEvents: () => events.current.slice(),
    })
  }, [])

  // The pinned shadcn wrapper fixes its children. Keep its recipe and use the official
  // Base UI parts directly to place an independent context around the first Thumb.
  const thumb = (index: number) => (
    <Slider.Thumb
      data-slot="slider-thumb"
      index={index}
      aria-label={index === 0 ? "Minimum" : "Maximum"}
      className={classes.Thumb}
    />
  )
  return (
    <main dir={outer} className={"style-" + style + (mode === "dark" ? " dark" : "")}
      style={{ ...theme, position: "relative", width: 400, height: 260, background: "var(--background)" }}>
      <Slider.Root
        data-testid="slider"
        dir={local}
        className="data-horizontal:w-full data-vertical:h-full"
        data-slot="slider"
        orientation={vertical ? "vertical" : "horizontal"}
        thumbAlignment="edge"
        value={value}
        step={5}
        style={{ position: "absolute", left: 40, top: 40, width: vertical ? 32 : 240, height: vertical ? 160 : undefined }}
        onValueChange={(next, details) => {
          events.current.push([details.reason, details.activeThumbIndex, next])
          setValue(next)
        }}
      >
        <DirectionProvider direction={control}>
          <Slider.Control className={classes.Control} data-testid="control">
            <Slider.Track data-slot="slider-track" className={classes.Track}>
              <Slider.Indicator data-slot="slider-range" className={classes.Indicator} />
            </Slider.Track>
            <DirectionProvider direction={first}>{thumb(0)}</DirectionProvider>
            {thumb(1)}
          </Slider.Control>
        </DirectionProvider>
      </Slider.Root>
    </main>
  )
}

createRoot(document.getElementById("root")!).render(<Scene />)
