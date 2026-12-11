import { useEffect, useRef, useState, type ReactNode } from "react"
import { flushSync } from "react-dom"
import { Select as SelectPrimitive } from "@base-ui/react/select"
import { Button } from "./generated/components/button"
import {
  Dialog, DialogContent, DialogDescription, DialogTitle, DialogTrigger,
} from "./generated/components/dialog"
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "./generated/components/select"

type OpenEvent = { layer: string, open: boolean, reason: string }
type RecordOpen = (event: OpenEvent) => void

function Choice({ layer, record, manual = false, modal = false, children }: {
  layer: string, record: RecordOpen, manual?: boolean, modal?: boolean, children?: ReactNode,
}) {
  const [open, setOpen] = useState(false)
  const actions = useRef<SelectPrimitive.Root.Actions | null>(null)
  useEffect(() => {
    if (!manual) return
    const release = () => flushSync(() => actions.current?.unmount())
    document.addEventListener("select-nested-release", release)
    return () => document.removeEventListener("select-nested-release", release)
  }, [manual])
  return <Select defaultValue="apple" modal={modal} open={open}
    onOpenChange={(next, { reason }) => {
      record({ layer, open: next, reason })
      setOpen(next)
    }}
    actionsRef={manual ? actions : undefined}>
    <SelectTrigger data-testid={`${layer}-trigger`} aria-label={`${layer} choice`}>
      <SelectValue />
    </SelectTrigger>
    <SelectContent data-testid={`${layer}-popup`} alignItemWithTrigger={false}>
      <SelectItem data-testid={`${layer}-apple`} value="apple">Apple</SelectItem>
      <SelectItem data-testid={`${layer}-banana`} value="banana">Banana</SelectItem>
      {children}
    </SelectContent>
  </Select>
}

export function NestedSelect({ style, colors }: { style: string, colors: Record<string, string> }) {
  const params = new URLSearchParams(location.search)
  const [open, setOpen] = useState(false)
  const [events, setEvents] = useState<OpenEvent[]>([])
  const [outside, setOutside] = useState(0)
  const record: RecordOpen = event => setEvents(previous => [...previous, event])
  const inner = <Choice layer="inner" record={record} manual={params.has("held")} modal={params.has("inner-modal")} />

  return <main className={`style-${style}`} style={{ ...colors, padding: 32 }}>
    <Button data-testid="outside" onClick={() => setOutside(count => count + 1)}>Outside</Button>
    {params.get("nested") === "select"
      ? <Choice layer="outer" record={record}>{inner}</Choice>
      : <Dialog open={open} onOpenChange={(next, { reason }) => {
        record({ layer: "outer", open: next, reason })
        setOpen(next)
      }}>
        <DialogTrigger data-testid="outer-trigger" render={<Button />}>Open dialog</DialogTrigger>
        <DialogContent data-testid="outer-popup" showCloseButton={false}>
          <DialogTitle>Options</DialogTitle>
          <DialogDescription>Choose a value</DialogDescription>
          <Button data-testid="before">Before</Button>
          {inner}
          <Button data-testid="after">After</Button>
        </DialogContent>
      </Dialog>}
    <output hidden data-testid="nested-state">{JSON.stringify({ events, outside })}</output>
  </main>
}
