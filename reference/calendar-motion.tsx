import * as React from "react"
import { createRoot } from "react-dom/client"
import { Calendar } from "./generated/components/calendar"
import { installDocumentTheme } from "./document-theme"
import "./calendar-deps/node_modules/react-day-picker/src/style.css"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const today = new Date(2025, 9, 15, 12)
const rtl = params.get("dir") === "rtl"

createRoot(document.getElementById("root")!).render(
  <Calendar
    data-testid="calendar"
    mode="single"
    animate
    today={today}
    defaultMonth={today}
    dir={rtl ? "rtl" : "ltr"}
    numberOfMonths={rtl ? 2 : 1}
  />,
)
