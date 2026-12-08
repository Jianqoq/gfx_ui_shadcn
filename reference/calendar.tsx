import * as React from "react"
import { createRoot } from "react-dom/client"
import { Calendar } from "./generated/components/calendar"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const scene = params.get("case") ?? "single"
const d = (date: string) => new Date(date + "T12:00:00Z")
const iso = (date: Date) => [date.getFullYear(),
  String(date.getMonth() + 1).padStart(2, "0"), String(date.getDate()).padStart(2, "0")].join("-")
const events: unknown[][] = []
const changes = { onMonthChange: (date: Date) => events.push(["month", iso(date)]),
  onPrevClick: (date: Date) => events.push(["previous", iso(date)]),
  onNextClick: (date: Date) => events.push(["next", iso(date)]) }
const today = d("2025-10-15")
Object.assign(window, { calendarEvents: events })

function Single() {
  const [selected, setSelected] = React.useState<Date | undefined>(d("2025-10-20"))
  return <Calendar data-testid="calendar" mode="single" selected={selected} today={today}
    defaultMonth={today} disabled={{dayOfWeek: [0, 6]}} hidden={d("2025-10-09")} {...changes}
    onSelect={(value, trigger) => { events.push(["select", value ? iso(value) : null, iso(trigger)]); setSelected(value) }} />
}

function Range() {
  const [selected, setSelected] = React.useState<{ from: Date | undefined; to?: Date } | undefined>(
    { from: d("2025-10-08"), to: d("2025-10-12") })
  return <Calendar data-testid="calendar" mode="range" selected={selected} today={today}
    defaultMonth={today} numberOfMonths={2} weekStartsOn={1} firstWeekContainsDate={4}
    showWeekNumber fixedWeeks min={2} max={7} excludeDisabled disabled={d("2025-10-15")} {...changes}
    onSelect={(value, trigger) => {
      events.push(["select", value ? [value.from ? iso(value.from) : null, value.to ? iso(value.to) : null] : null, iso(trigger)])
      setSelected(value)
    }} />
}

function Multiple() {
  const [selected, setSelected] = React.useState<Date[]>([d("2026-01-13"), d("2026-01-15")])
  return <Calendar data-testid="calendar" mode="multiple" required min={1} max={2}
    defaultMonth={d("2026-01-15")} today={d("2026-01-15")} selected={selected} dir="rtl"
    numberOfMonths={2} reverseMonths ISOWeek showOutsideDays={false} autoFocus {...changes}
    onSelect={(value, trigger) => { events.push(["select", value.map(iso), iso(trigger)]); setSelected(value) }} />
}

function Dropdown() {
  return <Calendar data-testid="calendar" mode="single" defaultMonth={today} today={today}
    captionLayout="dropdown" navLayout="after" startMonth={d("2024-05-01")}
    endMonth={d("2026-02-01")} numberOfMonths={params.get("months") === "2" ? 2 : 1}
    dir={params.get("dir") === "rtl" ? "rtl" : "ltr"} {...changes} />
}

function Static() {
  return <Calendar data-testid="calendar" defaultMonth={d("2025-09-15")} today={today}
    navLayout="around" showWeekNumber hideWeekdays footer="Exchange calendar" {...changes} />
}

function App() {
  const cases = { single: Single, range: Range, rtl: Multiple, dropdown: Dropdown, static: Static }
  const Fixture = cases[scene as keyof typeof cases]
  return <main style={{position:"absolute", top:20, left:24}}><Fixture /></main>
}
createRoot(document.getElementById("root")!).render(<App />)
