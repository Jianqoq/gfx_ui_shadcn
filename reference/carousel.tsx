import * as React from "react"
import { createRoot } from "react-dom/client"
import { Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious } from "./generated/components/carousel"
import type { CarouselApi } from "../upstream/base/carousel"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const kind = params.get("case") ?? "horizontal"
const vertical = kind === "vertical"
const rtl = kind === "rtl-loop"
const loop = rtl || kind === "one"
const half = kind === "grouped" || vertical || rtl
const events: string[] = []
const trace = ["select", "pointerDown", "pointerUp", "reInit", "slidesChanged", "resize"] as const
Object.assign(window, { carouselEvents: events })
const accept = (api: CarouselApi) => {
  if (!api) return
  Object.assign(window, { carouselApi: api })
  for (const event of trace) api.on(event, (_, type) => { events.push(type) })
}

function App() {
  return <main style={{ position: "absolute", left: 80, top: 72 }}>
    <Carousel data-testid="carousel" aria-label="Slide gallery" dir={rtl ? "rtl" : "ltr"}
      orientation={vertical ? "vertical" : "horizontal"}
      opts={{ align: kind === "grouped" ? "start" : "center", slidesToScroll: kind === "grouped" ? "auto" : 1,
        loop, direction: rtl ? "rtl" : "ltr", duration: 25 }} setApi={accept}
      style={{ width: 320 }}>
      <CarouselContent style={vertical ? { height: 336 } : undefined}>
        {Array.from({ length: kind === "one" ? 1 : 5 }, (_, index) =>
          <CarouselItem key={index} aria-label={"Slide " + (index + 1)}
            style={half ? { flexBasis: "50%" } : undefined}>
            {kind === "editable" && index === 0 &&
              <input type="text" data-testid="carousel-editor" aria-label="Edit slide"
                defaultValue="Editable text" style={{ width: 300, height: 32 }} />}
            <div data-slide-paint={index} style={{
              height: vertical ? 152 : 160, display: "grid", placeItems: "center",
              color: "var(--foreground)", background: "var(--muted)", border: "1px solid var(--border)",
              borderRadius: 12, fontSize: 24, lineHeight: "32px", fontWeight: 600,
            }}>{index + 1}</div>
          </CarouselItem>
        )}
      </CarouselContent>
      <CarouselPrevious />
      <CarouselNext />
    </Carousel>
  </main>
}
createRoot(document.getElementById("root")!).render(<App />)
