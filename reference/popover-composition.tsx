import * as React from "react"
import { createRoot } from "react-dom/client"
import { Button } from "./generated/components/button"
import { Calendar } from "./generated/components/calendar"
import { HoverCard, HoverCardContent, HoverCardTrigger } from "./generated/components/hover-card"
import { Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle, PopoverTrigger } from "./generated/components/popover"
import { installDocumentTheme } from "./document-theme"
import "./generated/reference.css"

const params = new URLSearchParams(location.search)
installDocumentTheme(params.get("style") ?? "nova", params.get("mode") ?? "light")
const month = new Date("2025-10-15T12:00:00Z")

function Scene() {
  const [slot, setSlot] = React.useState<string>()
  React.useEffect(() => { Object.assign(window, { setPopoverSlot: setSlot }) }, [])
  return <>
    <Calendar data-testid="standalone" defaultMonth={month} today={month} />
    <Popover open>
      <PopoverTrigger data-testid="trigger" render={<Button />}>Choose day</PopoverTrigger>
      <PopoverContent data-testid="content" initialFocus={false}
        {...(slot === undefined ? {} : { "data-slot": slot })}>
        <PopoverHeader data-testid="header">
          <PopoverTitle data-testid="title">Choose day</PopoverTitle>
          <PopoverDescription data-testid="description">October 2025</PopoverDescription>
        </PopoverHeader>
        <Calendar data-testid="direct" defaultMonth={month} today={month} />
        <HoverCard open>
          <HoverCardTrigger href="#calendar">Another calendar</HoverCardTrigger>
          <HoverCardContent>
            <Calendar data-testid="nested" defaultMonth={month} today={month} />
          </HoverCardContent>
        </HoverCard>
      </PopoverContent>
    </Popover>
  </>
}

createRoot(document.getElementById("root")!).render(<Scene />)
